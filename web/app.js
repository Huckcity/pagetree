// Pagetree browser checker: validates PDF/UA-1 and PDF/UA-2 locally via WebAssembly.
import { activate, restore, STORAGE_KEY, TIER_NAMES } from './licence.js';
import { BLOCKED, failing, plural, repairFile, RULES } from './repair.js';

const $ = (sel) => document.querySelector(sel);

const dropzone = $('#dropzone');
const fileInput = $('#pdf-file');
const sampleBtn = $('#sample');
const liveStatus = $('#live-status');
const resultsEl = $('#results');
const licPanel = $('#licence-panel');
const openKeyBtn = $('#open-key-btn');

let nextJobId = 1;
const pending = new Map();
let worker = null;
let workerFailed = false;
let mainModulePromise = null;
let activeLicence = null;

function initWorker() {
  if (worker || workerFailed) return;
  try {
    worker = new Worker('/check-worker.js', { type: 'module' });
    worker.onmessage = (e) => {
      const resolve = pending.get(e.data.id);
      if (resolve) {
        pending.delete(e.data.id);
        resolve(e.data);
      }
    };
    worker.onerror = () => {
      workerFailed = true;
      worker = null;
      for (const [id, resolve] of pending.entries()) {
        pending.delete(id);
        resolve({ id, ok: false, fallback: true });
      }
    };
  } catch {
    workerFailed = true;
    worker = null;
  }
}

async function runOnMainThread(buffer, ua2) {
  if (!mainModulePromise) {
    mainModulePromise = import('/pkg/pagetree_wasm.js').then(async (mod) => {
      await mod.default();
      return mod;
    });
  }
  const mod = await mainModulePromise;
  const t0 = performance.now();
  const raw = mod.check_pdf(new Uint8Array(buffer), Boolean(ua2));
  const elapsedMs = Math.max(1, Math.round(performance.now() - t0));
  return { ok: true, report: JSON.parse(raw), elapsedMs, version: mod.version() };
}

/**
 * Whether the file is one Pagetree can't repair: a scan, or locked or signed. Resolves to a key of
 * BLOCKED or null. It has a worker of its own, so a repair already open on the page is left alone.
 */
function whyBlocked(buffer) {
  return new Promise((resolve) => {
    let probe;
    const done = (status) => {
      if (probe) probe.terminate();
      resolve(BLOCKED[status] ? status : null);
    };
    try {
      probe = new Worker('/repair-worker.js', { type: 'module' });
      probe.onmessage = ({ data }) => done(data.ok && data.summary.status);
      probe.onerror = () => done(null);
      const data = buffer.slice(0);
      probe.postMessage({ id: 1, kind: 'prepare', data, rebuild: false }, [data]);
    } catch {
      done(null);
    }
  });
}

/** Check a file and show the result, allowing a moment to learn whether it can be repaired. */
async function checkAndShow(file, buffer) {
  const res = await checkBuffer(buffer, selectedUa2());
  if (!res.ok || res.report.error || res.report.passed) {
    renderReport(file, res, null);
    return;
  }
  const why = whyBlocked(buffer);
  const early = await Promise.race([why, new Promise((r) => { setTimeout(r, 1500); })]);
  const card = renderReport(file, res, early || null);
  if (early === undefined) {
    why.then((late) => {
      if (late && card.isConnected) renderReport(file, res, late, card);
    });
  }
}

async function checkBuffer(buffer, ua2) {
  initWorker();
  if (worker && !workerFailed) {
    const id = nextJobId++;
    const copy = buffer.slice(0);
    const res = await new Promise((resolve) => {
      pending.set(id, resolve);
      worker.postMessage({ id, data: copy, ua2 }, [copy]);
    });
    if (!res.fallback) return res;
  }
  try {
    return await runOnMainThread(buffer, ua2);
  } catch (err) {
    return { ok: false, error: String(err && err.message ? err.message : err) };
  }
}

function selectedUa2() {
  const checked = document.querySelector('input[name="profile"]:checked');
  return Boolean(checked && checked.value === 'ua2');
}

function formatSize(bytes) {
  if (bytes >= 1048576) return `${(bytes / 1048576).toFixed(1)} MB`;
  return `${Math.max(1, Math.round(bytes / 1024))} KB`;
}

function clearEl(el) {
  while (el.firstChild) el.removeChild(el.firstChild);
}

function makeEl(tag, className, text) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text !== undefined) el.textContent = text;
  return el;
}

// Which part of the rail each rule belongs to. The first match wins; rules about the tags themselves are the rest.
const PARTS = [
  ['title', /title|lang/],
  ['headings', /heading/],
  ['tables', /table|list|li-content|toc/],
  ['pictures', /figure|formula|mediaclip/],
  ['forms', /link|form|annot|widget|page-tabs|textfield|xfa/],
  ['fonts', /font|pua/],
  ['tags', /mark|suspects|struct|root|content|artifact|mcid|parenttree|empty-elem|note|xobject/],
];
const partOf = (rule) => (PARTS.find(([, match]) => match.test(rule)) || [null])[0];
const isUntagged = (rules) => rules.some((r) => /^ua2?-structtree$/.test(r));

const railNodes = [...document.querySelectorAll('.rail-node[data-part]')].map((node) => {
  const meta = node.querySelector('.node-meta');
  return { node, meta, rest: meta.textContent };
});

/** Show the last report on the rail. Without tags there is nothing to judge in the parts that need them. */
function updateTagRail(report) {
  const rules = report && !report.error ? failing(report) : null;
  const parts = new Set((rules || []).map(partOf));
  const bare = rules && isUntagged(rules);
  for (const { node, meta, rest } of railNodes) {
    const part = node.dataset.part;
    const unknown = bare && ['headings', 'tables', 'pictures'].includes(part);
    node.classList.toggle('state-fail', Boolean(rules) && (parts.has(part) || unknown));
    node.classList.toggle('state-pass', Boolean(rules) && !parts.has(part) && !unknown);
    meta.textContent = !rules ? rest
      : bare && part === 'tags' ? 'This file has none'
        : parts.has(part) ? 'Something to fix'
          : unknown ? 'None tagged' : 'No fault found';
  }
}

function buildSarif(fileName, report, version) {
  const levelMap = { Error: 'error', Warning: 'warning', Info: 'note' };
  const results = (report.findings || []).map((f) => {
    const clause = f.clause || '';
    const text = clause ? `[${clause}] ${f.message}` : f.message;
    const props = { profile: report.profile, fixable: Boolean(f.fixable) };
    if (typeof f.page === 'number') props.page = f.page;
    return {
      ruleId: f.rule,
      level: levelMap[f.severity] || 'error',
      message: { text },
      locations: [{ physicalLocation: { artifactLocation: { uri: fileName } } }],
      properties: props,
    };
  });
  const doc = {};
  doc['$' + 'sch' + 'ema'] = 'https://json.schemastore.org/sarif-2.1.0.json';
  doc.version = '2.1.0';
  doc.runs = [
    {
      tool: {
        driver: {
          name: 'Pagetree',
          version: version || '0.1.1',
          informationUri: 'https://pagetree.dev',
        },
      },
      results,
    },
  ];
  return JSON.stringify(doc, null, 2);
}

function triggerDownload(filename, content, mime) {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  document.body.appendChild(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

// A file can carry its title in two places. People see one fault.
const SAME = { 'ua-title': 'ua-dc-title', 'ua2-title': 'ua-dc-title' };
const plainRule = (rule) => SAME[rule] || rule.replace(/^ua2-/, 'ua-');
const isStatement = (rule) => /^ua2?-pdfuaid/.test(rule);

// Faults that follow from another one: fixing the first fixes these, so the list leaves them out.
const FOLLOWS = {
  'ua-structtree': ['ua-marked', 'ua-content-tagged', 'ua-widget-form', 'ua-annot-structparent', 'ua-annot-structure', 'ua-link-structure', 'ua-structparents'],
  'ua-dc-title': ['ua-displaydoctitle'],
};

/** One line per kind of fault, in plain English, with the pages it is on. */
function faultList(errors) {
  const kinds = new Map();
  for (const f of errors) {
    const key = plainRule(f.rule);
    if (!kinds.has(key)) kinds.set(key, []);
    kinds.get(key).push(f);
  }
  for (const [first, rest] of Object.entries(FOLLOWS)) {
    if (kinds.has(first)) rest.forEach((rule) => kinds.delete(rule));
  }
  const ul = makeEl('ul', 'repair-left');
  for (const [key, found] of kinds) {
    const li = makeEl('li', '', (RULES[key] && RULES[key][1]) || `${found[0].message}.`);
    const pages = [...new Set(found.map((f) => f.page).filter((p) => typeof p === 'number'))].sort((x, y) => x - y);
    if (pages.length) {
      const some = pages.slice(0, 8).join(', ');
      li.append(' ', makeEl('span', 'note', `${pages.length === 1 ? 'Page' : 'Pages'} ${some}${pages.length > 8 ? ' and more' : ''}.`));
    }
    ul.appendChild(li);
  }
  return { ul, count: kinds.size };
}

function faultTable(findings) {
  const tableWrap = makeEl('div', 'table-wrap');
  tableWrap.tabIndex = 0;
  tableWrap.setAttribute('role', 'region');
  tableWrap.setAttribute('aria-label', 'Every finding');
  const table = makeEl('table', 'data');
  const thead = document.createElement('thead');
  const hr = document.createElement('tr');
  for (const col of ['Rule', 'Severity', 'Clause', 'Page', 'Message']) {
    const th = makeEl('th', '', col);
    th.scope = 'col';
    hr.appendChild(th);
  }
  thead.appendChild(hr);
  const tbody = document.createElement('tbody');
  for (const f of findings) {
    const tr = document.createElement('tr');
    tr.appendChild(makeEl('td', 'mono', f.rule || ''));
    const sev = makeEl('td');
    const name = String(f.severity || 'Error');
    sev.appendChild(makeEl('span', `sev-badge sev-${name.toLowerCase()}`, name));
    tr.appendChild(sev);
    tr.appendChild(makeEl('td', 'mono', f.clause || '—'));
    tr.appendChild(makeEl('td', 'num', typeof f.page === 'number' ? String(f.page) : 'All'));
    tr.appendChild(makeEl('td', '', f.message || ''));
    tbody.appendChild(tr);
  }
  table.append(thead, tbody);
  tableWrap.appendChild(table);
  return tableWrap;
}

/** Show a result. `blocked` is why the file can't be repaired, and `old` a card this one replaces. */
function renderReport(file, res, blocked, old = null) {
  const { name: fileName, size: fileSize } = file;
  const card = makeEl('article', 'report-card');
  const head = makeEl('div', 'report-head');
  const titleWrap = makeEl('div');
  titleWrap.appendChild(makeEl('h3', 'report-file', fileName));
  const r = res.ok ? res.report : null;
  const unread = !r || r.error;
  const finish = (stampClass, verdict, meta) => {
    titleWrap.appendChild(makeEl('div', 'report-meta', meta));
    head.append(titleWrap, makeEl('div', `stamp ${stampClass}`, `${{ pass: '✓', fail: '✕', busy: '…' }[stampClass]} ${verdict}`));
    card.prepend(head);
    if (old) old.replaceWith(card);
    else resultsEl.prepend(card);
    // A card that arrives late belongs to an earlier file unless it is still the newest.
    if (resultsEl.firstElementChild === card) updateTagRail(r);
    liveStatus.textContent = `${fileName}: ${verdict}.`;
    return card;
  };

  const why = String((r && r.error) || res.error || 'no reason was given');
  if (unread && /^encrypted/.test(why)) {
    card.appendChild(makeEl('p', 'report-lead', BLOCKED.password.join('. ')));
    return finish('fail', 'Could not be checked', formatSize(fileSize));
  }
  if (unread) {
    card.appendChild(makeEl('p', 'report-lead', 'Pagetree could not read this file as a PDF. Open it in a PDF reader to see if it is damaged, then save a new copy and choose that one.'));
    card.appendChild(makeEl('p', 'mono-note', `${why}.`));
    return finish('fail', 'Could not be checked', formatSize(fileSize));
  }
  const findings = Array.isArray(r.findings) ? r.findings : [];
  const errors = findings.filter((f) => f.severity === 'Error');
  const faults = errors.filter((f) => !isStatement(f.rule));
  const { ul, count } = faultList(faults);
  const ua1 = r.profile === 'PDF/UA-1';

  if (blocked) {
    card.appendChild(makeEl('p', 'report-lead', BLOCKED[blocked].join('. ')));
    if (faults.length) card.appendChild(ul);
  } else if (faults.length) {
    card.appendChild(makeEl('p', 'report-lead', isUntagged(failing(r))
      ? 'This file has no tags, so a screen reader has to guess at its headings, lists, tables and pictures.'
      : 'These can stop someone using a screen reader from following the file.'));
    card.appendChild(ul);
  } else {
    card.appendChild(makeEl('p', 'report-lead', errors.length
      ? `The only thing missing is the statement that the file meets ${r.profile}. Add it once a person has checked the file.`
      : 'Every check a machine can make passes on this file. A person still has to confirm that the headings, reading order and picture descriptions make sense.'));
  }

  const actions = makeEl('div', 'report-actions');
  if (blocked) {
    // The reason is above, and there is nothing to press.
  } else if (errors.length && ua1) {
    const repairBtn = makeEl('button', 'btn primary', 'Repair this file');
    repairBtn.type = 'button';
    repairBtn.addEventListener('click', () => {
      const host = makeEl('div');
      card.replaceWith(host);
      repairFile(file, host, (text) => { liveStatus.textContent = text; });
      host.scrollIntoView({ block: 'start' });
    });
    actions.appendChild(repairBtn);
    actions.appendChild(makeEl('span', 'note', 'Free. Your original file is not changed.'));
  } else if (errors.length) {
    actions.appendChild(makeEl('span', 'note', 'Repair in the browser works to PDF/UA-1. The command-line tool can repair to PDF/UA-2.'));
  }
  if (actions.childNodes.length) card.appendChild(actions);

  const detail = makeEl('details', 'report-detail');
  detail.appendChild(makeEl('summary', '', 'Technical detail'));
  detail.appendChild(makeEl('p', 'mono-note',
    `${r.profile} · ${plural(r.errors, 'error')} · ${plural(r.warnings, 'warning')} · ${plural(r.checks_run, 'check')} · ${res.elapsedMs} ms · Pagetree ${res.version}`));
  if (findings.length) detail.appendChild(faultTable(findings));
  const baseName = fileName.replace(/\.pdf$/i, '') || 'document';
  const saves = makeEl('div', 'report-actions');
  const save = (label, name, content, mime) => {
    const button = makeEl('button', 'btn secondary sm', label);
    button.type = 'button';
    button.addEventListener('click', () => triggerDownload(name, content(), mime));
    saves.appendChild(button);
  };
  save('Download JSON', `${baseName}-pagetree.json`, () => JSON.stringify(r, null, 2), 'application/json');
  save('Download SARIF', `${baseName}-pagetree.sarif.json`, () => buildSarif(fileName, r, res.version), 'application/sarif+json');
  detail.appendChild(saves);
  card.appendChild(detail);

  const verdict = faults.length ? `${plural(count, 'thing')} to fix` : errors.length ? 'Statement missing' : 'Machine checks pass';
  return finish(faults.length ? 'fail' : errors.length ? 'busy' : 'pass', verdict, `${plural(r.pages ?? 0, 'page')} · ${formatSize(fileSize)}`);
}

async function inspectFile(file) {
  liveStatus.textContent = `Checking ${file.name}…`;
  let buffer;
  try {
    buffer = await file.arrayBuffer();
  } catch {
    liveStatus.textContent = `${file.name} could not be read. Check that it has not been moved, then choose it again.`;
    return;
  }
  await checkAndShow(file, buffer);
}

async function inspectFiles(fileList) {
  const files = [...fileList].filter((f) => /\.pdf$/i.test(f.name) || f.type === 'application/pdf');
  if (!files.length) {
    liveStatus.textContent = 'That is not a PDF. Choose a file whose name ends in .pdf.';
    return;
  }
  for (const f of files) {
    await inspectFile(f);
  }
}

async function runSample(url, filename, btn) {
  btn.disabled = true;
  try {
    liveStatus.textContent = 'Loading the sample…';
    const resp = await fetch(url);
    if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
    const buf = await resp.arrayBuffer();
    await checkAndShow(new File([buf], filename, { type: 'application/pdf' }), buf);
  } catch {
    liveStatus.textContent = 'The sample could not be loaded. Check your connection and try again.';
  } finally {
    btn.disabled = false;
  }
}

// Offline Ed25519 licence UI
function renderActiveLicence(payload) {
  clearEl(licPanel);
  licPanel.hidden = false;
  const tier = TIER_NAMES[payload.k] || 'Pagetree';
  const row = makeEl('div', 'licence-row');
  const summary = makeEl(
    'span',
    '',
    `${tier} licence active locally (ID ${payload.id}${payload.e ? `, ${payload.e}` : ''}).`,
  );
  const removeBtn = makeEl('button', 'btn secondary sm', 'Remove key');
  removeBtn.type = 'button';
  removeBtn.addEventListener('click', () => {
    localStorage.removeItem(STORAGE_KEY);
    activeLicence = null;
    licPanel.hidden = true;
    clearEl(licPanel);
  });
  row.appendChild(summary);
  row.appendChild(removeBtn);
  licPanel.appendChild(row);
}

function showKeyPrompt() {
  clearEl(licPanel);
  licPanel.hidden = false;
  const label = makeEl('label', '', 'Paste your offline Pagetree licence key (starts with PGT1.)');
  label.htmlFor = 'key-input';
  const row = makeEl('div', 'licence-row');
  const input = document.createElement('input');
  input.type = 'text';
  input.id = 'key-input';
  input.spellcheck = false;
  input.autocomplete = 'off';
  input.placeholder = 'PGT1.…';
  const applyBtn = makeEl('button', 'btn primary sm', 'Verify key');
  applyBtn.type = 'button';
  const msg = makeEl('div', 'note');
  msg.setAttribute('role', 'status');

  applyBtn.addEventListener('click', async () => {
    const res = await activate(input.value);
    if (!res.valid) {
      msg.textContent = res.reason;
      return;
    }
    activeLicence = res.payload;
    renderActiveLicence(res.payload);
  });

  row.appendChild(input);
  row.appendChild(applyBtn);
  licPanel.appendChild(label);
  licPanel.appendChild(row);
  licPanel.appendChild(msg);
  input.focus();
}

async function restoreLicence() {
  activeLicence = await restore();
  if (activeLicence) renderActiveLicence(activeLicence);
}

if (dropzone && fileInput) {
  fileInput.addEventListener('change', () => {
    inspectFiles(fileInput.files);
    fileInput.value = '';
  });
  for (const ev of ['dragenter', 'dragover']) {
    dropzone.addEventListener(ev, (e) => {
      e.preventDefault();
      dropzone.classList.add('over');
    });
  }
  for (const ev of ['dragleave', 'drop']) {
    dropzone.addEventListener(ev, () => dropzone.classList.remove('over'));
  }
  dropzone.addEventListener('drop', (e) => {
    e.preventDefault();
    if (e.dataTransfer && e.dataTransfer.files) inspectFiles(e.dataTransfer.files);
  });
}

if (sampleBtn) {
  sampleBtn.addEventListener('click', () => runSample('/samples/tree-permit.pdf', 'tree-permit.pdf', sampleBtn));
}
if (openKeyBtn) {
  openKeyBtn.addEventListener('click', (e) => {
    e.preventDefault();
    if (activeLicence) renderActiveLicence(activeLicence);
    else showKeyPrompt();
    licPanel.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
  });
}

restoreLicence();
