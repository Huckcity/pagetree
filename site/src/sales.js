// Turning paid Checkout Sessions into Pagetree Ed25519 licence keys, persisting records in KV, and emailing buyers.
// KV (LICENCES) layout:
//   p:<licence id>       {id, session, e, h, iat, k, pi}   one purchase; plaintext email is omitted
//   b:<email hash>       [licence id, …]                   enables /lost recovery by email hash
//   pi:<payment_intent>  licence id                        links charge.refunded to the issued licence
//   revoked              [licence id, …]                   revoked ids published by /api/licence/revoked
//   sent:<session>       1                                 ensures one key email per checkout session
//   order:<session>      1                                 a paid audit order, counted once
//   order_sent:<session> 1                                 ensures one set of audit emails per order
//   rl:<bucket>          count                             hourly rate-limit counters for /lost

import { importPrivateKey, payloadFor, signLicence, emailHash, PRODUCT } from './licence.js';
import {
  secret,
  getSession,
  unpaidReason,
  incompleteReason,
  isAuditOrder,
  buyerEmail,
  verifyStripeSignature,
  kindOf,
} from './stripe.js';

// Key email is sent from a subdomain, never the root: it isolates the sending reputation from the
// apex (which also carries Email Routing) and leaves the apex MX untouched.
const FROM = { email: 'licence@mail.pagetree.dev', name: 'Pagetree' };
const REPLY_TO = 'support@pagetree.dev';

/**
 * Increment a small integer counter in KV. Never throws: these counters exist so an operator can see
 * at a glance how many licence emails the mail provider accepted, and observability must never break
 * issuance.
 */
async function bump(env, key) {
  if (!env.LICENCES) return;
  try {
    const n = Number((await env.LICENCES.get(key)) || 0);
    await env.LICENCES.put(key, String(n + 1));
  } catch {
    // ignore: counters are best effort
  }
}

/**
 * Licence and licence-email counters for /api/health.
 *
 * `email_accepted` counts sends the provider accepted, which is not the same as delivered: a
 * provider can accept a message and never hand it to the recipient's mail server. Compare it with
 * what buyers report, and treat a large gap as a provider fault.
 */
export async function counters(env) {
  const read = async (k) => Number((env.LICENCES && (await env.LICENCES.get(k))) || 0);
  return {
    licences_issued: await read('stats:licences_issued'),
    email_accepted: await read('stats:email_accepted'),
    email_failed: await read('stats:email_failed'),
    audit_orders: await read('stats:audit_orders'),
    audit_email_failed: await read('stats:audit_email_failed'),
  };
}

export const KIND_NAME = {
  pro: 'Pagetree Pro',
  team: 'Pagetree Team',
  site: 'Pagetree Site',
  api: 'Pagetree Hosted Batch',
};

export async function keyFor(payload, env) {
  const pk = await secret(env, 'LICENCE_SIGNING_KEY');
  if (!pk) throw Object.assign(new Error('The licence service is not configured yet.'), { status: 500 });
  return signLicence(payload, await importPrivateKey(pk));
}

export async function claim(sessionId, env, fetchFn = fetch) {
  const s = await getSession(sessionId, env, fetchFn);
  const why = unpaidReason(s, env);
  if (why) throw Object.assign(new Error(why), { status: kindOf(s, env) ? 402 : 403 });
  const email = buyerEmail(s);
  const payload = await payloadFor({ source: s.id, email, iat: s.created, kind: kindOf(s, env) });
  return { key: await keyFor(payload, env), payload, email };
}

const field = (s, key) => String((s.custom_fields || []).find((f) => f.key === key)?.text?.value || '').trim();

const orderOf = (s) => ({
  session: s.id,
  email: buyerEmail(s),
  organization: field(s, 'organization'),
  website: field(s, 'website'),
});

/** Read a paid website PDF audit order for its confirmation page. */
export async function auditOrder(sessionId, env, fetchFn = fetch) {
  const s = await getSession(sessionId, env, fetchFn);
  if (!isAuditOrder(s, env)) {
    throw Object.assign(new Error('This checkout is for a different product.'), { status: 403 });
  }
  const why = incompleteReason(s);
  if (why) throw Object.assign(new Error(why), { status: 402 });
  return orderOf(s);
}

/** The two emails an audit order sends: the order to us, and a confirmation to the buyer. */
export function auditEmails(o) {
  const lines = [`Website: ${o.website}`, `Organization: ${o.organization}`];
  const mails = [
    {
      to: REPLY_TO,
      replyTo: o.email || REPLY_TO,
      subject: 'Paid order: website PDF audit',
      text: [...lines, `Buyer: ${o.email}`, `Checkout: ${o.session}`, '', 'Reply to this email to write to the buyer.'].join('\n'),
    },
  ];
  if (o.email) {
    mails.push({
      to: o.email,
      replyTo: REPLY_TO,
      subject: 'Your website PDF audit order',
      text: [
        'Thank you for ordering a website PDF audit from Pagetree.',
        '',
        ...lines,
        '',
        'We will write to you within two business days to confirm the scope and give you a delivery date.',
        '',
        'If your website blocks automated readers, please ask whoever runs it to allow the name PagetreeAudit.',
        '',
        'If anything above is wrong, reply to this email.',
        '',
        'Pagetree, ALGD LTD',
      ].join('\n'),
    });
  }
  return mails;
}

/** Count a paid audit order once and send its emails once. No licence is issued. */
async function recordAudit(env, o) {
  if (env.LICENCES && !(await env.LICENCES.get(`order:${o.session}`))) {
    await env.LICENCES.put(`order:${o.session}`, '1');
    await bump(env, 'stats:audit_orders');
  }
  if (!env.EMAIL || (env.LICENCES && (await env.LICENCES.get(`order_sent:${o.session}`)))) return;
  // As with licence keys, a failed email never fails the webhook. audit_orders on /api/health still
  // shows the order, and the buyer sees the confirmation page.
  let failed = 0;
  for (const m of auditEmails(o)) {
    try {
      await env.EMAIL.send({ ...m, from: FROM });
    } catch (err) {
      failed++;
      console.error(`audit order email failed for ${o.session}: ${String(err?.message || err).slice(0, 200)}`);
    }
  }
  if (failed) await bump(env, 'stats:audit_email_failed');
  else if (env.LICENCES) await env.LICENCES.put(`order_sent:${o.session}`, '1');
}

async function remember(env, s, payload) {
  if (!env.LICENCES) return;
  const rec = {
    id: payload.id,
    session: s.id,
    e: payload.e,
    h: payload.h,
    iat: payload.iat,
    k: payload.k,
    pi: s.payment_intent || '',
  };
  await env.LICENCES.put(`p:${payload.id}`, JSON.stringify(rec));
  const ids = JSON.parse((await env.LICENCES.get(`b:${payload.h}`)) || '[]');
  if (!ids.includes(payload.id)) ids.push(payload.id);
  await env.LICENCES.put(`b:${payload.h}`, JSON.stringify(ids));
  if (s.payment_intent) await env.LICENCES.put(`pi:${s.payment_intent}`, payload.id);
  const sub = typeof s.subscription === 'string' ? s.subscription : s.subscription?.id;
  if (sub) await env.LICENCES.put(`sub:${sub}`, payload.id);
}

async function revoke(env, id) {
  const revoked = JSON.parse((await env.LICENCES.get('revoked')) || '[]');
  if (!revoked.includes(id)) revoked.push(id);
  await env.LICENCES.put('revoked', JSON.stringify(revoked));
}

const esc = (s) =>
  String(s)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');

export function keyEmail(keys, origin) {
  const many = keys.length > 1;
  // Hosted Batch is used through the API; every other key opens folder repair.
  const k0 = keys.find((k) => k.payload.k !== 'api');
  const link = k0 ? `${origin}/repair/#key=${encodeURIComponent(k0.key)}` : `${origin}/#key=${encodeURIComponent(keys[0].key)}`;
  const use = k0 ? 'Repair a folder of PDFs in your browser with this key' : 'Open Pagetree with this key';
  const lines = keys.flatMap((k) => [
    `${KIND_NAME[k.payload.k] || 'Pagetree'}:`,
    k.key,
    `(licence ${k.payload.id}, issued ${new Date(k.payload.iat * 1000).toISOString().slice(0, 10)})`,
    '',
  ]);
  const text = [
    many ? 'Here are your Pagetree licence keys.' : 'Thank you for buying Pagetree. Here is your licence key.',
    '',
    ...lines,
    `${use}: ${link}`,
    'Keep this email as your offline licence record for workstations and build runners.',
    '',
    `Need another copy later? Visit ${origin}/lost`,
    'Support: support@pagetree.dev',
  ].join('\n');

  const html = `<div style="font-family:system-ui,sans-serif;font-size:16px;line-height:1.55;color:#141b24;max-width:640px">
<p>${many ? 'Here are your Pagetree licence keys.' : 'Thank you for buying Pagetree. Here is your licence key.'}</p>
${keys
  .map(
    (k) =>
      `<p><b>${esc(KIND_NAME[k.payload.k] || 'Pagetree')}</b></p><pre style="white-space:pre-wrap;word-break:break-all;background:#141b24;color:#eef2f5;padding:14px 16px;font-size:13px;border-left:4px solid #0d5c50">${esc(k.key)}</pre>`,
  )
  .join('')}
<p><a href="${link}" style="color:#0d5c50">${use}</a>. Your files stay on your computer.</p>
<p>Need another copy later? Visit <a href="${origin}/lost" style="color:#0d5c50">${esc(origin)}/lost</a>.</p>
</div>`;

  return { subject: many ? 'Your Pagetree licence keys' : 'Your Pagetree licence key', text, html };
}

export async function sendKeys(env, to, keys, origin) {
  if (!env.EMAIL) return false;
  const m = keyEmail(keys, origin);
  await env.EMAIL.send({ to, from: FROM, replyTo: REPLY_TO, subject: m.subject, text: m.text, html: m.html });
  return true;
}

export async function webhook(request, env, origin, fetchFn = fetch) {
  const raw = await request.text();
  const whsec = await secret(env, 'STRIPE_WEBHOOK_SECRET');
  if (!(await verifyStripeSignature(raw, request.headers.get('stripe-signature'), whsec))) {
    return { status: 400, body: 'bad signature' };
  }
  const event = JSON.parse(raw);
  const live = String(env.LIVEMODE) === 'true';
  if (Boolean(event.livemode) !== live) return { status: 200, body: 'ignored: other mode' };
  const obj = event.data?.object || {};

  if (event.type === 'checkout.session.completed' || event.type === 'checkout.session.async_payment_succeeded') {
    if (isAuditOrder(obj, env)) {
      const s = await getSession(obj.id, env, fetchFn);
      if (!isAuditOrder(s, env) || incompleteReason(s)) return { status: 200, body: 'ignored: not paid' };
      await recordAudit(env, orderOf(s));
      return { status: 200, body: `audit order ${s.id}` };
    }
    if (!kindOf(obj, env)) return { status: 200, body: 'ignored: other product' };
    if (!['paid', 'no_payment_required'].includes(obj.payment_status)) {
      return { status: 200, body: 'ignored: not paid yet' };
    }
    const s = await getSession(obj.id, env, fetchFn);
    if (unpaidReason(s, env)) return { status: 200, body: 'ignored: not paid' };
    const email = buyerEmail(s);
    const payload = await payloadFor({ source: s.id, email, iat: s.created, kind: kindOf(s, env) });
    const key = await keyFor(payload, env);
    const fresh = !(env.LICENCES && (await env.LICENCES.get(`p:${payload.id}`)));
    await remember(env, s, payload);
    if (fresh) await bump(env, 'stats:licences_issued');
    if (email && env.LICENCES && !(await env.LICENCES.get(`sent:${s.id}`))) {
      // The licence is already issued and stored, so a failed key email must never fail the
      // webhook: Stripe would retry for days and then disable the endpoint. Leave sent:<session>
      // unset so a redelivered webhook tries the send again, and record why it failed.
      try {
        if (await sendKeys(env, email, [{ key, payload }], origin)) {
          await env.LICENCES.put(`sent:${s.id}`, '1');
          await bump(env, 'stats:email_accepted');
        }
      } catch (err) {
        const reason = String(err?.message || err).slice(0, 200);
        console.error(`licence email failed for ${s.id}: ${reason}`);
        await env.LICENCES.put(`email_failed:${s.id}`, reason);
        await bump(env, 'stats:email_failed');
      }
    }
    return { status: 200, body: `issued ${payload.id}` };
  }

  if (event.type === 'charge.refunded' && obj.refunded && obj.payment_intent && env.LICENCES) {
    const id = await env.LICENCES.get(`pi:${obj.payment_intent}`);
    if (!id) return { status: 200, body: 'ignored: no licence for that payment' };
    await revoke(env, id);
    return { status: 200, body: `revoked ${id}` };
  }

  // A Hosted Batch key stops working when its subscription ends (cancelled, or unpaid after
  // Stripe's retries); the API reads the published revocation list.
  if (event.type === 'customer.subscription.deleted' && obj.id && env.LICENCES) {
    const id = await env.LICENCES.get(`sub:${obj.id}`);
    if (!id) return { status: 200, body: 'ignored: no licence for that subscription' };
    await revoke(env, id);
    return { status: 200, body: `revoked ${id}` };
  }

  return { status: 200, body: 'ignored' };
}

export async function lost(email, ip, env, origin) {
  const addr = String(email || '').trim();
  if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(addr) || addr.length > 254) {
    return { ok: false, message: 'Enter a valid email address.' };
  }
  if (!env.LICENCES) return { ok: true };
  const hour = Math.floor(Date.now() / 3600000);
  const h = await emailHash(addr);
  for (const bucket of [`rl:ip:${ip}:${hour}`, `rl:em:${h}:${hour}`]) {
    const n = Number((await env.LICENCES.get(bucket)) || 0);
    if (n >= (bucket.startsWith('rl:ip') ? 10 : 3)) {
      return { ok: false, message: 'Too many requests from this address. Try again in an hour.' };
    }
    await env.LICENCES.put(bucket, String(n + 1), { expirationTtl: 3700 });
  }
  const ids = JSON.parse((await env.LICENCES.get(`b:${h}`)) || '[]');
  const keys = [];
  for (const id of ids) {
    const rec = JSON.parse((await env.LICENCES.get(`p:${id}`)) || 'null');
    if (!rec) continue;
    const payload = { v: 1, p: PRODUCT, k: rec.k || 'pro', id: rec.id, e: rec.e, h: rec.h, iat: rec.iat };
    keys.push({ key: await keyFor(payload, env), payload });
  }
  if (keys.length) {
    try {
      if (await sendKeys(env, addr, keys, origin)) await bump(env, 'stats:email_accepted');
    } catch (err) {
      await bump(env, 'stats:email_failed');
      throw err;
    }
  }
  return { ok: true };
}

export async function revokedList(env) {
  return env.LICENCES ? JSON.parse((await env.LICENCES.get('revoked')) || '[]') : [];
}
