// Stripe helpers for Pagetree: reading Checkout Sessions, guarding live keys, and verifying webhook HMAC signatures.

export const SESSION_RE = /^cs_(test|live)_[A-Za-z0-9]{10,200}$/;

/** Detect Stripe live-mode keys across all four live prefixes (sk_live_, rk_live_, sk_org_ / sk_org_live_, pk_live_). */
export function isLiveKey(key) {
  const k = String(key || '').trim();
  return (
    k.startsWith('sk_live_') ||
    k.startsWith('rk_live_') ||
    k.startsWith('sk_org_live_') ||
    k.startsWith('rk_org_live_') ||
    (k.startsWith('sk_org_') && !k.startsWith('sk_org_test_')) ||
    (k.startsWith('rk_org_') && !k.startsWith('rk_org_test_')) ||
    k.startsWith('pk_live_')
  );
}

/** Refuse live Stripe keys unless LIVEMODE is explicitly enabled. */
export function assertKeyMode(key, env) {
  if (isLiveKey(key) && String(env.LIVEMODE) !== 'true') {
    throw Object.assign(
      new Error('A live Stripe key was provided while live mode is disabled.'),
      { status: 500 },
    );
  }
}

/** Read a secret from a plain var (tests, local dev) or its Secrets Store binding (<NAME>_STORE). */
export async function secret(env, name) {
  if (env[name]) return env[name];
  const store = env[`${name}_STORE`];
  if (!store) return '';
  try {
    return (await store.get()) || '';
  } catch {
    return '';
  }
}

export async function getSession(sessionId, env, fetchFn = fetch) {
  const key = await secret(env, 'STRIPE_KEY');
  if (!key) {
    throw Object.assign(new Error('The licence service is not configured yet.'), { status: 500 });
  }
  assertKeyMode(key, env);
  const base = env.STRIPE_API || 'https://api.stripe.com';
  const res = await fetchFn(`${base}/v1/checkout/sessions/${encodeURIComponent(sessionId)}`, {
    headers: {
      Authorization: `Bearer ${key}`,
      'Stripe-Version': '2024-06-20',
      ...(env.STRIPE_ACCOUNT ? { 'Stripe-Context': env.STRIPE_ACCOUNT } : {}),
    },
  });
  if (res.status === 404) {
    throw Object.assign(new Error('We could not find that checkout session.'), { status: 404 });
  }
  if (!res.ok) {
    throw Object.assign(new Error('Stripe did not respond. Refresh in a minute.'), { status: 502 });
  }
  return res.json();
}

/** Return a buyer-readable reason when a Checkout Session cannot issue a key yet, or '' when eligible. */
export function unpaidReason(s, env) {
  if (!kindOf(s, env)) return 'This checkout session is for a different product.';
  return incompleteReason(s);
}

/**
 * True for a website PDF audit order. Its link lives in AUDIT_LINK, never in PAYMENT_LINKS, so
 * kindOf() returns '' for it and no path can issue a licence key for an audit.
 */
export const isAuditOrder = (s, env) => !!env.AUDIT_LINK && s.payment_link === env.AUDIT_LINK;

/** Return a buyer-readable reason when a Checkout Session has not been paid, or '' when it has. */
export function incompleteReason(s) {
  const validMode = s.mode === 'payment' || s.mode === 'subscription';
  const paid = ['paid', 'no_payment_required'].includes(s.payment_status);
  if (!validMode || s.status !== 'complete' || !paid) {
    return 'This payment has not completed yet. Refresh in a minute if you were charged.';
  }
  return '';
}

export const buyerEmail = (s) => (s.customer_details && s.customer_details.email) || s.customer_email || '';

const hex = (buf) => [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, '0')).join('');

/** Verify a Stripe-Signature header over the raw request body (fails closed). */
export async function verifyStripeSignature(
  raw,
  header,
  whsec,
  nowSec = Math.floor(Date.now() / 1000),
  toleranceSec = 300,
) {
  if (!whsec || !header) return false;
  const parts = {};
  const v1 = [];
  for (const kv of String(header).split(',')) {
    const i = kv.indexOf('=');
    if (i < 0) continue;
    const k = kv.slice(0, i).trim();
    const v = kv.slice(i + 1).trim();
    if (k === 'v1') v1.push(v);
    else parts[k] = v;
  }
  const t = Number(parts.t);
  if (!t || !v1.length || Math.abs(nowSec - t) > toleranceSec) return false;
  const key = await crypto.subtle.importKey(
    'raw',
    new TextEncoder().encode(whsec),
    { name: 'HMAC', hash: 'SHA-256' },
    false,
    ['sign'],
  );
  const expected = hex(await crypto.subtle.sign('HMAC', key, new TextEncoder().encode(`${t}.${raw}`)));
  return v1.some((sig) => timingSafeEqual(sig, expected));
}

function timingSafeEqual(a, b) {
  if (a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
}

/** Generate a valid Stripe-Signature header for unit tests. */
export async function signForTest(raw, whsec, t = Math.floor(Date.now() / 1000)) {
  const key = await crypto.subtle.importKey(
    'raw',
    new TextEncoder().encode(whsec),
    { name: 'HMAC', hash: 'SHA-256' },
    false,
    ['sign'],
  );
  return `t=${t},v1=${hex(await crypto.subtle.sign('HMAC', key, new TextEncoder().encode(`${t}.${raw}`)))}`;
}

/** Map a Stripe payment_link id to a Pagetree tier ('pro', 'team', 'site', or 'api'). */
export function kindOf(s, env) {
  let links = {};
  try {
    links = typeof env.PAYMENT_LINKS === 'string' ? JSON.parse(env.PAYMENT_LINKS) : env.PAYMENT_LINKS || {};
  } catch {
    links = {};
  }
  return links[s.payment_link] || '';
}
