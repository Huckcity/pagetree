// Pagetree Cloudflare Worker: static WebAssembly checker assets plus /buy/*, /claim, /audit-order, /lost, /api/stripe, /api/health, and /api/licence/revoked.
import { auditOrder, claim, counters, lost, webhook, revokedList } from './sales.js';
import { claimPage, failPage, lostPage, orderFailPage, orderPage } from './pages.js';
import { SESSION_RE, secret } from './stripe.js';

const BUY_ROUTES = new Set(['/buy/pro', '/buy/team', '/buy/site', '/buy/api', '/buy/audit']);
const plain = (s, status = 200) =>
  new Response(s, { status, headers: { 'content-type': 'text/plain; charset=utf-8' } });

export default {
  async fetch(request, env, ctx, fetchFn = fetch) {
    const url = new URL(request.url);
    if (url.hostname === 'www.pagetree.dev') {
      return Response.redirect(`https://pagetree.dev${url.pathname}${url.search}`, 301);
    }
    const path = url.pathname.replace(/\/+$/, '') || '/';
    const origin = url.origin;

    if (path === '/pricing') {
      return Response.redirect(`${origin}/#pricing`, 301);
    }

    if (BUY_ROUTES.has(path)) {
      const links = JSON.parse(env.PAYMENT_LINK_URLS || '{}');
      const tier = path.slice(5);
      const to = links[tier];
      // Without a payment link the audit is still on sale: its page takes orders by email.
      if (!to && tier === 'audit') {
        return new Response(null, {
          status: 302,
          headers: { location: `${origin}/ada-title-ii-pdf-audit/#price`, 'cache-control': 'no-store' },
        });
      }
      if (!to) return plain('Purchasing for this tier is not open yet.', 503);
      const target = new URL(to);
      const ref = url.searchParams.get('ref') || '';
      if (/^[a-z0-9-]{1,40}$/.test(ref)) target.searchParams.set('client_reference_id', ref);
      return new Response(null, {
        status: 302,
        headers: { location: target.toString(), 'cache-control': 'no-store' },
      });
    }

    if (path === '/claim') {
      const sid = url.searchParams.get('session_id') || '';
      if (!SESSION_RE.test(sid)) {
        return failPage(
          400,
          'This link is missing a valid checkout session identifier. Use the link from your payment confirmation or recover your key by email.',
        );
      }
      try {
        return claimPage(await claim(sid, env, fetchFn));
      } catch (e) {
        return failPage(
          e.status || 500,
          e.status ? e.message : 'Something went wrong while reading your checkout session. Refresh or recover your key by email.',
          url.pathname + url.search,
        );
      }
    }

    if (path === '/audit-order') {
      const sid = url.searchParams.get('session_id') || '';
      if (!SESSION_RE.test(sid)) {
        return orderFailPage(400, 'This link is missing its checkout reference. Use the link you were sent to after paying.');
      }
      try {
        return orderPage(await auditOrder(sid, env, fetchFn));
      } catch (e) {
        return orderFailPage(
          e.status || 500,
          e.status ? e.message : 'Something went wrong while reading your order. Refresh in a minute.',
          url.pathname + url.search,
        );
      }
    }

    if (path === '/lost') {
      if (request.method === 'POST') {
        const form = await request.formData().catch(() => null);
        const email = String(form?.get('email') || '');
        try {
          const r = await lost(email, request.headers.get('cf-connecting-ip') || 'local', env, origin);
          return r.ok ? lostPage({ done: true, email }) : lostPage({ message: r.message, email });
        } catch {
          return lostPage({ message: 'We could not send the email just now. Try again shortly.', email });
        }
      }
      return lostPage();
    }

    if (path === '/api/stripe' && request.method === 'POST') {
      try {
        const r = await webhook(request, env, origin, fetchFn);
        return plain(r.body, r.status);
      } catch (e) {
        return plain(`error: ${e.message}`, 500);
      }
    }

    if (path === '/api/health') {
      const has = {
        stripe_key: !!(await secret(env, 'STRIPE_KEY')),
        webhook_secret: !!(await secret(env, 'STRIPE_WEBHOOK_SECRET')),
        signing_key: !!(await secret(env, 'LICENCE_SIGNING_KEY')),
        mail: !!env.EMAIL,
        kv: !!env.LICENCES,
        live: String(env.LIVEMODE) === 'true',
      };
      // email_accepted counts sends the provider accepted, not deliveries: a provider can accept a
      // message and never hand it over, so a gap against licences_issued is an operator signal.
      const stats = await counters(env);
      return Response.json(
        { ok: Object.values(has).every(Boolean), ...has, ...stats },
        { headers: { 'cache-control': 'no-store' } },
      );
    }

    if (path === '/api/licence/revoked') {
      return Response.json(
        { revoked: await revokedList(env) },
        { headers: { 'cache-control': 'public, max-age=600' } },
      );
    }

    if (!env.ASSETS) return plain('Not found', 404);
    return env.ASSETS.fetch(request);
  },
};
