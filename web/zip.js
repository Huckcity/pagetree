// A small ZIP writer. PDFs are already compressed, so files are stored as they are.
const TABLE = new Uint32Array(256).map((_, n) => {
  let c = n;
  for (let k = 0; k < 8; k += 1) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});

export function crc32(bytes) {
  let c = 0xffffffff;
  for (let i = 0; i < bytes.length; i += 1) c = TABLE[(c ^ bytes[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

// Without the ZIP64 extension an archive stops at 4 GB and 65,535 files.
const MAX_BYTES = 1e9;
const MAX_FILES = 60000;

/** Split `entries` into groups that each fit in one archive. A larger single file gets its own. */
export function parts(entries, maxBytes = MAX_BYTES, maxFiles = MAX_FILES) {
  const out = [];
  let size = 0;
  for (const e of entries) {
    if (!out.length || size + e.blob.size > maxBytes || out[out.length - 1].length >= maxFiles) {
      out.push([]);
      size = 0;
    }
    out[out.length - 1].push(e);
    size += e.blob.size;
  }
  return out;
}

/** One archive from `entries` of `{ path, blob, crc }`. */
export function zip(entries, when = new Date()) {
  const time = (when.getHours() << 11) | (when.getMinutes() << 5) | (when.getSeconds() >> 1);
  const date = ((when.getFullYear() - 1980) << 9) | ((when.getMonth() + 1) << 5) | when.getDate();
  const body = [];
  const directory = [];
  let at = 0;
  let listed = 0;
  for (const { path, blob, crc } of entries) {
    const name = new TextEncoder().encode(path);
    // The fields a local header and a directory entry share, from "version needed" on.
    const shared = new DataView(new ArrayBuffer(26));
    [[0, 20], [2, 0x0800], [4, 0], [6, time], [8, date], [22, name.length], [24, 0]]
      .forEach(([o, v]) => shared.setUint16(o, v, true));
    shared.setUint32(10, crc, true);
    shared.setUint32(14, blob.size, true);
    shared.setUint32(18, blob.size, true);
    const local = new Uint8Array(4 + 26);
    local.set([0x50, 0x4b, 3, 4]);
    local.set(new Uint8Array(shared.buffer), 4);
    body.push(local, name, blob);

    const entry = new Uint8Array(46);
    entry.set([0x50, 0x4b, 1, 2, 20, 0]);
    entry.set(new Uint8Array(shared.buffer), 6);
    new DataView(entry.buffer).setUint32(42, at, true);
    directory.push(entry, name);
    listed += entry.length + name.length;
    at += local.length + name.length + blob.size;
  }
  const end = new DataView(new ArrayBuffer(22));
  end.setUint32(0, 0x06054b50, true);
  end.setUint16(8, entries.length, true);
  end.setUint16(10, entries.length, true);
  end.setUint32(12, listed, true);
  end.setUint32(16, at, true);
  return new Blob([...body, ...directory, end.buffer], { type: 'application/zip' });
}

/** Spreadsheet text. A cell that a spreadsheet would run as a formula is kept as text. */
export function csv(rows) {
  const cell = (v) => {
    let s = String(v ?? '');
    if (typeof v !== 'number' && /^[=+\-@\t\r]/.test(s)) s = `'${s}`;
    return /[",\r\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
  };
  return `\ufeff${rows.map((r) => r.map(cell).join(',')).join('\r\n')}\r\n`;
}
