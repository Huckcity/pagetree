// Runs the Pagetree WebAssembly PDF/UA-1 and PDF/UA-2 checker off the main thread.
import init, { check_pdf, version } from './pkg/pagetree_wasm.js';

const ready = init();

self.onmessage = async (event) => {
  const { id, data, ua2 } = event.data;
  try {
    await ready;
    const t0 = performance.now();
    const raw = check_pdf(new Uint8Array(data), Boolean(ua2));
    const elapsedMs = Math.max(1, Math.round(performance.now() - t0));
    const report = JSON.parse(raw);
    self.postMessage({ id, ok: true, report, elapsedMs, version: version() });
  } catch (err) {
    self.postMessage({
      id,
      ok: false,
      error: String(err && err.message ? err.message : err),
    });
  }
};
