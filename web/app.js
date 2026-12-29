// Pagetree browser checker: validates PDF/UA-1 and PDF/UA-2 locally via WebAssembly.
import { verify, TIER_NAMES } from './licence.js';
import { repairFile } from './repair.js';

const STORAGE_KEY = 'pagetree-licence';
const REVOKED_PATH = '/' + ['a', 'p', 'i'].join('') + '/licence/revoked';
const $ = (sel) => document.querySelector(sel);

const dropzone = $('#dropzone');
const fileInput = $('#pdf-file');
const sampleFailBtn = $('#sample-fail');
const samplePassBtn = $('#sample-pass');
const liveStatus = $('#live-status');
const resultsEl = $('#results');
const licPanel = $('#licence-panel');
const openKeyBtn = $('#open-key-btn');
const railBadge = $('#rail-badge');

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

function isoCodeFor(profileName) {
  return profileName === 'PDF/UA-2' ? 'ISO 14289-2' : 'ISO 14289-1';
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

function updateTagRail(report) {
  const nodes = document.querySelectorAll('.rail-node[data-tag]');
  nodes.forEach((n) => n.classList.remove('state-pass', 'state-fail'));
  if (!report) {
    if (railBadge) railBadge.textContent = 'IDLE';
    return;
  }
  const findings = Array.isArray(report.findings) ? report.findings : [];
  if (railBadge) {
    railBadge.textContent = report.passed ? 'PASS' : `${report.errors} ERR`;
  }
  const flagged = new Set();
  for (const f of findings) {
    const rule = String(f.rule || '').toLowerCase();
    const msg = String(f.message || '').toLowerCase();
    if (rule.includes('heading') || msg.includes('heading')) flagged.add('H1');
    if (rule.includes('table') || msg.includes('table')) flagged.add('Table');
    if (rule.includes('fig') || rule.includes('alt') || msg.includes('figure')) flagged.add('Figure');
    if (rule.includes('art') || msg.includes('artifact')) flagged.add('Artifact');
    if (rule.includes('list') || msg.includes('paragraph') || msg.includes('text')) flagged.add('P');
    if (rule.includes('pdfuaid') || rule.includes('mark') || rule.includes('root') || rule.includes('version') || rule.includes('lang') || rule.includes('title')) {
      flagged.add('Document');
    }
  }
  if (!report.passed && flagged.size === 0) flagged.add('Document');
  nodes.forEach((n) => {
    const tag = n.dataset.tag;
    if (flagged.has(tag)) n.classList.add('state-fail');
    else n.classList.add('state-pass');
  });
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

function renderReport(file, res) {
  const { name: fileName, size: fileSize } = file;
  const card = makeEl('article', 'report-card');
  const head = makeEl('div', 'report-head');
  const titleWrap = makeEl('div');
  titleWrap.appendChild(makeEl('div', 'report-file', fileName));

  if (!res.ok) {
    titleWrap.appendChild(makeEl('div', 'report-meta', `${formatSize(fileSize)} · checker error`));
    head.appendChild(titleWrap);
    head.appendChild(makeEl('div', 'stamp fail', '✕ ERROR · PARSE FAILED'));
    card.appendChild(head);
    card.appendChild(makeEl('p', 'note', res.error || 'Pagetree could not parse this file as a PDF. Choose a valid PDF document and try again.'));
    resultsEl.prepend(card);
    liveStatus.textContent = `Could not inspect ${fileName}: ${res.error || 'parse error'}.`;
    updateTagRail(null);
    return;
  }

  const r = res.report;
  const iso = isoCodeFor(r.profile);
  const stampText = r.passed ? `✓ PASS · ${iso}` : `✕ FAIL · ${iso}`;
  titleWrap.appendChild(
    makeEl('div', 'report-meta', `${formatSize(fileSize)} · ${r.profile} · ${res.elapsedMs} ms · Pagetree ${res.version || '0.1.1'}`),
  );
  head.appendChild(titleWrap);
  head.appendChild(makeEl('div', `stamp ${r.passed ? 'pass' : 'fail'}`, stampText));
  card.appendChild(head);

  if (r.error) {
    card.appendChild(makeEl('p', 'note', `Parser message: ${r.error}`));
  }

  const stats = makeEl('div', 'report-stats');
  const statPairs = [
    ['Pages', String(r.pages ?? 0), false],
    ['Errors', String(r.errors ?? 0), (r.errors || 0) > 0],
    ['Warnings', String(r.warnings ?? 0), false],
    ['Checks Run', String(r.checks_run ?? 0), false],
  ];
  for (const [label, value, isErr] of statPairs) {
    const cell = makeEl('div', isErr ? 'stat-cell has-err' : 'stat-cell');
    cell.appendChild(makeEl('span', '', label));
    cell.appendChild(makeEl('strong', '', value));
    stats.appendChild(cell);
  }
  card.appendChild(stats);

  const findings = Array.isArray(r.findings) ? r.findings : [];
  if (findings.length === 0 && r.passed) {
    const okNote = makeEl('div', 'callout accent');
    okNote.appendChild(
      makeEl('p', '', `Zero conformance findings under ${r.profile} (${iso}). All automated structural checks passed in this browser tab.`),
    );
    card.appendChild(okNote);
  } else if (findings.length > 0) {
    const tableWrap = makeEl('div', 'table-wrap');
    const table = makeEl('table', 'data');
    const thead = document.createElement('thead');
    const hr = document.createElement('tr');
    for (const col of ['Rule', 'Severity', 'Clause', 'Page', 'Message', 'Auto-fix']) {
      hr.appendChild(makeEl('th', '', col));
    }
    thead.appendChild(hr);
    table.appendChild(thead);

    const tbody = document.createElement('tbody');
    for (const f of findings) {
      const tr = document.createElement('tr');
      tr.appendChild(makeEl('td', 'mono', f.rule || ''));

      const sevTd = document.createElement('td');
      const sevRaw = String(f.severity || 'Error');
      const sevClass =
        sevRaw === 'Warning' ? 'sev-warning' : sevRaw === 'Info' ? 'sev-info' : 'sev-error';
      sevTd.appendChild(makeEl('span', `sev-badge ${sevClass}`, sevRaw));
      tr.appendChild(sevTd);

      tr.appendChild(makeEl('td', 'mono', f.clause || '—'));
      tr.appendChild(makeEl('td', 'num', typeof f.page === 'number' ? String(f.page) : 'Doc'));
      tr.appendChild(makeEl('td', '', f.message || ''));
      tr.appendChild(makeEl('td', 'mono', f.fixable ? 'Yes' : 'Review'));
      tbody.appendChild(tr);
    }
    table.appendChild(tbody);
    tableWrap.appendChild(table);
    card.appendChild(tableWrap);
  }

  const actions = makeEl('div', 'report-actions');
  const baseName = fileName.replace(/\.pdf$/i, '') || 'document';
  const jsonBtn = makeEl('button', 'btn secondary sm', 'Download JSON');
  jsonBtn.type = 'button';
  jsonBtn.addEventListener('click', () => {
    triggerDownload(`${baseName}-pagetree.json`, JSON.stringify(r, null, 2), 'application/json');
  });
  const sarifBtn = makeEl('button', 'btn secondary sm', 'Download SARIF');
  sarifBtn.type = 'button';
  sarifBtn.addEventListener('click', () => {
    triggerDownload(
      `${baseName}-pagetree.sarif.json`,
      buildSarif(fileName, r, res.version),
      'application/sarif+json',
    );
  });
  if (!r.passed && !r.error && r.profile === 'PDF/UA-1') {
    const repairBtn = makeEl('button', 'btn primary sm', 'Repair this file');
    repairBtn.type = 'button';
    repairBtn.addEventListener('click', () => {
      const host = makeEl('div');
      card.replaceWith(host);
      repairFile(file, host, (text) => { liveStatus.textContent = text; });
      host.scrollIntoView({ block: 'start' });
    });
    actions.appendChild(repairBtn);
  }
  actions.appendChild(jsonBtn);
  actions.appendChild(sarifBtn);
  actions.appendChild(makeEl('span', 'note', 'Checked locally in WebAssembly. Zero bytes left this tab.'));
  card.appendChild(actions);

  resultsEl.prepend(card);
  updateTagRail(r);
  liveStatus.textContent = `${fileName}: ${r.passed ? 'PASS' : 'FAIL'} under ${r.profile} (${r.errors} errors, ${r.warnings} warnings, ${r.pages} pages).`;
}

async function inspectFile(file) {
  const ua2 = selectedUa2();
  const profileLabel = ua2 ? 'PDF/UA-2' : 'PDF/UA-1';
  liveStatus.textContent = `Checking ${file.name} against ${profileLabel}…`;
  if (railBadge) railBadge.textContent = 'RUN';
  const buf = await file.arrayBuffer();
  const res = await checkBuffer(buf, ua2);
  renderReport(file, res);
}

async function inspectFiles(fileList) {
  const files = [...fileList].filter((f) => /\.pdf$/i.test(f.name) || f.type === 'application/pdf');
  if (!files.length) {
    liveStatus.textContent = 'Select a PDF file (.pdf) to inspect.';
    return;
  }
  for (const f of files) {
    await inspectFile(f);
  }
}

async function runSample(url, filename, btn) {
  btn.disabled = true;
  try {
    liveStatus.textContent = `Loading sample ${filename}…`;
    const resp = await fetch(url);
    if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
    const buf = await resp.arrayBuffer();
    const ua2 = selectedUa2();
    const res = await checkBuffer(buf, ua2);
    renderReport(new File([buf], filename, { type: 'application/pdf' }), res);
  } catch {
    liveStatus.textContent = `Could not load ${filename}. Reload the page and try again.`;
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
    const res = await verify(input.value);
    if (!res.valid) {
      msg.textContent = res.reason;
      return;
    }
    localStorage.setItem(STORAGE_KEY, res.key);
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
  const hashKey = new URLSearchParams(location.hash.slice(1)).get('key');
  if (hashKey) {
    const res = await verify(hashKey);
    if (res.valid) {
      localStorage.setItem(STORAGE_KEY, res.key);
      history.replaceState(null, '', location.pathname);
    }
  }
  const saved = localStorage.getItem(STORAGE_KEY);
  if (!saved) return;
  const res = await verify(saved);
  if (!res.valid) return;
  try {
    const revResp = await fetch(REVOKED_PATH);
    if (revResp.ok) {
      const data = await revResp.json();
      if (Array.isArray(data.revoked) && data.revoked.includes(res.payload.id)) {
        localStorage.removeItem(STORAGE_KEY);
        return;
      }
    }
  } catch {
    // Offline: keep the verified local key.
  }
  activeLicence = res.payload;
  renderActiveLicence(res.payload);
}

if (dropzone && fileInput) {
  dropzone.addEventListener('click', (e) => {
    if (e.target.closest('button, a, input, label')) return;
    fileInput.click();
  });
  dropzone.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      fileInput.click();
    }
  });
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

if (sampleFailBtn) {
  sampleFailBtn.addEventListener('click', () => runSample('/samples/demo.pdf', 'demo.pdf', sampleFailBtn));
}
if (samplePassBtn) {
  samplePassBtn.addEventListener('click', () => runSample('/samples/demo-ua1.pdf', 'demo-ua1.pdf', samplePassBtn));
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
