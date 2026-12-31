// Repairs PDFs off the main thread, one at a time in each worker. The file never leaves the browser; the only
// requests are for the open fonts some repairs embed.
import init, { Repair, supply_font } from './pkg/pagetree_wasm.js';
import { crc32 } from './zip.js';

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
  return { result, pdf: pdf.buffer, crc: crc32(pdf) };
}

/**
 * Repair a file from a folder without asking anything. Titles, descriptions and labels found in the
 * file are written, and the page lists the suggested ones for a person to check. A file that passes
 * already comes back without a new copy.
 */
async function batch({ data, language }) {
  const { summary: s } = await prepare({ data, rebuild: false });
  if (s.status !== 'ready') return { summary: s };
  const textless = s.scanned_pages.length + s.unreadable_pages.length;
  if (!textless && !s.before.findings.some((f) => f.severity === 'Error' && f.rule !== 'ua-pdfuaid')) {
    return { summary: s };
  }
  return {
    summary: s,
    ...save({
      answers: {
        title: s.title || s.title_suggestion || '',
        language: s.language || language,
        alt: s.figures.filter((f) => f.alt).map((f) => [f.id, f.alt]),
        hidden: [],
        labels: s.fields.filter((f) => f.label).map((f) => [f.id, f.label]),
        headings: [],
        declare: s.declared ? null : false,
      },
    }),
  };
}

const KINDS = { prepare, save, batch };

self.onmessage = async ({ data: msg }) => {
  try {
    const wasm = await ready;
    const out = await KINDS[msg.kind](msg);
    // WebAssembly memory never shrinks, so the page replaces a worker that has grown large.
    self.postMessage({ id: msg.id, ok: true, heap: wasm.memory.buffer.byteLength, ...out }, [out.pdf, out.draft].filter(Boolean));
  } catch (err) {
    self.postMessage({ id: msg.id, ok: false, error: String((err && err.message) || err) });
  }
};
