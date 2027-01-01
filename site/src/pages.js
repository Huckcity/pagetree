// Server-rendered licence claim and recovery pages using Pagetree's stylesheet.
import { KIND_NAME } from './sales.js';

const esc = (s) =>
  String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');

const HEAD = (title) => `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<title>${esc(title)} — Pagetree</title>
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="/style.css">
</head>
<body>
<div class="wrap">
<header class="top">
  <a class="brand" href="/">
    <span class="brand-name">Pagetree</span>
    <span class="brand-tag">ISO 14289</span>
  </a>
  <nav class="primary" aria-label="Primary">
    <a href="/#checker">Check a PDF</a>
    <a href="/repair/">Repair</a>
    <a href="/#pricing">Pricing</a>
    <a href="/docs/">Developers</a>
    <a href="/lost">Lost key</a>
  </nav>
</header>
<main>`;

const FOOT = `</main>
<footer class="site-foot">
  <div>Pagetree · ALGD LTD (Company No. NI744090), Omagh, Northern Ireland</div>
  <nav aria-label="Footer">
    <a href="/terms/">Terms</a>
    <a href="/privacy/">Privacy</a>
    <a href="/refunds/">Refunds</a>
    <a href="mailto:support@pagetree.dev">support@pagetree.dev</a>
  </nav>
</footer>
</div>
<script src="/claim.js" defer></script>
</body>
</html>`;

const HEADERS = {
  'content-type': 'text/html; charset=utf-8',
  'cache-control': 'no-store',
  'referrer-policy': 'no-referrer',
  'x-robots-tag': 'noindex',
  'x-content-type-options': 'nosniff',
  'content-security-policy':
    "default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'",
};

const html = (body, status = 200) => new Response(body, { status, headers: HEADERS });
const day = (unix) => new Date(unix * 1000).toISOString().slice(0, 10);

export function claimPage({ key, payload }) {
  const name = KIND_NAME[payload.k] || 'Pagetree';
  // Hosted Batch is used through the API; every other key opens folder repair.
  const folder = payload.k !== 'api';
  const fileText = `${name} licence key\n\n${key}\n\nLicence ${payload.id}, issued ${day(payload.iat)}.\nRecover lost keys at /lost on pagetree.dev.\n`;
  return html(`${HEAD('Your licence key')}
<section class="hero">
  <div class="eyebrow">Payment received</div>
  <h1>Your ${esc(name)} licence key is ready.</h1>
  <p class="lede">${folder ? 'Use the key in this browser to repair whole folders of PDFs, and keep a copy for the command-line tool.' : 'Verify this key in your browser with one click, and store a copy for your build runners.'} This page remains valid if you bookmark it.</p>
  <div class="claim-box">
    <div class="report-head">
      <div>
        <div class="report-file">${esc(name)}</div>
        <div class="report-meta">Licence ${esc(payload.id)} · ${esc(payload.e || '')} · issued ${esc(day(payload.iat))}</div>
      </div>
      <div class="stamp pass">✓ ISSUED · PGT1</div>
    </div>
    <label for="k" class="note">Signed offline Ed25519 key</label>
    <textarea id="k" class="claim-key" readonly spellcheck="false">${esc(key)}</textarea>
    <div class="report-actions">
      <a class="btn primary" id="usekey" href="${folder ? '/repair/' : '/'}#key=${encodeURIComponent(key)}">Use key in this browser</a>
      <button type="button" class="btn secondary" data-copy="k">Copy key</button>
      <a class="btn secondary" download="pagetree-licence.txt" href="data:text/plain;charset=utf-8,${encodeURIComponent(fileText)}">Save as text file</a>
    </div>
  </div>
</section>
${FOOT}`);
}

const FAIL_TITLE = {
  400: 'Checkout link is incomplete',
  402: 'Payment is still completing',
  403: 'Checkout session belongs to another product',
  404: 'Checkout session was not found',
  500: 'Licence service error',
  502: 'Stripe did not respond',
};

export function failPage(status, message, retryUrl) {
  const retry = [402, 500, 502].includes(status);
  return html(
    `${HEAD('Licence key')}
<section class="hero">
  <div class="eyebrow">Licence status</div>
  <h1>${esc(FAIL_TITLE[status] || 'Could not issue a licence key yet')}.</h1>
  <p class="lede">${esc(message)}</p>
  <div class="report-actions">
    ${retry && retryUrl ? `<a class="btn primary" href="${esc(retryUrl)}">Try again</a>` : ''}
    <a class="btn secondary" href="/lost">Recover key by email</a>
  </div>
</section>
${FOOT}`,
    status,
  );
}

export function lostPage({ message = '', done = false, email = '' } = {}) {
  return html(
    `${HEAD('Recover licence key')}
<section class="hero">
  <div class="eyebrow">Key recovery</div>
  <h1>${done ? 'Check your email inbox.' : 'Recover your Pagetree licence key.'}</h1>
  ${
    done
      ? `<p class="lede">If <strong>${esc(email)}</strong> was used to purchase Pagetree, every key issued to that address is on its way now.</p>`
      : `<p class="lede">Enter the email address used during Stripe checkout. Pagetree will send every licence key associated with that address.</p>
  <form method="post" action="/lost" class="claim-box">
    <label for="email">Checkout email address</label>
    <div class="licence-row">
      <input id="email" name="email" type="email" required autocomplete="email" value="${esc(email)}" placeholder="you@organisation.org">
      <button class="btn primary" type="submit">Send my key</button>
    </div>
    ${message ? `<p class="note" role="alert">${esc(message)}</p>` : ''}
  </form>`
  }
</section>
${FOOT}`,
    message ? 400 : 200,
  );
}

export function orderPage({ email, organization, website }) {
  return html(`${HEAD('Audit order received')}
<section class="hero">
  <div class="eyebrow">Payment received</div>
  <h1>Your website PDF audit is ordered.</h1>
  <p class="lede">We will write to <strong>${esc(email)}</strong> within two business days to confirm the scope and give you a delivery date.</p>
  <div class="table-wrap">
    <table class="data">
      <tbody>
        <tr><th scope="row">Website</th><td>${esc(website)}</td></tr>
        <tr><th scope="row">Organization</th><td>${esc(organization)}</td></tr>
        <tr><th scope="row">Order</th><td>One website, up to 1,000 PDFs, with one repeat check</td></tr>
      </tbody>
    </table>
  </div>
  <p>If your website blocks automated readers, ask whoever runs it to allow the name <strong>PagetreeAudit</strong>. If anything here is wrong, email <a href="mailto:support@pagetree.dev">support@pagetree.dev</a>.</p>
</section>
${FOOT}`);
}

export function orderFailPage(status, message, retryUrl) {
  const retry = [402, 500, 502].includes(status);
  return html(
    `${HEAD('Audit order')}
<section class="hero">
  <div class="eyebrow">Audit order</div>
  <h1>We could not show this order.</h1>
  <p class="lede">${esc(message)} If you have paid, your order is safe: email <a href="mailto:support@pagetree.dev">support@pagetree.dev</a> and we will confirm it.</p>
  <div class="report-actions">
    ${retry && retryUrl ? `<a class="btn primary" href="${esc(retryUrl)}">Try again</a>` : ''}
    <a class="btn secondary" href="/ada-title-ii-pdf-audit/">About the audit</a>
  </div>
</section>
${FOOT}`,
    status,
  );
}
