import test from 'node:test';
import assert from 'node:assert/strict';

import worker from '../src/index.js';
import {
  PREFIX,
  PRODUCT,
  importPrivateKey,
  signLicence,
  verifyLicence,
  payloadFor,
  maskEmail,
} from '../src/licence.js';
import {
  isLiveKey,
  assertKeyMode,
  verifyStripeSignature,
  signForTest,
  unpaidReason,
  getSession,
} from '../src/stripe.js';

function makeKV() {
  const map = new Map();
  return {
    map,
    async get(k) {
      return map.has(k) ? map.get(k) : null;
    },
    async put(k, v) {
      map.set(k, String(v));
    },
  };
}

async function generateKeyPair() {
  const kp = await crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = Buffer.from(await crypto.subtle.exportKey('raw', kp.publicKey)).toString('base64url');
  const priv = Buffer.from(await crypto.subtle.exportKey('pkcs8', kp.privateKey)).toString('base64');
  return { pub, priv };
}

function makeEnv({ priv, pub, kv = makeKV(), emails = [], livemode = 'false', stripeKey = 'sk_test_1234567890' }) {
  return {
    LIVEMODE: livemode,
    STRIPE_KEY: stripeKey,
    STRIPE_API: 'https://sandbox.stripe.test',
    STRIPE_WEBHOOK_SECRET: 'whsec_test_pagetree_secret',
    LICENCE_SIGNING_KEY: priv,
    LICENCE_PUBLIC_KEY: pub,
    PAYMENT_LINKS: JSON.stringify({
      plink_pro_1: 'pro',
      plink_team_1: 'team',
      plink_site_1: 'site',
      plink_api_1: 'api',
    }),
    PAYMENT_LINK_URLS: JSON.stringify({
      pro: 'https://buy.stripe.com/test_pro',
      team: 'https://buy.stripe.com/test_team',
      site: 'https://buy.stripe.com/test_site',
      api: 'https://buy.stripe.com/test_api',
    }),
    LICENCES: kv,
    EMAIL: {
      async send(msg) {
        emails.push(msg);
      },
    },
    ASSETS: {
      async fetch() {
        return new Response('static ok', { status: 200 });
      },
    },
  };
}

test('Ed25519 PGT1 sign, verify, determinism, tamper, wrong product, and revocation', async () => {
  const { pub, priv } = await generateKeyPair();
  const keyObj = await importPrivateKey(priv);
  const payload = await payloadFor({
    source: 'cs_test_a1B2c3D4e5F6g7H8',
    email: 'Ada@Courts.Example.org',
    iat: 1796256000,
    kind: 'pro',
  });
  assert.equal(payload.p, PRODUCT);
  assert.equal(maskEmail('Ada@Courts.Example.org'), 'A***@C***.org');

  const k1 = await signLicence(payload, keyObj);
  const k2 = await signLicence(payload, keyObj);
  assert.equal(k1, k2, 'Ed25519 signatures must be deterministic');
  assert.ok(k1.startsWith(`${PREFIX}.`));

  const ok = await verifyLicence(`  "${k1}"\n`, pub);
  assert.equal(ok.valid, true);
  assert.equal(ok.payload.k, 'pro');
  assert.equal(ok.payload.id, payload.id);

  // Tamper payload
  const parts = k1.split('.');
  const fakePayload = Buffer.from(JSON.stringify({ ...payload, k: 'site' })).toString('base64url');
  const tamperedPayload = await verifyLicence(`${parts[0]}.${fakePayload}.${parts[2]}`, pub);
  assert.equal(tamperedPayload.valid, false);

  // Tamper signature
  const flippedChar = parts[2][0] === 'A' ? 'B' : 'A';
  const tamperedSig = await verifyLicence(`${parts[0]}.${parts[1]}.${flippedChar}${parts[2].slice(1)}`, pub);
  assert.equal(tamperedSig.valid, false);

  // Wrong prefix
  const badPrefix = await verifyLicence(`ASP1.${parts[1]}.${parts[2]}`, pub);
  assert.equal(badPrefix.valid, false);

  // Wrong product inside validly signed token
  const wrongProdKey = await signLicence({ ...payload, p: 'other' }, keyObj);
  const wrongProd = await verifyLicence(wrongProdKey, pub);
  assert.equal(wrongProd.valid, false);

  // Revocation list rejection
  const revoked = await verifyLicence(k1, pub, [payload.id]);
  assert.equal(revoked.valid, false);
  assert.match(revoked.reason, /revoked/i);
});

test('Stripe HMAC signature verification passes valid headers and fails closed', async () => {
  const whsec = 'whsec_test_secret_123';
  const raw = JSON.stringify({ id: 'evt_1', type: 'checkout.session.completed' });
  const now = 1796256000;
  const sig = await signForTest(raw, whsec, now);

  assert.equal(await verifyStripeSignature(raw, sig, whsec, now), true);
  assert.equal(await verifyStripeSignature(raw, `t=${now},v1=deadbeef,${sig.split(',')[1]}`, whsec, now), true);
  assert.equal(await verifyStripeSignature(raw + ' ', sig, whsec, now), false);
  assert.equal(await verifyStripeSignature(raw, sig, whsec, now + 400), false);
  assert.equal(await verifyStripeSignature(raw, '', whsec, now), false);
  assert.equal(await verifyStripeSignature(raw, sig, '', now), false);
});

test('isLiveKey and assertKeyMode guard all four live prefixes unless LIVEMODE is true', async () => {
  const liveKeys = [
    'sk_live_abc123',
    'rk_live_abc123',
    'sk_org_live_abc123',
    'sk_org_abc123',
    'pk_live_abc123',
  ];
  const testKeys = [
    'sk_test_abc123',
    'rk_test_abc123',
    'sk_org_test_abc123',
    'pk_test_abc123',
  ];

  for (const k of liveKeys) {
    assert.equal(isLiveKey(k), true, `expected live key: ${k}`);
    assert.throws(() => assertKeyMode(k, { LIVEMODE: 'false' }), /live mode is disabled/i);
    assert.doesNotThrow(() => assertKeyMode(k, { LIVEMODE: 'true' }));
  }
  for (const k of testKeys) {
    assert.equal(isLiveKey(k), false, `expected non-live key: ${k}`);
    assert.doesNotThrow(() => assertKeyMode(k, { LIVEMODE: 'false' }));
  }

  // getSession must block live key when LIVEMODE !== 'true' before calling fetch
  let fetched = false;
  await assert.rejects(
    () =>
      getSession(
        'cs_live_1234567890abcdef',
        { STRIPE_KEY: 'sk_live_secret', LIVEMODE: 'false' },
        async () => {
          fetched = true;
          return new Response('{}', { status: 200 });
        },
      ),
    /live mode is disabled/i,
  );
  assert.equal(fetched, false);
});

test('unpaidReason accepts both one-time payment and subscription sessions', () => {
  const env = { PAYMENT_LINKS: JSON.stringify({ plink_pro: 'pro', plink_api: 'api' }) };
  assert.equal(
    unpaidReason({ payment_link: 'plink_pro', mode: 'payment', status: 'complete', payment_status: 'paid' }, env),
    '',
  );
  assert.equal(
    unpaidReason({ payment_link: 'plink_api', mode: 'subscription', status: 'complete', payment_status: 'paid' }, env),
    '',
  );
  assert.notEqual(
    unpaidReason({ payment_link: 'plink_pro', mode: 'payment', status: 'open', payment_status: 'unpaid' }, env),
    '',
  );
  assert.notEqual(
    unpaidReason({ payment_link: 'plink_other', mode: 'payment', status: 'complete', payment_status: 'paid' }, env),
    '',
  );
});

test('/claim issues valid PGT1 keys for one-time Pro and subscription API sessions', async () => {
  const { pub, priv } = await generateKeyPair();
  const env = makeEnv({ priv, pub });
  const sessions = {
    cs_test_proSession0001: {
      id: 'cs_test_proSession0001',
      payment_link: 'plink_pro_1',
      mode: 'payment',
      status: 'complete',
      payment_status: 'paid',
      created: 1796256000,
      customer_details: { email: 'buyer@uni.ac.uk' },
    },
    cs_test_apiSession0002: {
      id: 'cs_test_apiSession0002',
      payment_link: 'plink_api_1',
      mode: 'subscription',
      status: 'complete',
      payment_status: 'paid',
      created: 1796256100,
      customer_details: { email: 'ops@publisher.org' },
    },
    cs_test_unpaidSession3: {
      id: 'cs_test_unpaidSession3',
      payment_link: 'plink_pro_1',
      mode: 'payment',
      status: 'open',
      payment_status: 'unpaid',
      created: 1796256200,
      customer_details: { email: 'wait@uni.ac.uk' },
    },
  };
  const fakeFetch = async (url) => {
    const sid = decodeURIComponent(url.split('/').pop());
    if (!sessions[sid]) return new Response('not found', { status: 404 });
    return Response.json(sessions[sid]);
  };

  // Missing session id -> 400
  const rBad = await worker.fetch(new Request('https://pagetree.dev/claim'), env, {}, fakeFetch);
  assert.equal(rBad.status, 400);

  // Paid one-time Pro -> 200 with verifiable PGT1 key
  const rPro = await worker.fetch(
    new Request('https://pagetree.dev/claim?session_id=cs_test_proSession0001'),
    env,
    {},
    fakeFetch,
  );
  assert.equal(rPro.status, 200);
  const proHtml = await rPro.text();
  const proKeyMatch = proHtml.match(/PGT1\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+/);
  assert.ok(proKeyMatch, 'claim page should include a PGT1 key');
  const verifiedPro = await verifyLicence(proKeyMatch[0], pub);
  assert.equal(verifiedPro.valid, true);
  assert.equal(verifiedPro.payload.k, 'pro');

  // Paid subscription API -> 200 with verifiable PGT1 key
  const rApi = await worker.fetch(
    new Request('https://pagetree.dev/claim?session_id=cs_test_apiSession0002'),
    env,
    {},
    fakeFetch,
  );
  assert.equal(rApi.status, 200);
  const apiHtml = await rApi.text();
  const apiKeyMatch = apiHtml.match(/PGT1\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+/);
  assert.ok(apiKeyMatch);
  const verifiedApi = await verifyLicence(apiKeyMatch[0], pub);
  assert.equal(verifiedApi.valid, true);
  assert.equal(verifiedApi.payload.k, 'api');

  // Unpaid session -> 402
  const rUnpaid = await worker.fetch(
    new Request('https://pagetree.dev/claim?session_id=cs_test_unpaidSession3'),
    env,
    {},
    fakeFetch,
  );
  assert.equal(rUnpaid.status, 402);
});

test('/api/stripe webhook still issues the licence when the key email fails, and a redelivery retries the send', async () => {
  const { pub, priv } = await generateKeyPair();
  const kv = makeKV();
  const emails = [];
  const env = makeEnv({ priv, pub, kv, emails });
  let failNext = true;
  env.EMAIL = {
    async send(msg) {
      if (failNext) {
        failNext = false;
        throw new Error('E_SENDER_NOT_VERIFIED');
      }
      emails.push(msg);
    },
  };

  const sessionObj = {
    id: 'cs_test_emailFail01',
    payment_link: 'plink_pro_1',
    mode: 'payment',
    status: 'complete',
    payment_status: 'paid',
    payment_intent: 'pi_test_email_fail_1',
    created: 1796256600,
    customer_details: { email: 'clerk@court.gov.uk' },
  };
  const fakeFetch = async () => Response.json(sessionObj);
  const body = JSON.stringify({
    type: 'checkout.session.completed',
    livemode: false,
    data: { object: sessionObj },
  });
  const sig = await signForTest(body, env.STRIPE_WEBHOOK_SECRET);
  const post = () =>
    worker.fetch(
      new Request('https://pagetree.dev/api/stripe', {
        method: 'POST',
        headers: { 'stripe-signature': sig },
        body,
      }),
      env,
      {},
      fakeFetch,
    );

  const res1 = await post();
  assert.equal(res1.status, 200, 'a failed key email must not fail the webhook');
  const issued = await res1.text();
  assert.match(issued, /^issued /);
  const licenceId = issued.slice('issued '.length);
  assert.equal(emails.length, 0);
  assert.ok(await kv.get(`p:${licenceId}`), 'the licence must be stored even when the email fails');
  assert.equal(await kv.get(`sent:${sessionObj.id}`), null, 'no send marker after a failed email');
  assert.match(await kv.get(`email_failed:${sessionObj.id}`), /E_SENDER_NOT_VERIFIED/);

  // Stripe redelivers (or an operator resends) and the binding now works: the key goes out.
  const res2 = await post();
  assert.equal(res2.status, 200);
  assert.equal(emails.length, 1);
  assert.equal(emails[0].to, 'clerk@court.gov.uk');
  assert.equal(await kv.get(`sent:${sessionObj.id}`), '1');
});

test('/api/stripe webhook issues once, emails buyer, and charge.refunded revokes licence', async () => {
  const { pub, priv } = await generateKeyPair();
  const kv = makeKV();
  const emails = [];
  const env = makeEnv({ priv, pub, kv, emails });

  const sessionObj = {
    id: 'cs_test_teamSession9999',
    payment_link: 'plink_team_1',
    mode: 'payment',
    status: 'complete',
    payment_status: 'paid',
    payment_intent: 'pi_test_team_9999',
    created: 1796256500,
    customer_details: { email: 'lead@court.gov.uk' },
  };
  const fakeFetch = async () => Response.json(sessionObj);

  // Bad signature -> 400
  const badRes = await worker.fetch(
    new Request('https://pagetree.dev/api/stripe', {
      method: 'POST',
      headers: { 'stripe-signature': 't=1,v1=invalid' },
      body: JSON.stringify({ type: 'checkout.session.completed', livemode: false }),
    }),
    env,
    {},
    fakeFetch,
  );
  assert.equal(badRes.status, 400);

  // Livemode mismatch -> ignored
  const wrongModeBody = JSON.stringify({
    type: 'checkout.session.completed',
    livemode: true,
    data: { object: sessionObj },
  });
  const wrongModeRes = await worker.fetch(
    new Request('https://pagetree.dev/api/stripe', {
      method: 'POST',
      headers: { 'stripe-signature': await signForTest(wrongModeBody, env.STRIPE_WEBHOOK_SECRET) },
      body: wrongModeBody,
    }),
    env,
    {},
    fakeFetch,
  );
  assert.equal(wrongModeRes.status, 200);
  assert.equal(await wrongModeRes.text(), 'ignored: other mode');

  // Valid checkout.session.completed -> issues & emails once
  const okBody = JSON.stringify({
    type: 'checkout.session.completed',
    livemode: false,
    data: { object: sessionObj },
  });
  const okSig = await signForTest(okBody, env.STRIPE_WEBHOOK_SECRET);
  const res1 = await worker.fetch(
    new Request('https://pagetree.dev/api/stripe', {
      method: 'POST',
      headers: { 'stripe-signature': okSig },
      body: okBody,
    }),
    env,
    {},
    fakeFetch,
  );
  assert.equal(res1.status, 200);
  const issuedText = await res1.text();
  assert.match(issuedText, /^issued /);
  const licenceId = issuedText.slice('issued '.length);
  assert.equal(emails.length, 1);
  assert.equal(emails[0].to, 'lead@court.gov.uk');

  // Duplicate delivery must not send a second email
  const res2 = await worker.fetch(
    new Request('https://pagetree.dev/api/stripe', {
      method: 'POST',
      headers: { 'stripe-signature': okSig },
      body: okBody,
    }),
    env,
    {},
    fakeFetch,
  );
  assert.equal(res2.status, 200);
  assert.equal(emails.length, 1);

  // charge.refunded revokes licence and publishes on /api/licence/revoked
  const refundBody = JSON.stringify({
    type: 'charge.refunded',
    livemode: false,
    data: { object: { refunded: true, payment_intent: 'pi_test_team_9999' } },
  });
  const refundRes = await worker.fetch(
    new Request('https://pagetree.dev/api/stripe', {
      method: 'POST',
      headers: { 'stripe-signature': await signForTest(refundBody, env.STRIPE_WEBHOOK_SECRET) },
      body: refundBody,
    }),
    env,
    {},
    fakeFetch,
  );
  assert.equal(refundRes.status, 200);
  assert.equal(await refundRes.text(), `revoked ${licenceId}`);

  const revListRes = await worker.fetch(new Request('https://pagetree.dev/api/licence/revoked'), env);
  assert.equal(revListRes.status, 200);
  const revJson = await revListRes.json();
  assert.deepEqual(revJson.revoked, [licenceId]);
});

test('customer.subscription.deleted revokes the Hosted Batch key', async () => {
  const { pub, priv } = await generateKeyPair();
  const kv = makeKV();
  const emails = [];
  const env = makeEnv({ priv, pub, kv, emails });
  const sessionObj = {
    id: 'cs_test_apiSession7777',
    payment_link: 'plink_api_1',
    mode: 'subscription',
    status: 'complete',
    payment_status: 'paid',
    subscription: 'sub_test_7777',
    created: 1796256600,
    customer_details: { email: 'ops@council.gov.uk' },
  };
  const fakeFetch = async () => Response.json(sessionObj);
  const post = async (event) => {
    const body = JSON.stringify({ livemode: false, ...event });
    return worker.fetch(
      new Request('https://pagetree.dev/api/stripe', {
        method: 'POST',
        headers: { 'stripe-signature': await signForTest(body, env.STRIPE_WEBHOOK_SECRET) },
        body,
      }),
      env,
      {},
      fakeFetch,
    );
  };
  const issued = await (await post({ type: 'checkout.session.completed', data: { object: sessionObj } })).text();
  assert.match(issued, /^issued /);
  const licenceId = issued.slice('issued '.length);
  const other = await post({ type: 'customer.subscription.deleted', data: { object: { id: 'sub_unknown' } } });
  assert.equal(await other.text(), 'ignored: no licence for that subscription');
  const ended = await post({ type: 'customer.subscription.deleted', data: { object: { id: 'sub_test_7777' } } });
  assert.equal(await ended.text(), `revoked ${licenceId}`);
  const list = await (await worker.fetch(new Request('https://pagetree.dev/api/licence/revoked'), env)).json();
  assert.deepEqual(list.revoked, [licenceId]);
});

test('/lost resends purchased keys and enforces hourly rate limit', async () => {
  const { pub, priv } = await generateKeyPair();
  const kv = makeKV();
  const emails = [];
  const env = makeEnv({ priv, pub, kv, emails });

  // Seed one purchase via webhook
  const sessionObj = {
    id: 'cs_test_siteSession7777',
    payment_link: 'plink_site_1',
    mode: 'payment',
    status: 'complete',
    payment_status: 'paid',
    payment_intent: 'pi_test_site_7777',
    created: 1796257000,
    customer_details: { email: 'admin@university.edu' },
  };
  const body = JSON.stringify({ type: 'checkout.session.completed', livemode: false, data: { object: sessionObj } });
  await worker.fetch(
    new Request('https://pagetree.dev/api/stripe', {
      method: 'POST',
      headers: { 'stripe-signature': await signForTest(body, env.STRIPE_WEBHOOK_SECRET) },
      body,
    }),
    env,
    {},
    async () => Response.json(sessionObj),
  );
  assert.equal(emails.length, 1);

  // Invalid email -> 400
  const fdBad = new FormData();
  fdBad.set('email', 'not-an-email');
  const rBad = await worker.fetch(
    new Request('https://pagetree.dev/lost', { method: 'POST', body: fdBad, headers: { 'cf-connecting-ip': '203.0.113.5' } }),
    env,
  );
  assert.equal(rBad.status, 400);

  // First 3 requests for the same email succeed and send email
  for (let i = 0; i < 3; i++) {
    const fd = new FormData();
    fd.set('email', 'admin@university.edu');
    const r = await worker.fetch(
      new Request('https://pagetree.dev/lost', { method: 'POST', body: fd, headers: { 'cf-connecting-ip': '203.0.113.5' } }),
      env,
    );
    assert.equal(r.status, 200);
  }
  assert.equal(emails.length, 4);

  // 4th request within the hour hits per-email rate limit -> 400
  const fd4 = new FormData();
  fd4.set('email', 'admin@university.edu');
  const r4 = await worker.fetch(
    new Request('https://pagetree.dev/lost', { method: 'POST', body: fd4, headers: { 'cf-connecting-ip': '203.0.113.5' } }),
    env,
  );
  assert.equal(r4.status, 400);
  assert.match(await r4.text(), /Too many requests/i);
});

test('licence-email counters separate accepted sends from failures and appear on /api/health', async () => {
  const { pub, priv } = await generateKeyPair();
  const kv = makeKV();
  const emails = [];
  const env = makeEnv({ priv, pub, kv, emails });
  let failNext = true;
  env.EMAIL = {
    async send(msg) {
      if (failNext) {
        failNext = false;
        throw new Error('E_RECIPIENT_SUPPRESSED');
      }
      emails.push(msg);
    },
  };

  const sessionObj = {
    id: 'cs_test_counters01',
    payment_link: 'plink_pro_1',
    mode: 'payment',
    status: 'complete',
    payment_status: 'paid',
    payment_intent: 'pi_test_counters_1',
    created: 1796258000,
    customer_details: { email: 'buyer@agency.example' },
  };
  const body = JSON.stringify({
    type: 'checkout.session.completed',
    livemode: false,
    data: { object: sessionObj },
  });
  const sig = await signForTest(body, env.STRIPE_WEBHOOK_SECRET);
  const post = () =>
    worker.fetch(
      new Request('https://pagetree.dev/api/stripe', {
        method: 'POST',
        headers: { 'stripe-signature': sig },
        body,
      }),
      env,
      {},
      async () => Response.json(sessionObj),
    );
  const health = async () =>
    (await worker.fetch(new Request('https://pagetree.dev/api/health'), env)).json();

  await post(); // the key email throws
  let h = await health();
  assert.equal(h.licences_issued, 1);
  assert.equal(h.email_failed, 1);
  assert.equal(h.email_accepted, 0);

  await post(); // Stripe redelivers and the binding works
  h = await health();
  assert.equal(h.licences_issued, 1, 'a redelivery must not count a second licence');
  assert.equal(h.email_failed, 1);
  assert.equal(h.email_accepted, 1);
  assert.equal(emails.length, 1);
});

test('Worker redirects /buy/*, /pricing, www host, and reports /api/health', async () => {
  const { pub, priv } = await generateKeyPair();
  const env = makeEnv({ priv, pub });

  const wwwRes = await worker.fetch(new Request('https://www.pagetree.dev/docs/?a=1'), env);
  assert.equal(wwwRes.status, 301);
  assert.equal(wwwRes.headers.get('location'), 'https://pagetree.dev/docs/?a=1');

  const pricingRes = await worker.fetch(new Request('https://pagetree.dev/pricing'), env);
  assert.equal(pricingRes.status, 301);
  assert.equal(pricingRes.headers.get('location'), 'https://pagetree.dev/#pricing');

  for (const tier of ['pro', 'team', 'site', 'api']) {
    const res = await worker.fetch(new Request(`https://pagetree.dev/buy/${tier}?ref=launch-01`), env);
    assert.equal(res.status, 302);
    assert.equal(res.headers.get('location'), `https://buy.stripe.com/test_${tier}?client_reference_id=launch-01`);
  }

  const unconfigured = await worker.fetch(
    new Request('https://pagetree.dev/buy/pro'),
    { ...env, PAYMENT_LINK_URLS: '{}' },
  );
  assert.equal(unconfigured.status, 503);

  const auditByEmail = await worker.fetch(new Request('https://pagetree.dev/buy/audit'), env);
  assert.equal(auditByEmail.status, 302);
  assert.equal(auditByEmail.headers.get('location'), 'https://pagetree.dev/ada-title-ii-pdf-audit/#price');
  const auditByCard = await worker.fetch(new Request('https://pagetree.dev/buy/audit'), {
    ...env,
    PAYMENT_LINK_URLS: '{"audit":"https://buy.stripe.com/test_audit"}',
  });
  assert.equal(auditByCard.headers.get('location'), 'https://buy.stripe.com/test_audit');

  const healthRes = await worker.fetch(new Request('https://pagetree.dev/api/health'), env);
  assert.equal(healthRes.status, 200);
  const health = await healthRes.json();
  assert.equal(health.stripe_key, true);
  assert.equal(health.signing_key, true);
  assert.equal(health.live, false);
});

test('a paid audit order is recorded and emailed once, and never becomes a licence', async () => {
  const { pub, priv } = await generateKeyPair();
  const kv = makeKV();
  const emails = [];
  const env = { ...makeEnv({ priv, pub, kv, emails }), AUDIT_LINK: 'plink_audit_1' };
  const session = {
    id: 'cs_test_auditOrder123456',
    created: 1798300000,
    mode: 'payment',
    status: 'complete',
    payment_status: 'paid',
    payment_link: 'plink_audit_1',
    payment_intent: 'pi_audit_1',
    customer_details: { email: 'clerk@city.example.gov' },
    custom_fields: [
      { key: 'website', type: 'text', text: { value: 'https://city.example.gov' } },
      { key: 'organization', type: 'text', text: { value: 'City of <Example>' } },
    ],
  };
  const fetchFn = async () => Response.json(session);
  const post = async (event) => {
    const raw = JSON.stringify(event);
    return worker.fetch(
      new Request('https://pagetree.dev/api/stripe', {
        method: 'POST',
        headers: { 'stripe-signature': await signForTest(raw, env.STRIPE_WEBHOOK_SECRET) },
        body: raw,
      }),
      env,
      {},
      fetchFn,
    );
  };
  const paid = { type: 'checkout.session.completed', livemode: false, data: { object: session } };

  // An unpaid session does nothing.
  session.payment_status = 'unpaid';
  assert.equal(await (await post(paid)).text(), 'ignored: not paid');
  assert.equal(kv.map.size, 0);
  session.payment_status = 'paid';

  // A failing mail provider still counts the order, and a redelivery sends the emails.
  const good = env.EMAIL;
  env.EMAIL = {
    async send() {
      throw new Error('provider down');
    },
  };
  assert.equal((await post(paid)).status, 200);
  env.EMAIL = good;
  for (let i = 0; i < 2; i++) {
    assert.equal(await (await post(paid)).text(), `audit order ${session.id}`);
  }
  assert.deepEqual(emails.map((m) => m.to), ['support@pagetree.dev', 'clerk@city.example.gov']);
  assert.equal(emails[0].replyTo, 'clerk@city.example.gov');
  assert.match(emails[0].text, /https:\/\/city\.example\.gov/);

  const health = await (await worker.fetch(new Request('https://pagetree.dev/api/health'), env)).json();
  assert.equal(health.audit_orders, 1);
  assert.equal(health.audit_email_failed, 1);
  assert.equal(health.licences_issued, 0);
  assert.ok(![...kv.map.keys()].some((k) => /^(p|b|pi|sub):/.test(k)), 'no licence record');

  const get = (path) => worker.fetch(new Request(`https://pagetree.dev${path}`), env, {}, fetchFn);
  const claim = await get(`/claim?session_id=${session.id}`);
  assert.equal(claim.status, 403);
  assert.doesNotMatch(await claim.text(), /PGT1\./);
  const order = await get(`/audit-order?session_id=${session.id}`);
  assert.equal(order.status, 200);
  assert.match(await order.text(), /City of &lt;Example&gt;/);
  session.payment_link = 'plink_pro_1';
  assert.equal((await get(`/audit-order?session_id=${session.id}`)).status, 403);
  assert.equal((await get('/audit-order')).status, 400);

  const refund = { type: 'charge.refunded', livemode: false, data: { object: { refunded: true, payment_intent: 'pi_audit_1' } } };
  assert.equal(await (await post(refund)).text(), 'ignored: no licence for that payment');
});

test('folder ZIP opens in unzip with the right names and bytes, and large folders split', async () => {
  const { zip, crc32, parts } = await import('../../web/zip.js');
  const { mkdtemp, writeFile } = await import('node:fs/promises');
  const { execFileSync } = await import('node:child_process');
  const { tmpdir } = await import('node:os');
  const { join } = await import('node:path');
  assert.equal(crc32(new TextEncoder().encode('123456789')), 0xcbf43926);
  const entry = (path, text) => {
    const bytes = new TextEncoder().encode(text);
    return { path, blob: new Blob([bytes]), crc: crc32(bytes) };
  };
  const entries = [entry('plans/budget.pdf', 'one'), entry('plans/2026/Áras é.pdf', 'two two')];
  const file = join(await mkdtemp(join(tmpdir(), 'pagetree-zip-')), 'a.zip');
  await writeFile(file, Buffer.from(await zip(entries).arrayBuffer()));
  const py = 'import sys,zipfile,json;z=zipfile.ZipFile(sys.argv[1]);assert z.testzip() is None;print(json.dumps({n:z.read(n).decode() for n in z.namelist()}))';
  assert.deepEqual(JSON.parse(execFileSync('python3', ['-I', '-c', py, file])), {
    'plans/budget.pdf': 'one',
    'plans/2026/Áras é.pdf': 'two two',
  });
  const sized = [40, 50, 20, 200, 10].map((size) => ({ blob: { size } }));
  assert.deepEqual(parts(sized, 100).map((g) => g.length), [2, 1, 1, 1]);
  assert.deepEqual(parts(sized, 1e6, 2).map((g) => g.length), [2, 2, 1]);
});

test('spreadsheet cells are quoted, and names that look like formulas stay text', async () => {
  const { csv } = await import('../../web/zip.js');
  assert.equal(csv([['=HYPERLINK("x")', 'a,b', -1, '']]), '\ufeff"\'=HYPERLINK(""x"")","a,b",-1,\r\n');
});

test('a Pro key opens folder repair from the claim page and the email, and an API key does not', async () => {
  const { claimPage } = await import('../src/pages.js');
  const { keyEmail } = await import('../src/sales.js');
  const made = (k) => ({ key: 'PGT1.a-b.c_d', payload: { k, id: 'x', iat: 1796256000 } });
  assert.match(await claimPage(made('pro')).text(), /href="\/repair\/#key=PGT1\.a-b\.c_d"/);
  assert.match(await claimPage(made('api')).text(), /href="\/#key=PGT1\.a-b\.c_d"/);
  const pro = keyEmail([made('pro')], 'https://pagetree.dev');
  assert.match(pro.text, /https:\/\/pagetree\.dev\/repair\/#key=PGT1\.a-b\.c_d/);
  assert.match(pro.html, /href="https:\/\/pagetree\.dev\/repair\/#key=/);
  assert.match(keyEmail([made('api')], 'https://pagetree.dev').text, /https:\/\/pagetree\.dev\/#key=/);
});
