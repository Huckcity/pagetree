// Repair a PDF in the browser: Pagetree does what a machine can be sure of, then asks for the rest.

export const el = (tag, cls, text) => {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (text !== undefined) n.textContent = text;
  return n;
};
export const plural = (n, one, many = `${one}s`) => `${n.toLocaleString('en-GB')} ${n === 1 ? one : many}`;

/** Small images of the pictures in `data`, drawn a page at a time when they scroll into view. */
function thumbnails(data) {
  let drawing = null;
  const open = () => {
    drawing ||= import('/figures.js').then((m) => m.open(data));
    return drawing;
  };
  const slots = new Map();
  const watch = new IntersectionObserver((entries) => {
    for (const e of entries) {
      const f = e.isIntersecting && slots.get(e.target);
      if (!f) continue;
      const same = [...slots].filter(([, g]) => g.page === f.page);
      same.forEach(([slot]) => { slots.delete(slot); watch.unobserve(slot); });
      open().then((d) => d.draw(f.page, same.map(([, g]) => g.marks))).catch(() => []).then((images) => {
        same.forEach(([slot], i) => {
          const image = images[i];
          if (image && image !== 'invisible') {
            image.setAttribute('aria-hidden', 'true');
            slot.replaceChildren(image);
          } else {
            slot.replaceChildren(el('span', 'note', image ? 'Nothing visible' : 'No preview'));
          }
        });
      });
    }
  }, { rootMargin: '300px' });
  return {
    add(f) {
      const slot = el('div', 'repair-thumb');
      if (f.page && f.marks.length) {
        slots.set(slot, f);
        watch.observe(slot);
      } else {
        slot.append(el('span', 'note', 'No preview'));
      }
      return slot;
    },
    close() {
      watch.disconnect();
      if (drawing) drawing.then((d) => d.close()).catch(() => {});
    },
  };
}

// Rule -> [what was repaired, what is left]. The second is shown only if the check still fails.
export const RULES = {
  'ua-marked': ['Marked the file as tagged', 'The file is not marked as tagged.'],
  'ua-suspects': ['', 'The program that made this file marked its own tags as unreliable. Check the reading order.'],
  'ua-structtree': ['Added tags, so a screen reader can follow the page', 'The file has no tags.'],
  'ua-content-tagged': ['Tagged text that had no tag', 'Some text or pictures have no tag, so a screen reader skips them.'],
  'ua-artifact-in-tagged': ['', 'Some page decoration is mixed into tagged text.'],
  'ua-tagged-in-artifact': ['', 'Some tagged text sits inside page decoration, so a screen reader may skip it.'],
  'ua-mcid-resolve': ['', 'Some tags point at text that is not there.'],
  'ua-lang': ['Set the language', 'The file does not say what language it is in.'],
  'ua-lang-valid': ['Corrected the language', 'A language setting is not a real language code.'],
  'ua-displaydoctitle': ['Set readers to show the title instead of the file name', 'Readers show the file name instead of the title.'],
  'ua-dc-title': ['Added the title', 'The file has no title.'],
  'ua-metadata': ['Added the document information', 'The document information is missing.'],
  'ua-xmp-valid': ['Rewrote damaged document information', 'The document information is damaged.'],
  'ua-figure-alt': ['Added picture descriptions', 'Some pictures have no description.'],
  'ua-formula-alt': ['Added formula descriptions', 'Some formulas have no description.'],
  'ua-form-tu': ['Labelled form fields', 'Some form fields have no label.'],
  'ua-link-contents': ['Described the links', 'Some links have no description.'],
  'ua-link-structure': ['Tagged the links', 'Some links are not tagged as links.'],
  'ua-annot-contents': ['Described comments and links', 'Some comments or links have no description.'],
  'ua-annot-structure': ['Tagged comments and stamps', 'Some comments or stamps are not tagged.'],
  'ua-annot-structparent': ['Joined links and fields to their tags', 'Some links or fields are not joined to a tag.'],
  'ua-widget-form': ['Tagged the form fields', 'Some form fields are not tagged as form fields.'],
  'ua-page-tabs': ['Set the Tab key to follow the page order', 'The Tab key may not follow the page order.'],
  'ua-table-columns': ['', 'Some tables have rows of different lengths, so cells can be read under the wrong heading.'],
  'ua-table-scope': ['', 'Some table headings do not say whether they head a row or a column.'],
  'ua-table-structure': ['', 'Some tables are tagged in the wrong order or have parts missing.'],
  'ua-list-structure': ['', 'Some lists are tagged in a way a screen reader cannot count.'],
  'ua-toc-structure': ['', 'The contents list is tagged in the wrong order.'],
  'ua-heading-order': ['Put the headings in order', 'The headings skip a level or do not start at level 1.'],
  'ua-heading-mixed': ['', 'The file mixes numbered and unnumbered headings.'],
  'ua-heading-h-multiple': ['', 'Some sections have more than one heading at the same place.'],
  'ua-font-embed': ['Stored the missing fonts in the file', 'Some fonts are not stored in the file.'],
  'ua-font-tounicode': ['Gave every letter a readable character', 'Some letters cannot be read as text.'],
  'ua-font-tounicode-invalid': ['Corrected letters that read as the wrong character', 'Some letters read as the wrong character.'],
  'ua-oc-name': ['Named the layers', 'Some layers have no name.'],
  'ua-oc-as': ['Corrected the layer settings', 'The layer settings can hide content.'],
  'ua-embedded-file': ['Named the attachments', 'Some attachments have no name.'],
  'ua-xmp-prefix': ['', 'The file states its PDF/UA version in a form readers cannot use.'],
  'ua-rolemap-standard': ['', 'Some tags have names a screen reader does not know.'],
  'ua-rolemap-target': ['', 'Some tags have names a screen reader does not know.'],
  'ua-rolemap-cycle': ['', 'Some tags are defined in terms of each other.'],
  'ua-parenttree': ['', 'Some text is not joined to its tag.'],
  'ua-structparents': ['', 'Some pages are not joined to their tags.'],
  'ua-struct-elem-p': ['', 'Some tags do not say which tag they belong to.'],
  'ua-struct-elem-s': ['', 'Some tags do not say what kind they are.'],
  'ua-empty-elem': ['', 'Some tags have nothing in them.'],
  'ua-note-id': ['', 'Some footnotes have no identifier.'],
  'ua-note-id-unique': ['', 'Some footnotes share an identifier.'],
  'ua-font-notdef': ['', 'Some text uses a character the font does not have.'],
  'ua-font-widths': ['', 'Some letter widths in the file do not match the font.'],
  'ua-font-symbolic-encoding': ['', 'A symbol font is stored in a way some readers cannot follow.'],
  'ua-font-tt-encoding': ['', 'A font is stored in a way some readers cannot follow.'],
  'ua-font-cidtogidmap': ['', 'A font does not say which shape belongs to which letter.'],
  'ua-font-cmap-embed': ['', 'A font relies on a character table that is not in the file.'],
  'ua-version': ['', 'The file is not PDF 2.0, which PDF/UA-2 needs.'],
  'ua-dest-structure': ['', 'Some bookmarks point at a page instead of a tagged part of it.'],
  'ua-goto-structure': ['', 'Some links point at a page instead of a tagged part of it.'],
  'ua-font-cidset': ['', 'A font’s own list of its characters is incomplete.'],
  'ua-font-charset': ['', 'A font’s own list of its characters is incomplete.'],
  'ua-font-cidsysteminfo': ['', 'A font and its character table do not match.'],
  'ua-font-cmap-usecmap': ['', 'A font relies on a character table that is not in the file.'],
  'ua-font-cmap-wmode': ['', 'A font gives two different directions for its text.'],
  'ua-form-reused': ['', 'Tagged content is used in more than one place, so its tags cannot be right in both.'],
  'ua-encrypt-permissions': ['', 'The security settings stop screen readers from reading the text.'],
  'ua-xfa': ['', 'This is an XFA form, which most screen readers cannot open.'],
};
export const LAST = new Set(['ua-pdfuaid']);

export const BLOCKED = {
  password: ['This file needs a password', 'Open it in a PDF reader, save a copy without the password, and choose that copy.'],
  restricted: ['The owner has restricted this file', 'It is locked against changes, and a repaired copy would drop that lock. Ask whoever made it for an unlocked copy.'],
  signed: ['This file is signed', 'Any change breaks a digital signature. Repair the file before it is signed, then sign the repaired copy.'],
  scan: ['This file is a scan', 'Its pages are pictures with no text to tag. Run text recognition (OCR) on it first, or go back to the original document. Then choose the new file.'],
};

export const LANGUAGES = [
  ['en-US', 'English (United States)'], ['en-GB', 'English (United Kingdom)'], ['en', 'English'],
  ['es', 'Spanish'], ['es-US', 'Spanish (United States)'], ['fr', 'French'], ['fr-CA', 'French (Canada)'],
  ['de', 'German'], ['it', 'Italian'], ['pt', 'Portuguese'], ['nl', 'Dutch'], ['pl', 'Polish'],
  ['cy', 'Welsh'], ['ga', 'Irish'], ['gd', 'Scottish Gaelic'], ['sv', 'Swedish'], ['da', 'Danish'],
  ['no', 'Norwegian'], ['fi', 'Finnish'], ['vi', 'Vietnamese'], ['tl', 'Tagalog'], ['zh-Hans', 'Chinese (Simplified)'],
  ['zh-Hant', 'Chinese (Traditional)'], ['ko', 'Korean'], ['ja', 'Japanese'], ['ar', 'Arabic'], ['ru', 'Russian'], ['uk', 'Ukrainian'],
];

let worker = null;
let nextId = 1;
const waiting = new Map();

function ask(message, transfer = []) {
  if (!worker) {
    worker = new Worker('/repair-worker.js', { type: 'module' });
    worker.onmessage = ({ data }) => {
      const done = waiting.get(data.id);
      waiting.delete(data.id);
      if (done) done(data);
    };
    worker.onerror = () => {
      worker = null;
      for (const done of waiting.values()) done({ ok: false, error: 'the repair stopped unexpectedly' });
      waiting.clear();
    };
  }
  const id = nextId++;
  return new Promise((resolve) => {
    waiting.set(id, resolve);
    worker.postMessage({ ...message, id }, transfer);
  });
}

export const failing = (report) =>
  [...new Set(report.findings.filter((f) => f.severity === 'Error').map((f) => f.rule))];

function section(parent, title, note) {
  const s = el('section', 'repair-step');
  s.append(el('h3', '', title));
  if (note) s.append(el('p', 'note', note));
  parent.append(s);
  return s;
}

function ruleList(rules, report) {
  const ul = el('ul', 'repair-left');
  for (const rule of rules) {
    const found = report.findings.filter((f) => f.rule === rule && f.severity === 'Error');
    const li = el('li');
    li.append(el('span', '', (RULES[rule] && RULES[rule][1]) || `${found[0].message}.`));
    const d = el('details');
    d.append(el('summary', '', 'Technical detail'));
    for (const f of found.slice(0, 5)) {
      d.append(el('p', 'mono-note', `${f.clause}: ${f.message}${f.page ? ` (page ${f.page})` : ''}`));
    }
    li.append(d);
    ul.append(li);
  }
  return ul;
}

/** Fill `select` with languages and choose the closest to `wanted`. */
export function chooseLanguage(select, wanted, keep = false) {
  const known = LANGUAGES.find(([c]) => c.toLowerCase() === wanted.toLowerCase())
    || LANGUAGES.find(([c]) => c === wanted.split('-')[0]);
  if (!known && keep) select.append(new Option(wanted, wanted));
  LANGUAGES.forEach(([c, n]) => select.append(new Option(n, c)));
  select.value = known ? known[0] : keep ? wanted : 'en';
}

/**
 * Repair `file` and show the result in `host`. `say` updates the page's status line.
 *
 * A folder passes `language` for files that don't state one, and `onSave`, which gets each saved copy
 * and returns true when the folder keeps it, so it isn't downloaded on its own as well.
 */
export async function repairFile(file, host, say = () => {}, { language = '', onSave = null } = {}) {
  const view = URL.createObjectURL(file);
  host.replaceChildren();
  const card = el('article', 'report-card repair');
  const head = el('div', 'report-head');
  const name = el('div');
  name.append(el('div', 'report-file', file.name));
  const meta = el('div', 'report-meta', 'Repairing…');
  name.append(meta);
  const stamp = el('div', 'stamp busy', 'Working');
  head.append(name, stamp);
  const body = el('div');
  card.append(head, body);
  host.append(card);

  const setStamp = (kind, text) => {
    stamp.className = `stamp ${kind}`;
    stamp.textContent = text;
  };
  const stop = (title, text) => {
    setStamp('fail', 'Not changed');
    meta.textContent = 'Your file has not been changed.';
    const s = section(body, title);
    s.append(el('p', '', text));
    say(`${file.name}: ${title}.`);
  };

  let thumbs = null;

  async function load(rebuild) {
    if (thumbs) thumbs.close();
    thumbs = null;
    body.replaceChildren();
    setStamp('busy', 'Working');
    meta.textContent = 'Repairing…';
    say(`Repairing ${file.name}…`);
    let data;
    try {
      data = await file.arrayBuffer();
    } catch {
      return stop('This file could not be read', 'Check that it has not been moved, then choose it again.');
    }
    const res = await ask({ kind: 'prepare', data, rebuild }, [data]);
    if (!card.isConnected) return undefined;
    if (!res.ok || res.summary.status === 'error') {
      return stop('Pagetree could not repair this file', `The file may be damaged. The repair reported: ${res.error || res.summary.error}.`);
    }
    if (BLOCKED[res.summary.status]) return stop(...BLOCKED[res.summary.status]);
    if (res.draft) thumbs = thumbnails(res.draft);
    return show(res.summary, rebuild);
  }

  function pageLink(page) {
    const a = el('a', '', `See page ${page}`);
    a.href = `${view}#page=${page}`;
    a.target = '_blank';
    a.rel = 'noopener';
    return a;
  }

  function show(s, rebuild) {
    const pages = s.before.pages;
    meta.textContent = `${plural(pages, 'page')} · ${s.kept_tags ? 'your own tags kept' : 'new tags added'}`;

    const left = failing(s.after);
    const asked = new Set(['ua-dc-title', 'ua-displaydoctitle', 'ua-lang', 'ua-lang-valid', 'ua-form-tu', 'ua-heading-order', 'ua-figure-alt', 'ua-formula-alt']);
    const fixed = failing(s.before).filter((r) => !left.includes(r) && !asked.has(r) && !LAST.has(r));
    const done = [...new Set(fixed.map((r) => (RULES[r] && RULES[r][0]) || '').filter(Boolean))];
    const other = fixed.filter((r) => !(RULES[r] && RULES[r][0])).length;
    if (other) done.push(`Corrected ${plural(other, 'smaller fault')} in the file's structure`);

    const swaps = s.fonts.filter((f) => f.embedded);
    if (swaps.length && !done.length) done.push('Stored some of the missing fonts in the file');
    const auto = section(body, 'Repaired for you');
    if (done.length) {
      const ul = el('ul', 'repair-done');
      done.forEach((t) => ul.append(el('li', '', t)));
      auto.append(ul);
    } else {
      auto.append(el('p', '', 'Nothing needed repairing without you.'));
    }
    if (swaps.length) {
      auto.append(el('p', 'note', `Fonts replaced by an open font with the same widths: ${swaps.map((f) => f.name).join(', ')}. Letter shapes can differ slightly, so compare a page with your original.`));
    }
    auto.append(el('p', 'note', s.kept_tags
      ? 'Pagetree kept the tags already in your file.'
      : 'Pagetree wrote new tags from the look of each page. On real published documents its tags matched the publisher’s own about 41% of the time, so check headings, tables and reading order before you publish.'));

    const form = el('form', 'repair-form');
    form.noValidate = true;
    body.append(form);

    // Title and language
    const basics = section(form, 'Title and language');
    const field = (parent, label, control, hint) => {
      const id = `r${nextId++}`;
      const wrap = el('div', 'repair-field');
      const l = el('label', '', label);
      l.htmlFor = id;
      control.id = id;
      wrap.append(l);
      if (hint) {
        const h = el('div', 'note', hint);
        h.id = `${id}h`;
        control.setAttribute('aria-describedby', h.id);
        wrap.append(h);
      }
      wrap.append(control);
      parent.append(wrap);
      return wrap;
    };
    const title = el('input');
    title.type = 'text';
    title.value = s.title || s.title_suggestion || '';
    field(basics, 'Document title', title, s.title
      ? 'This is the title already in the file. Change it if it does not say what the document is.'
      : s.title_suggestion
        ? 'The file had no usable title. This one comes from its first heading.'
        : 'The file has no usable title. Say what the document is, as you would on a web page.');
    const lang = el('select');
    chooseLanguage(lang, s.language || language || navigator.language || 'en-US', !!s.language);
    field(basics, 'Main language', lang, s.language ? '' : 'The file does not say. A screen reader uses this to choose its voice.');

    // Pictures
    const alt = new Map();
    const decorative = new Map();
    const isHidden = (f) => decorative.has(f) && decorative.get(f).checked;
    if (s.figures.length) {
      const missing = s.figures.filter((f) => !f.alt).length;
      const box = section(form, `Pictures (${s.figures.length.toLocaleString('en-GB')})`,
        `${missing ? `${plural(missing, 'picture needs', 'pictures need')} a description.` : 'Every picture has a description.'} Say what the picture tells the reader. For a logo, give the name on it. If it is only there for looks, such as a border, a background or a divider, mark it as decorative and a screen reader will pass over it. When one picture comes in several pieces, describe the first piece and mark the others.`);
      const add = (f, i, parent) => {
        const t = el('textarea');
        t.rows = 2;
        t.value = f.alt;
        const where = [f.page ? `page ${f.page}` : '', f.place || ''].filter(Boolean).join(', ');
        const row = el('div', 'repair-picture');
        const side = el('div');
        row.append(thumbs.add(f), side);
        parent.append(row);
        const w = field(side, `Picture ${i + 1}${where ? ` (${where})` : ''}`, t,
          f.suggested ? 'Taken from the caption. Check that it describes the picture.' : '');
        const foot = el('div', 'repair-foot');
        if (f.can_hide) {
          const box = el('input');
          box.type = 'checkbox';
          box.id = `r${nextId++}`;
          const l = el('label');
          l.htmlFor = box.id;
          l.append(box, document.createTextNode('Decorative'), el('span', 'visually-hidden', ` (picture ${i + 1})`));
          foot.append(l);
          const words = f.words && el('p', 'note', `These words are drawn in the picture and will not be read out: “${f.words.length > 160 ? `${f.words.slice(0, 160)}…` : f.words}”`);
          if (words) words.setAttribute('role', 'status');
          box.addEventListener('change', () => {
            t.disabled = box.checked;
            row.classList.toggle('hidden-picture', box.checked);
            if (words && box.checked) w.append(words);
            else if (words) words.remove();
          });
          decorative.set(f, box);
        } else {
          foot.append(el('span', 'note', 'Shares its tag with a link or other content, so it needs a description.'));
        }
        if (f.page) foot.append(pageLink(f.page));
        w.append(foot);
        if (!f.alt) row.classList.add('needs');
        alt.set(f, t);
      };
      const rows = s.figures.map((f, i) => [f, i]);
      const first = rows.filter(([f]) => !f.alt || f.suggested);
      const rest = rows.filter(([f]) => f.alt && !f.suggested);
      batches(box, first, add, 'picture');
      if (rest.length) {
        const d = el('details');
        d.append(el('summary', '', `${plural(rest.length, 'picture')} already described`));
        box.append(d);
        batches(d, rest, add, 'picture');
      }
    }

    // Form fields
    const labels = new Map();
    if (s.fields.length) {
      const guessed = s.fields.filter((f) => f.suggested).length;
      const box = section(form, `Form fields (${s.fields.length.toLocaleString('en-GB')})`,
        guessed
          ? `${plural(guessed, 'field')} had no label. The suggestions come from the words beside each field. A screen reader reads the label aloud when someone reaches the field.`
          : 'Every field has a label. A screen reader reads it aloud when someone reaches the field.');
      const add = (f, i, parent) => {
        const t = el('input');
        t.type = 'text';
        t.value = f.label;
        const w = field(parent, `Field ${i + 1}${f.page ? ` (page ${f.page})` : ''}`, t, f.name ? `Name in the file: ${f.name}` : '');
        if (!f.label) w.classList.add('needs');
        labels.set(f, t);
      };
      const rows = s.fields.map((f, i) => [f, i]);
      const first = rows.filter(([f]) => f.suggested || !f.label);
      const rest = rows.filter(([f]) => !f.suggested && f.label);
      batches(box, first, add, 'field');
      if (rest.length) {
        const d = el('details');
        d.append(el('summary', '', `${plural(rest.length, 'field')} already labelled`));
        box.append(d);
        batches(d, rest, add, 'field');
      }
    }

    // Headings
    const headings = [];
    if (s.headings.length) {
      const box = section(form, `Headings (${s.headings.length.toLocaleString('en-GB')})`,
        'Level 1 is the main heading, level 2 a section inside it, and so on. Start at level 1 and do not skip a level going down.');
      const d = el('details');
      d.open = left.includes('ua-heading-order') || s.headings.length <= 12;
      d.append(el('summary', '', 'Check heading levels'));
      box.append(d);
      batches(d, s.headings.map((h, i) => [h, i]), (h, i, parent) => {
        const row = el('div', 'repair-heading');
        const sel = el('select');
        for (let n = 1; n <= 6; n += 1) sel.append(new Option(`Level ${n}`, String(n)));
        sel.value = String(h.level);
        const words = h.text || 'No readable text';
        sel.setAttribute('aria-label', `Heading level for: ${words}`);
        const text = el('span', '', words);
        const indent = () => { text.style.paddingInlineStart = `${(Number(sel.value) - 1) * 14}px`; };
        sel.addEventListener('change', indent);
        indent();
        row.append(sel, text, el('span', 'note', h.page ? `page ${h.page}` : ''));
        parent.append(row);
        headings.push([h, sel]);
      }, 'heading', 60);
    }

    // What the browser can't repair
    const stuck = left.filter((r) => !asked.has(r) && !LAST.has(r));
    const textless = s.scanned_pages.length + s.unreadable_pages.length;
    if (stuck.length || textless) {
      const box = section(form, 'Not repaired',
        'These need the original document, or a PDF editor that can change tags.');
      const pageNames = (p) => `${p.length === 1 ? 'Page' : 'Pages'} ${p.slice(0, 12).join(', ')}${p.length > 12 ? ' and more' : ''}`;
      if (s.scanned_pages.length) {
        box.append(el('p', '', `${pageNames(s.scanned_pages)} ${s.scanned_pages.length === 1 ? 'is a scan' : 'are scans'} with no text. Run text recognition (OCR) on the file first.`));
      }
      if (s.unreadable_pages.length) {
        box.append(el('p', '', `${pageNames(s.unreadable_pages)}: the file does not say which letters some of the text is, so a screen reader cannot read it. Export the PDF again from the original document, or run text recognition (OCR).`));
      }
      const absent = [...new Set(s.fonts.filter((f) => !f.embedded).map((f) => f.name))];
      if (stuck.includes('ua-font-embed') && absent.length) {
        box.append(el('p', '', `Fonts missing from the file: ${absent.join(', ')}. Export the PDF again from the original document with fonts embedded.`));
      }
      if (stuck.length) box.append(ruleList(stuck, s.after));
      if (s.kept_tags && stuck.some((r) => /table|list|content|mcid|structure|structparent|rolemap|parenttree|suspects|artifact/.test(r))) {
        const b = el('button', 'btn secondary sm', 'Replace all tags with new ones');
        b.type = 'button';
        b.addEventListener('click', () => load(true));
        const p = el('p', 'note', 'This usually clears the tag faults, but it discards the tags in your file, including any that are right. Descriptions and changes you made here are lost.');
        box.append(p, b);
      }
    }
    if (rebuild) {
      const b = el('button', 'btn secondary sm', 'Keep my file’s own tags instead');
      b.type = 'button';
      b.addEventListener('click', () => load(false));
      auto.append(b);
    }

    // Save
    const end = section(form, 'Save');
    const agree = el('input');
    agree.type = 'checkbox';
    agree.id = `r${nextId++}`;
    const al = el('label', 'repair-agree');
    al.htmlFor = agree.id;
    al.append(agree, el('span', '', 'I have checked the title, descriptions, labels, headings and reading order. Record in the file that it meets PDF/UA if every machine check passes.'));
    const go = el('button', 'btn primary', 'Save repaired PDF');
    go.type = 'submit';
    const out = el('div', 'repair-result');
    out.setAttribute('role', 'status');
    end.append(al, go, out);

    form.addEventListener('submit', async (e) => {
      e.preventDefault();
      go.disabled = true;
      out.replaceChildren(el('p', 'note', 'Saving…'));
      const written = (controls) =>
        [...controls].map(([f, t]) => [f.id, t.value.trim()]).filter(([, t]) => t);
      const answers = {
        title: title.value.trim(),
        language: lang.value,
        alt: written([...alt].filter(([f]) => !isHidden(f))),
        hidden: s.figures.filter(isHidden).map((f) => f.id),
        labels: written(labels),
        headings: headings.filter(([h, sel]) => Number(sel.value) !== h.level).map(([h, sel]) => [h.id, Number(sel.value)]),
        declare: agree.checked ? true : s.declared ? null : false,
      };
      // Items in a batch nobody opened still count as blank.
      const blank = (items, controls, was) =>
        items.filter((f) => !(controls.has(f) ? controls.get(f).value : f[was]).trim()).length;
      const blanks = blank(s.figures.filter((f) => !isHidden(f)), alt, 'alt');
      const bare = blank(s.fields, labels, 'label');
      if (!answers.title || blanks || bare || textless) answers.declare = s.declared ? null : false;
      const res = await ask({ kind: 'save', answers });
      go.disabled = false;
      out.replaceChildren();
      if (!res.ok) {
        out.append(el('p', '', `The file could not be saved: ${res.error}. Your original has not been changed.`));
        return;
      }
      const url = URL.createObjectURL(new Blob([res.pdf], { type: 'application/pdf' }));
      const a = el('a', '', 'Download it again');
      a.href = url;
      a.download = `${file.name.replace(/\.pdf$/i, '')}-accessible.pdf`;

      const remain = failing(res.result.report).filter((r) => !LAST.has(r));
      const people = [];
      if (!answers.title) people.push('the title');
      if (blanks) people.push(plural(blanks, 'picture description'));
      if (bare) people.push(plural(bare, 'field label'));
      const clear = !remain.length && !people.length && !textless;
      setStamp(clear ? 'pass' : 'busy', clear ? 'Machine checks pass' : 'Saved, work left');
      out.append(el('p', '', clear
        ? 'Saved. Every check a machine can make passes on this file.'
        : `Saved. ${people.length ? `Still blank: ${people.join(', ')}. ` : ''}${remain.length ? `${plural(remain.length, 'kind of fault is', 'kinds of fault are')} left. ` : ''}${textless ? 'Some pages still have no readable text.' : ''}`));
      if (remain.length) out.append(ruleList(remain, res.result.report));
      out.append(el('p', 'note', res.result.declared
        ? 'The file says it meets PDF/UA-1. A machine cannot judge whether a description or a reading order makes sense, so that part rests on your check.'
        : 'The file does not say it meets PDF/UA-1. It will once every check passes, nothing is blank and you have ticked the box above.'));
      const kept = onSave && onSave({
        pdf: res.pdf, crc: res.crc, report: res.result.report, textless, blanks, bare,
        title: answers.title, language: answers.language,
      });
      if (kept) {
        a.textContent = 'Download this file on its own';
        out.append(el('p', 'note', 'This copy replaces the earlier one in your folder.'));
      } else {
        a.click();
      }
      out.append(a);
      say(`${file.name}: repaired copy saved.`);
    });

    const todo = s.figures.filter((f) => !f.alt).length + s.fields.filter((f) => !f.label).length + (s.title ? 0 : 1);
    setStamp('busy', todo ? `${plural(todo, 'answer')} needed` : 'Ready to save');
    say(`${file.name}: repaired. ${todo ? `${plural(todo, 'answer')} needed from you.` : 'Ready to save.'}`);
  }

  /** Long lists open in batches so a 400-picture report stays usable. */
  function batches(parent, rows, add, noun, size = 20) {
    let at = 0;
    const box = el('div');
    parent.append(box);
    const more = el('button', 'btn secondary sm');
    more.type = 'button';
    const next = () => {
      rows.slice(at, at + size).forEach(([item, i]) => add(item, i, box));
      at += size;
      const rest = rows.length - at;
      if (rest > 0) more.textContent = `Show ${Math.min(size, rest)} more (${plural(rest, noun)} left)`;
      else more.remove();
    };
    if (rows.length > size) parent.append(more);
    more.addEventListener('click', next);
    next();
  }

  await load(false);
  return {
    close() {
      if (thumbs) thumbs.close();
      URL.revokeObjectURL(view);
    },
  };
}
