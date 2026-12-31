// Repair a folder of PDFs in the browser. Every file is repaired and listed; saving more than FREE of
// them together needs a licence key.
import { activate, restore, STORAGE_KEY, TIER_NAMES } from './licence.js';
import { BLOCKED, LAST, RULES, chooseLanguage, el, failing, plural, repairFile } from './repair.js';
import { csv, parts, zip } from './zip.js';

export const FREE = 3;
const LIMIT_MS = 180000;
const HEAP_MAX = 600e6;

const LABEL = {
  waiting: 'Waiting',
  working: 'Repairing',
  passes: 'Passed already',
  ready: 'Checks pass',
  left: 'Needs you',
  blocked: 'Not changed',
  failed: 'Not repaired',
};
const FILTERS = [
  ['all', 'All files', () => true],
  ['left', 'Need you', (r) => r.state === 'left'],
  ['ready', 'Checks pass', (r) => r.state === 'ready' || r.state === 'passes'],
  ['none', 'Not changed', (r) => r.state === 'blocked' || r.state === 'failed'],
];

/** Repair files in a few workers at once. A worker that fails, stalls or grows large is replaced. */
class Pool {
  constructor() {
    const cores = navigator.hardwareConcurrency || 2;
    this.size = Math.max(1, Math.min(navigator.deviceMemory < 4 ? 2 : 4, cores - 1));
    this.stopped = false;
    this.live = new Set();
  }

  stop() {
    this.stopped = true;
    for (const cancel of this.live) cancel();
  }

  async run(items, task, done) {
    let at = 0;
    const lane = async () => {
      let worker = null;
      while (at < items.length && !this.stopped) {
        const item = items[at];
        at += 1;
        worker ||= new Worker('/repair-worker.js', { type: 'module' });
        const res = await this.one(worker, item, task);
        if (!res.ok || res.heap > HEAP_MAX) {
          worker.terminate();
          worker = null;
        }
        if (!res.stopped) done(item, res);
      }
      if (worker) worker.terminate();
    };
    await Promise.all(Array.from({ length: Math.min(this.size, items.length) }, lane));
  }

  async one(worker, item, task) {
    let message;
    try {
      message = await task(item);
    } catch {
      return { ok: false, error: 'the file could not be read. Check that it has not been moved' };
    }
    if (this.stopped) return { ok: false, stopped: true };
    return new Promise((resolve) => {
      let timer = 0;
      const end = (res) => {
        clearTimeout(timer);
        this.live.delete(cancel);
        resolve(res);
      };
      const cancel = () => end({ ok: false, stopped: true });
      this.live.add(cancel);
      timer = setTimeout(() => end({ ok: false, error: 'it took longer than three minutes' }), LIMIT_MS);
      worker.onmessage = ({ data }) => end(data);
      worker.onerror = () => end({ ok: false, error: 'the repair stopped unexpectedly' });
      worker.postMessage(message, [message.data]);
    });
  }
}

const sentence = (text) => `${text[0].toUpperCase()}${text.slice(1)}`;

/** What is still wrong with a saved file, in plain words. */
function leftovers({ title, blanks, bare, scanned = [], unreadable = [], textless, report }) {
  const out = [];
  if (!title) out.push('The file needs a title.');
  if (blanks) out.push(`${plural(blanks, 'picture needs', 'pictures need')} a description.`);
  if (bare) out.push(`${plural(bare, 'form field needs', 'form fields need')} a label.`);
  if (scanned.length) out.push(`${plural(scanned.length, 'page is a scan', 'pages are scans')} with no text.`);
  if (unreadable.length) out.push(`${plural(unreadable.length, 'page has', 'pages have')} text that cannot be read as letters.`);
  if (textless && !scanned.length && !unreadable.length) out.push('Some pages have no readable text.');
  const rules = failing(report).filter((r) => !LAST.has(r));
  for (const r of rules) {
    // A title, description or label counted above also fails its own rule.
    if ((/title/.test(r) && !title) || (r === 'ua-figure-alt' && blanks) || (r === 'ua-form-tu' && bare)) continue;
    const text = (RULES[r] && RULES[r][1]) || `${sentence(report.findings.find((f) => f.rule === r).message)}.`;
    if (!out.includes(text)) out.push(text);
  }
  return out;
}

/** What Pagetree filled in by itself, so a person knows what to read through. */
function guesses(s) {
  const out = [];
  if (!s.title && s.title_suggestion) out.push('title taken from the first heading');
  if (!s.language) out.push('language chosen for the folder');
  const alts = s.figures.filter((f) => f.suggested && f.alt).length;
  if (alts) out.push(`${plural(alts, 'picture description')} taken from captions`);
  const labels = s.fields.filter((f) => f.suggested && f.label).length;
  if (labels) out.push(`${plural(labels, 'field label')} taken from nearby words`);
  if (!s.kept_tags) out.push('new tags: check headings, tables and reading order');
  if (s.fonts.some((f) => f.embedded)) out.push('missing fonts replaced by ones of the same width');
  return out;
}

/** Give every file its own path, so nothing in the ZIP overwrites anything else. */
export function uniquePaths(files) {
  const used = new Set();
  return files.map(({ file, path }) => {
    let p = path;
    for (let n = 2; used.has(p.toLowerCase()); n += 1) p = path.replace(/(\.pdf)?$/i, (ext) => ` (${n})${ext}`);
    used.add(p.toLowerCase());
    return { file, path: p };
  });
}

/** Repair `files` (`{ file, path }`) and show them in `host`. */
export function repairFolder(files, host, say = () => {}) {
  const order = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' });
  const rows = uniquePaths(files)
    .sort((a, b) => order.compare(a.path, b.path))
    .map((f) => ({ ...f, state: 'waiting', left: [], check: [], edited: false }));
  const roots = new Set(rows.map((r) => (r.path.includes('/') ? r.path.split('/')[0] : '')));
  const root = roots.size === 1 ? [...roots][0] : '';
  const within = (r) => (root ? r.path.slice(root.length + 1) : r.path);

  let licence = null;
  let unsaved = false;
  let filter = 'all';
  let running = true;
  const pool = new Pool();

  host.replaceChildren();
  const card = el('article', 'report-card repair folder');
  const list = el('div');
  const editor = el('div', 'folder-editor');
  editor.hidden = true;
  card.append(list, editor);
  host.append(card);

  // Heading and progress
  const head = el('div', 'report-head');
  const name = el('div');
  name.append(el('div', 'report-file', root || `${rows.length.toLocaleString('en-GB')} PDFs`));
  const meta = el('div', 'report-meta');
  name.append(meta);
  const stamp = el('div', 'stamp busy', 'Working');
  head.append(name, stamp);
  const track = el('div', 'folder-progress');
  const bar = el('progress');
  bar.max = rows.length;
  bar.value = 0;
  bar.setAttribute('aria-label', 'Files repaired');
  const stopButton = el('button', 'btn secondary sm', 'Stop');
  stopButton.type = 'button';
  track.append(bar, stopButton);

  // Language for files that don't state one
  const langWrap = el('div', 'folder-start');
  const lang = el('select');
  lang.id = 'folder-language';
  chooseLanguage(lang, navigator.language || 'en-US');
  const langLabel = el('label', '', 'Language of files that do not say');
  langLabel.htmlFor = lang.id;
  const go = el('button', 'btn primary', `Repair ${plural(rows.length, 'PDF')}`);
  go.type = 'button';
  langWrap.append(langLabel, lang, go);

  // List
  const filters = el('div', 'folder-filters');
  filters.setAttribute('role', 'group');
  filters.setAttribute('aria-label', 'Show');
  const chips = FILTERS.map(([key, label, test]) => {
    const b = el('button', 'folder-chip');
    b.type = 'button';
    b.addEventListener('click', () => { filter = key; refresh(); });
    filters.append(b);
    return { b, key, label, test };
  });
  const ul = el('ul', 'folder-list');
  ul.tabIndex = 0;
  ul.setAttribute('aria-label', 'Files');
  const empty = el('p', 'note', 'No files here.');
  for (const r of rows) {
    const li = el('li');
    const main = el('div', 'folder-name');
    const at = within(r).lastIndexOf('/');
    if (at > 0) main.append(el('span', 'note', within(r).slice(0, at + 1)));
    main.append(el('strong', '', within(r).slice(at + 1)));
    const detail = el('div', 'folder-detail');
    main.append(detail);
    const state = el('span', 'folder-state');
    const act = el('div', 'folder-act');
    li.append(main, state, act);
    ul.append(li);
    r.node = { li, state, detail, act };
  }

  const save = el('section', 'folder-save');
  save.hidden = true;
  const saved = el('div', 'repair-result');
  saved.setAttribute('role', 'status');
  list.append(head, langWrap, track, filters, ul, empty, save);
  track.hidden = true;
  filters.hidden = true;

  const count = (state) => rows.filter((r) => r.state === state).length;
  const copies = () => rows.filter((r) => r.blob);

  function paint(r) {
    const { li, state, detail, act } = r.node;
    li.dataset.state = r.state;
    state.textContent = LABEL[r.state];
    detail.replaceChildren();
    const lines = r.left.slice(0, 3);
    lines.forEach((t) => detail.append(el('p', '', t)));
    if (r.left.length > lines.length) detail.append(el('p', 'note', `And ${plural(r.left.length - lines.length, 'other fault')}.`));
    if (r.check.length) detail.append(el('p', 'note', `Check: ${r.check.join('; ')}.`));
    if (r.edited) detail.append(el('p', 'note', 'Your answers are saved in this copy.'));
    act.replaceChildren();
    if ((r.blob || r.state === 'passes') && !running) {
      const b = el('button', 'btn secondary sm', r.state === 'left' ? 'Open and fix' : 'Open');
      b.type = 'button';
      b.append(el('span', 'visually-hidden', ` ${within(r)}`));
      b.addEventListener('click', () => open(r));
      act.append(b);
    }
  }

  function refresh() {
    for (const c of chips) {
      const n = rows.filter(c.test).length;
      c.b.textContent = `${c.label} ${n.toLocaleString('en-GB')}`;
      c.b.setAttribute('aria-pressed', String(c.key === filter));
    }
    const { test } = FILTERS.map(([key, , t]) => ({ key, test: t })).find((f) => f.key === filter);
    let shown = 0;
    for (const r of rows) {
      const on = test(r);
      r.node.li.hidden = !on;
      if (on) shown += 1;
    }
    empty.hidden = shown > 0;
  }

  function settle(r, res) {
    if (!res.ok || res.summary.status === 'error') {
      r.state = 'failed';
      r.left = [`The file may be damaged. The repair reported: ${res.error || res.summary.error}.`];
      return;
    }
    const s = res.summary;
    if (BLOCKED[s.status]) {
      r.state = 'blocked';
      r.left = [`${BLOCKED[s.status][0]}. ${BLOCKED[s.status][1]}`];
      return;
    }
    r.pages = s.before.pages;
    r.before = failing(s.before).filter((f) => !LAST.has(f)).length;
    r.title = s.title || s.title_suggestion || '';
    r.language = s.language || lang.value;
    if (!res.pdf) {
      r.state = 'passes';
      r.after = 0;
      r.check = ['nothing was changed, so there is no copy. Open it to read it through and record that it meets PDF/UA'];
      return;
    }
    r.blob = new Blob([res.pdf], { type: 'application/pdf' });
    r.crc = res.crc;
    r.check = guesses(s);
    r.left = leftovers({
      title: r.title,
      blanks: s.figures.filter((f) => !f.alt).length,
      bare: s.fields.filter((f) => !f.label).length,
      scanned: s.scanned_pages,
      unreadable: s.unreadable_pages,
      report: res.result.report,
    });
    r.after = failing(res.result.report).filter((f) => !LAST.has(f)).length;
    r.state = r.left.length ? 'left' : 'ready';
  }

  async function start() {
    langWrap.hidden = true;
    stamp.textContent = 'Working';
    track.hidden = false;
    filters.hidden = false;
    refresh();
    say(`Repairing ${plural(rows.length, 'PDF')}…`);
    let finished = 0;
    const tell = () => {
      bar.value = finished;
      meta.textContent = `${finished.toLocaleString('en-GB')} of ${rows.length.toLocaleString('en-GB')} done`;
    };
    tell();
    await pool.run(rows, async (r) => {
      r.state = 'working';
      paint(r);
      return { kind: 'batch', language: lang.value, data: await r.file.arrayBuffer() };
    }, (r, res) => {
      settle(r, res);
      unsaved = true;
      finished += 1;
      tell();
      paint(r);
      refresh();
    });
    if (!card.isConnected) return;
    running = false;
    track.hidden = true;
    for (const r of rows) {
      if (r.state === 'waiting' || r.state === 'working') {
        r.state = 'failed';
        r.left = ['Stopped before this file was repaired.'];
      }
      paint(r);
    }
    summarise();
    say(`Finished. ${plural(copies().length, 'file')} repaired, ${count('left').toLocaleString('en-GB')} still need you.`);
  }

  function summarise() {
    const bits = [plural(copies().length, 'repaired copy', 'repaired copies')];
    if (count('left')) bits.push(`${plural(count('left'), 'needs', 'need')} you`);
    if (count('passes')) bits.push(`${count('passes').toLocaleString('en-GB')} passed already`);
    const same = count('blocked') + count('failed');
    if (same) bits.push(`${same.toLocaleString('en-GB')} not changed`);
    meta.textContent = bits.join(' · ');
    const clear = !count('left') && !count('blocked') && !count('failed');
    stamp.className = `stamp ${clear ? 'pass' : 'busy'}`;
    stamp.textContent = clear ? 'Machine checks pass' : 'Repaired, work left';
    refresh();
    offer();
  }

  // Saving
  const unlocked = () => !!licence || rows.length <= FREE;

  function sheet() {
    const yes = (r) => (r.blob ? 'Yes' : 'No');
    return csv([
      ['File', 'Result', 'Repaired copy', 'Pages', 'Kinds of fault before', 'Kinds of fault left', 'Title', 'Language', 'Still to do', 'Filled in by Pagetree, please check', 'Answers added by a person'],
      ...rows.map((r) => [
        within(r), LABEL[r.state], yes(r), r.pages ?? '', r.before ?? '', r.after ?? '', r.title || '', r.language || '',
        r.left.join(' '), r.check.join('; '), r.edited ? 'Yes' : 'No',
      ]),
    ]);
  }

  function fetchable(blob, filename, text) {
    const a = el('a', '', text);
    a.href = URL.createObjectURL(blob);
    a.download = filename;
    return a;
  }

  const base = () => `${(root || 'pdfs').replace(/[^\p{L}\p{N} ._-]+/gu, '-')}-repaired`;

  async function saveZip() {
    const chosen = unlocked() ? copies() : copies().slice(0, FREE);
    const groups = parts(chosen.map((r) => ({ path: r.path, blob: r.blob, crc: r.crc })));
    const links = groups.map((g, i) => {
      const many = groups.length > 1 ? `-part-${i + 1}` : '';
      return fetchable(zip(g), `${base()}${many}.zip`, many ? `Download part ${i + 1} of ${groups.length}` : 'Download it again');
    });
    saved.replaceChildren(el('p', '', links.length > 1
      ? `The folder is large, so it comes in ${links.length} ZIP files. Download each one.`
      : `Saved ${plural(chosen.length, 'file')}. Names and folders are the same as yours, so keep your originals somewhere else.`));
    links.forEach((a) => { const p = el('p'); p.append(a); saved.append(p); });
    if (links.length === 1) links[0].click();
    if (chosen.length === copies().length) unsaved = false;
  }

  function offer() {
    const all = copies().length;
    save.hidden = false;
    save.replaceChildren(el('h3', '', 'Save'));
    const line = el('div', 'folder-buttons');
    if (all) {
      const z = el('button', 'btn primary', unlocked() || all <= FREE
        ? `Save ${plural(all, 'repaired PDF')} as a ZIP`
        : `Save the first ${FREE} as a ZIP`);
      z.type = 'button';
      z.addEventListener('click', saveZip);
      line.append(z);
    }
    if (unlocked()) {
      const c = el('button', 'btn secondary', 'Save the results as a spreadsheet');
      c.type = 'button';
      c.addEventListener('click', () => {
        const a = fetchable(new Blob([sheet()], { type: 'text/csv;charset=utf-8' }), `${base()}.csv`, 'Download the spreadsheet again');
        a.click();
        const p = el('p');
        p.append(a);
        saved.replaceChildren(p);
      });
      line.append(c);
    }
    if (line.children.length) save.append(line);
    if (licence) {
      save.append(el('p', 'note', `${TIER_NAMES[licence.k] || 'Pagetree'} licence in use.`));
    } else if (!unlocked()) {
      save.append(pro(all));
    }
    save.append(el('p', 'note', 'No copy says it meets PDF/UA unless your file already said so. Open a file, check it and tick the box to record that.'), saved);
  }

  function pro(all) {
    const box = el('div', 'folder-pro');
    box.append(
      el('h4', '', all > FREE ? `Save all ${all.toLocaleString('en-GB')} with Pagetree Pro` : 'Save the spreadsheet with Pagetree Pro'),
      el('p', '', 'Pro saves the whole folder as one ZIP, with the results as a spreadsheet, for any number of folders. It costs £249 once, with a full refund within 14 days. You can still open any file here and save it on its own for free.'),
    );
    const line = el('div', 'folder-buttons');
    const buy = el('a', 'btn primary', 'Buy Pro for £249');
    buy.href = '/buy/pro?ref=folder';
    buy.target = '_blank';
    buy.rel = 'noopener';
    line.append(buy);
    const form = el('form', 'folder-key');
    const label = el('label', '', 'Licence key');
    label.htmlFor = 'folder-key';
    const input = el('input');
    input.type = 'text';
    input.id = 'folder-key';
    input.autocomplete = 'off';
    input.spellcheck = false;
    input.placeholder = 'PGT1.…';
    const use = el('button', 'btn secondary', 'Use key');
    use.type = 'submit';
    const msg = el('p', 'note');
    msg.setAttribute('role', 'status');
    form.append(label, input, use, msg);
    form.addEventListener('submit', async (e) => {
      e.preventDefault();
      const res = await activate(input.value);
      if (!res.valid) { msg.textContent = res.reason; return; }
      unlock(res.payload);
    });
    box.append(line, el('p', 'note', 'Payment opens in a new tab. Keep this one open: when you choose “Use key in this browser” there, this folder unlocks.'), form);
    return box;
  }

  function unlock(payload) {
    if (!payload || licence) return;
    licence = payload;
    if (!running) offer();
    say(`${TIER_NAMES[payload.k] || 'Pagetree'} licence in use. The whole folder can be saved.`);
  }

  // Fixing one file
  let current = null;
  let dirty = false;

  function close() {
    if (dirty && !window.confirm('Leave this file without saving your answers?')) return false;
    if (current) current.then((c) => c && c.close());
    current = null;
    dirty = false;
    return true;
  }

  function back(r) {
    if (!close()) return;
    editor.hidden = true;
    editor.replaceChildren();
    list.hidden = false;
    const button = !r.node.li.hidden && r.node.act.querySelector('button');
    (button || chips.find((c) => c.key === filter).b).focus();
  }

  function open(r) {
    if (!close()) return;
    list.hidden = true;
    editor.hidden = false;
    const nav = el('div', 'folder-buttons');
    const home = el('button', 'btn secondary sm', 'Back to the folder');
    home.type = 'button';
    home.addEventListener('click', () => back(r));
    nav.append(home);
    const at = rows.indexOf(r);
    const next = [...rows.slice(at + 1), ...rows.slice(0, at)].find((x) => x.state === 'left');
    if (next) {
      const n = el('button', 'btn secondary sm', `Next file that needs you: ${within(next).split('/').pop()}`);
      n.type = 'button';
      n.addEventListener('click', () => open(next));
      nav.append(n);
    }
    const box = el('div');
    box.addEventListener('input', () => { dirty = true; });
    editor.replaceChildren(nav, box);
    // Once someone has answered, carry on from that copy so the answers aren't asked for again.
    const source = r.edited ? new File([r.blob], r.file.name, { type: 'application/pdf' }) : r.file;
    const mine = current = repairFile(source, box, say, {
      language: lang.value,
      onSave(res) {
        r.blob = new Blob([res.pdf], { type: 'application/pdf' });
        r.crc = res.crc;
        r.edited = true;
        r.title = res.title;
        r.language = res.language;
        r.check = [];
        r.left = leftovers(res);
        r.after = failing(res.report).filter((f) => !LAST.has(f)).length;
        r.state = r.left.length ? 'left' : 'ready';
        unsaved = true;
        if (current === mine) dirty = false;
        paint(r);
        summarise();
        // A copy the free ZIP won't hold is downloaded straight away.
        return unlocked() || copies().indexOf(r) < FREE;
      },
    });
    home.focus();
    editor.scrollIntoView({ block: 'start' });
  }

  const onStorage = (e) => {
    if (e.key === STORAGE_KEY && e.newValue) restore().then(unlock);
  };
  const onLeave = (e) => {
    if (card.isConnected && (dirty || unsaved)) e.preventDefault();
  };
  window.addEventListener('storage', onStorage);
  window.addEventListener('beforeunload', onLeave);

  stopButton.addEventListener('click', () => { stopButton.disabled = true; pool.stop(); });
  go.addEventListener('click', start);
  meta.textContent = `${plural(rows.length, 'PDF')} found`;
  stamp.textContent = 'Ready';
  rows.forEach(paint);
  refresh();
  restore().then(unlock);
  say(`${plural(rows.length, 'PDF')} found. Choose Repair to start.`);
  go.focus({ preventScroll: true });

  return {
    /** False if the person chose to stay. */
    leave() {
      if ((dirty || unsaved || (running && !track.hidden)) && !window.confirm('Leave this folder? Repaired copies you have not saved will be lost.')) return false;
      pool.stop();
      if (current) current.then((c) => c && c.close());
      window.removeEventListener('storage', onStorage);
      window.removeEventListener('beforeunload', onLeave);
      return true;
    },
  };
}
