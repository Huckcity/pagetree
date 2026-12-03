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
