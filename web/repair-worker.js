// Repairs one PDF at a time off the main thread. The file never leaves the browser; the only
// requests are for the open fonts some repairs embed.
import init, { Repair, supply_font } from './pkg/pagetree_wasm.js';

const ready = init();
const supplied = new Set();
let current = null;

async function supplyFonts(summary) {
  const wanted = new Set(
    (summary.fonts || []).filter((f) => f.substitute && !f.embedded).map((f) => f.substitute),
  );
  let added = false;
  for (const stem of wanted) {
    if (supplied.has(stem)) continue;
    try {
      const res = await fetch(`/fonts/${stem}.ttf`);
      if (!res.ok) continue;
      supply_font(stem, new Uint8Array(await res.arrayBuffer()));
      supplied.add(stem);
      added = true;
    } catch {
      // Offline: the font stays missing and the summary says so.
    }
  }
  return added;
}

function start(bytes, rebuild) {
  if (current) current.free();
  current = null;
  current = new Repair(bytes, rebuild);
  return JSON.parse(current.summary());
}

async function prepare({ data, rebuild }) {
  const bytes = new Uint8Array(data);
  let summary = start(bytes, rebuild);
  if (await supplyFonts(summary)) summary = start(bytes, rebuild);
  // The page draws the pictures from this copy; a file without any doesn't need it.
  const draft = summary.figures && summary.figures.length ? current.draft().buffer : null;
  return { summary, draft };
}

function save({ answers }) {
  current.clear_edits();
  if (answers.title) current.set_title(answers.title);
  if (answers.language) current.set_language(answers.language);
  for (const [id, text] of answers.alt) current.set_alt(id, text);
  for (const id of answers.hidden) current.hide_figure(id);
  for (const [id, text] of answers.labels) current.set_label(id, text);
  for (const [id, level] of answers.headings) current.set_heading(id, level);
  if (answers.declare !== null) current.set_declare(answers.declare);
  const pdf = current.save();
  const result = JSON.parse(current.saved_report());
  if (result.error || !pdf.length) throw new Error(result.error || 'the file could not be written');
  return { result, pdf: pdf.buffer };
}

self.onmessage = async ({ data: msg }) => {
  try {
    await ready;
    const out = msg.kind === 'prepare' ? await prepare(msg) : save(msg);
    self.postMessage({ id: msg.id, ok: true, ...out }, [out.pdf, out.draft].filter(Boolean));
  } catch (err) {
    self.postMessage({ id: msg.id, ok: false, error: String((err && err.message) || err) });
  }
};
