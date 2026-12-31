// Pagetree licence keys: PGT1.<base64url(JSON)>.<base64url(Ed25519 signature)>.
// Verified locally in the browser against the embedded public key.
export const PUBLIC_KEY = '__PAGETREE_PUBLIC_KEY__';
export const TIER_NAMES = {
  pro: 'Pagetree Pro',
  team: 'Pagetree Team',
  site: 'Pagetree Site',
  api: 'Pagetree Hosted Batch',
};

const dec = new TextDecoder();
const enc = new TextEncoder();

function decodeBase64Url(str) {
  const b64 = String(str).replace(/-/g, '+').replace(/_/g, '/');
  const padded = b64 + '='.repeat((4 - (b64.length % 4)) % 4);
  const bin = atob(padded);
  return Uint8Array.from(bin, (ch) => ch.charCodeAt(0));
}

export async function verify(rawKey) {
  const key = String(rawKey || '').replace(/[\s"'<>]/g, '');
  const parts = key.split('.');
  if (parts.length !== 3 || parts[0] !== 'PGT1') {
    return { valid: false, reason: 'A Pagetree licence key starts with PGT1.' };
  }
  let payload;
  try {
    payload = JSON.parse(dec.decode(decodeBase64Url(parts[1])));
  } catch {
    return { valid: false, reason: 'The key is damaged. Copy the full PGT1 string and try again.' };
  }
  let sig;
  try {
    sig = decodeBase64Url(parts[2]);
  } catch {
    return { valid: false, reason: 'The key is damaged. Copy the full PGT1 string and try again.' };
  }
  if (!sig || sig.length !== 64) {
    return { valid: false, reason: 'The key is damaged. Copy the full PGT1 string and try again.' };
  }
  try {
    const pub = await crypto.subtle.importKey(
      'raw',
      decodeBase64Url(PUBLIC_KEY),
      { name: 'Ed25519' },
      false,
      ['verify'],
    );
    const ok = await crypto.subtle.verify(
      { name: 'Ed25519' },
      pub,
      sig,
      enc.encode(`${parts[0]}.${parts[1]}`),
    );
    if (!ok) {
      return { valid: false, reason: 'This key does not match the Pagetree signing key. Copy the full PGT1 string and try again.' };
    }
  } catch {
    return { valid: false, reason: 'This browser cannot verify Ed25519 signatures. Use a current Chrome, Firefox, or Safari release.' };
  }
  if (payload.v !== 1 || payload.p !== 'pagetree') {
    return { valid: false, reason: 'This licence key belongs to a different product.' };
  }
  return { valid: true, payload, key };
}

export const STORAGE_KEY = 'pagetree-licence';

/** Check a key against the list of refunded keys. Offline, a key that verifies is accepted. */
async function revoked(payload) {
  try {
    const res = await fetch('/api/licence/revoked');
    if (!res.ok) return false;
    const { revoked: ids } = await res.json();
    return Array.isArray(ids) && ids.includes(payload.id);
  } catch {
    return false;
  }
}

/** Verify a pasted key and keep it in this browser. */
export async function activate(rawKey) {
  const res = await verify(rawKey);
  if (!res.valid) return res;
  if (await revoked(res.payload)) {
    return { valid: false, reason: 'This licence was refunded or has ended, so its key no longer works.' };
  }
  localStorage.setItem(STORAGE_KEY, res.key);
  return res;
}

/** The licence this browser holds, taking a key from a `#key=` link first. */
export async function restore() {
  const linked = new URLSearchParams(location.hash.slice(1)).get('key');
  if (linked && (await activate(linked)).valid) history.replaceState(null, '', location.pathname);
  const saved = localStorage.getItem(STORAGE_KEY);
  if (!saved) return null;
  const res = await verify(saved);
  if (!res.valid) return null;
  if (await revoked(res.payload)) {
    localStorage.removeItem(STORAGE_KEY);
    return null;
  }
  return res.payload;
}
