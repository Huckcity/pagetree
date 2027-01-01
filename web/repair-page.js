import { repairFolder } from './folder.js';
import { restore } from './licence.js';
import { repairFile } from './repair.js';

const drop = document.querySelector('#repair-drop');
const input = document.querySelector('#repair-file');
const folder = document.querySelector('#repair-folder');
const sample = document.querySelector('#repair-sample');
const status = document.querySelector('#repair-status');
const host = document.querySelector('#repair-host');
const say = (text) => { status.textContent = text; };

let open = null;

/** Repair `{ file, path }` items: one on its own, several as a folder. */
function take(items) {
  // macOS leaves "._name.pdf" files beside the real ones on shared drives.
  const pdfs = items.filter(({ file }) =>
    !file.name.startsWith('._') && (/\.pdf$/i.test(file.name) || file.type === 'application/pdf'));
  if (!pdfs.length) {
    return say(items.length > 1 ? 'There are no PDFs in there.' : 'That is not a PDF. Choose a file whose name ends in .pdf.');
  }
  if (open && !open.leave()) return undefined;
  open = null;
  if (pdfs.length > 1) {
    open = repairFolder(pdfs, host, say);
    return undefined;
  }
  return repairFile(pdfs[0].file, host, say);
}

const listed = (files) => [...files].map((file) => ({ file, path: file.webkitRelativePath || file.name }));

/** Everything dropped, looking inside folders. Call it during the drop event. */
async function dropped(transfer) {
  const entries = [...transfer.items].map((i) => i.webkitGetAsEntry && i.webkitGetAsEntry()).filter(Boolean);
  if (!entries.some((e) => e.isDirectory)) return listed(transfer.files);
  const out = [];
  const walk = async (entry, at) => {
    if (entry.isFile) {
      const file = await new Promise((ok, no) => { entry.file(ok, no); });
      out.push({ file, path: at + entry.name });
      return;
    }
    const reader = entry.createReader();
    // A reader hands over a large folder in batches, and an empty batch ends it.
    for (;;) {
      const some = await new Promise((ok, no) => { reader.readEntries(ok, no); });
      if (!some.length) return;
      for (const e of some) await walk(e, `${at}${entry.name}/`);
    }
  };
  for (const e of entries) await walk(e, '');
  return out;
}

input.addEventListener('change', () => {
  if (input.files.length) take(listed(input.files));
  input.value = '';
});
if ('webkitdirectory' in folder && !matchMedia('(pointer: coarse) and (hover: none)').matches) {
  folder.addEventListener('change', () => {
    if (folder.files.length) take(listed(folder.files));
    folder.value = '';
  });
} else {
  // Phones have no folder picker. Choosing several files works there.
  document.querySelector('label[for="repair-folder"]').hidden = true;
  folder.hidden = true;
}
for (const type of ['dragenter', 'dragover']) {
  drop.addEventListener(type, (e) => { e.preventDefault(); drop.classList.add('over'); });
}
for (const type of ['dragleave', 'drop']) {
  drop.addEventListener(type, () => drop.classList.remove('over'));
}
drop.addEventListener('drop', (e) => {
  e.preventDefault();
  dropped(e.dataTransfer).then((items) => { if (items.length) take(items); else say('There are no PDFs in there.'); })
    .catch(() => say('That folder could not be read. Use Choose a folder instead.'));
});
sample.addEventListener('click', async () => {
  sample.disabled = true;
  try {
    const res = await fetch('/samples/tree-permit.pdf');
    if (!res.ok) throw new Error();
    await take(listed([new File([await res.arrayBuffer()], 'sample.pdf', { type: 'application/pdf' })]));
  } catch {
    say('The sample could not be loaded. Check your connection and try again.');
  } finally {
    sample.disabled = false;
  }
});

// A key arrives here from the licence page or its email.
if (location.hash.includes('key=')) {
  restore().then((licence) => say(licence
    ? 'Your licence key works in this browser. Choose a folder to repair.'
    : 'That licence key did not work. Copy the whole key from your email and paste it after choosing a folder.'));
}
