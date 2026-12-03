// Pagetree licence keys: Ed25519-signed, verified offline in the browser and CLI.
// Format: PGT1.<base64url(JSON payload)>.<base64url(Ed25519 signature over "PGT1.<payload>")>
// Payload: { v:1, p:'pagetree', k:'pro'|'team'|'site'|'api', id, e:'<masked email>', h:'<email hash>', iat:<unix seconds> }
// Ed25519 is deterministic, so the claim page, key email, and lost-key resend produce the exact same key.

export const PREFIX = 'PGT1';
export const PRODUCT = 'pagetree';

const enc = new TextEncoder();
const dec = new TextDecoder();

export const b64urlFromBytes = (bytes) => {
  let s = '';
  for (const b of bytes) s += String.fromCharCode(b);
  return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
};

export const bytesFromB64 = (s) => {
  try {
    const b = String(s).replace(/-/g, '+').replace(/_/g, '/');
    const bin = atob(b + '='.repeat((4 - (b.length % 4)) % 4));
    return Uint8Array.from(bin, (c) => c.charCodeAt(0));
  } catch {
    return null;
  }
};

const sha256 = async (text) => new Uint8Array(await crypto.subtle.digest('SHA-256', enc.encode(text)));

export async function importPrivateKey(pkcs8B64) {
  return crypto.subtle.importKey('pkcs8', bytesFromB64(pkcs8B64), { name: 'Ed25519' }, false, ['sign']);
}

export async function importPublicKey(rawB64url) {
  return crypto.subtle.importKey('raw', bytesFromB64(rawB64url), { name: 'Ed25519' }, false, ['verify']);
}

export async function signLicence(payload, privateKey) {
  const body = `${PREFIX}.${b64urlFromBytes(enc.encode(JSON.stringify(payload)))}`;
  const sig = new Uint8Array(await crypto.subtle.sign({ name: 'Ed25519' }, privateKey, enc.encode(body)));
  return `${body}.${b64urlFromBytes(sig)}`;
}

/** Strip whitespace and quoting characters around a pasted key. */
export const cleanKey = (s) => String(s || '').replace(/[\s"'<>]/g, '');

/** Verify a key offline against the public key and optional revocation list. */
export async function verifyLicence(key, publicKey, revoked = []) {
  const parts = cleanKey(key).split('.');
  if (parts.length !== 3 || parts[0] !== PREFIX) {
    return { valid: false, reason: 'A Pagetree licence key starts with PGT1.' };
  }
  const payloadBytes = bytesFromB64(parts[1]);
  if (!payloadBytes) {
    return { valid: false, reason: 'The key is damaged. Copy the full PGT1 string and try again.' };
  }
  let payload;
  try {
    payload = JSON.parse(dec.decode(payloadBytes));
  } catch {
    return { valid: false, reason: 'The key is damaged. Copy the full PGT1 string and try again.' };
  }
  const sig = bytesFromB64(parts[2]);
  if (!sig || sig.length !== 64) {
    return { valid: false, reason: 'The key is damaged. Copy the full PGT1 string and try again.' };
  }
  const ok = await crypto.subtle.verify(
    { name: 'Ed25519' },
    await importPublicKey(publicKey),
    sig,
    enc.encode(`${parts[0]}.${parts[1]}`),
  );
  if (!ok) {
    return { valid: false, reason: 'This key does not match the Pagetree signing key. Copy the full PGT1 string and try again.' };
  }
  if (payload.v !== 1 || payload.p !== PRODUCT) {
    return { valid: false, reason: 'This licence key belongs to a different product.' };
  }
  if (revoked.includes(payload.id)) {
    return { valid: false, reason: 'This licence key was refunded and has been revoked.' };
  }
  return { valid: true, payload, reason: '' };
}

/** Non-reversible stable licence identifier derived from the Stripe Checkout Session id. */
export async function licenceIdFor(source) {
  return b64urlFromBytes(await sha256(`pagetree:${source}`)).slice(0, 16);
}

/** One-way email hash used to look up keys on /lost without storing plaintext addresses. */
export async function emailHash(email) {
  return b64urlFromBytes(await sha256(`pagetree-email:${String(email || '').trim().toLowerCase()}`)).slice(0, 22);
}

export function maskEmail(email) {
  if (!email || !email.includes('@')) return '';
  const [local, domain] = email.trim().split('@');
  const dot = domain.lastIndexOf('.');
  const tld = dot > 0 ? domain.slice(dot) : '';
  return `${local[0]}***@${domain[0]}***${tld}`;
}

export async function payloadFor({ source, email, iat, kind = 'pro' }) {
  return {
    v: 1,
    p: PRODUCT,
    k: kind,
    id: await licenceIdFor(source),
    e: maskEmail(email),
    h: await emailHash(email),
    iat,
  };
}
