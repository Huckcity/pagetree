import { repairFile } from './repair.js';

const drop = document.querySelector('#repair-drop');
const input = document.querySelector('#repair-file');
const sample = document.querySelector('#repair-sample');
const status = document.querySelector('#repair-status');
const host = document.querySelector('#repair-host');
const say = (text) => { status.textContent = text; };

function take(files) {
  const file = [...files].find((f) => /\.pdf$/i.test(f.name) || f.type === 'application/pdf');
  if (!file) return say('That is not a PDF. Choose a file whose name ends in .pdf.');
  return repairFile(file, host, say);
}

input.addEventListener('change', () => {
  if (input.files.length) take(input.files);
  input.value = '';
});
for (const type of ['dragenter', 'dragover']) {
  drop.addEventListener(type, (e) => { e.preventDefault(); drop.classList.add('over'); });
}
for (const type of ['dragleave', 'drop']) {
  drop.addEventListener(type, () => drop.classList.remove('over'));
}
drop.addEventListener('drop', (e) => {
  e.preventDefault();
  if (e.dataTransfer.files.length) take(e.dataTransfer.files);
});
sample.addEventListener('click', async () => {
  sample.disabled = true;
  try {
    const res = await fetch('/samples/demo.pdf');
    if (!res.ok) throw new Error();
    await take([new File([await res.arrayBuffer()], 'sample.pdf', { type: 'application/pdf' })]);
  } catch {
    say('The sample could not be loaded. Check your connection and try again.');
  } finally {
    sample.disabled = false;
  }
});
