# Licence email delivery — incident report (2026-12-03, resolved)

Status: **resolved.** On 3 December every licence email to `adam@algd.store` was deferred, because
the recipient's mail server (Fastmail) rejected `pagetree.dev` as blacklisted while the domain was less
than about 24 hours old. Cloudflare kept retrying, and all eight messages were delivered between 00:39
and 04:03 UTC on 4 December. A new send at 12:55:58 UTC on 4 December reached the inbox at 12:56:08 UTC.
No customer was affected: Stripe showed 0 checkout sessions on all four live payment links, and the
post-payment `/claim` page shows the key regardless of email.

## Cause

Fastmail answered every delivery attempt from 18:11 to 23:41 UTC on 3 December with:

> `451 4.7.1 <DATA>: Data command rejected: pagetree.dev is blacklisted`

Cloudflare classifies this reply as `errorCause: blacklist_domain_fastmail`. A 4xx reply is temporary,
so Cloudflare queued each message and retried it. The listing names the registrable domain, so mail from
the `mail.pagetree.dev` subdomain was rejected the same way. The first accepted delivery came at
00:39:11 UTC on 4 December. `pagetree.dev` was registered at 00:23:02 UTC on 3 December (RDAP), so the
block lifted at about 24 hours after registration.

`batchmark.dev` followed the same pattern. It was registered at 20:43 UTC on 2 December, its control
send at 18:31 UTC on 3 December was rejected as blacklisted five times, and it was delivered at 21:18 UTC,
24 h 35 min after registration. Fastmail did not say which list it uses, and Spamhaus refuses lookups
from this machine's resolver, so the list itself is not identified. URIBL does not list `pagetree.dev`.

The same send to a Gmail address (18:31:03 UTC, `<il0N62ugdLC3fRziHlIzyeEIJWh4A9m50cV5@pagetree.dev>`)
was delivered on the first attempt.

Cloudflare's "Network Performance Issues in Dallas and Amsterdam" incident, opened at 18:25 UTC, was a
coincidence and not the cause. Cloudflare support confirmed the cause on case #02468838.

## What `queued` means

Cloudflare Email Sending answers `delivered` only when the receiving server accepts the message during
the API call. Otherwise it answers `queued` and retries. The 12:55 UTC check on 4 December was answered
`queued` and still arrived 10 seconds later, so `queued` alone is not a fault.

## Where to see each attempt

The GraphQL Analytics dataset `emailSendingAdaptive` (account `e94a36090777d8eea8968737e7c9ffe8`) has
one row per attempt with `status`, `errorCause`, `errorDetail` (the receiving server's reply),
`messageId` and `sendingDomain`:

```bash
cat > /tmp/q.json <<'EOF'
{"query":"{ viewer { accounts(filter:{accountTag:\"e94a36090777d8eea8968737e7c9ffe8\"}) { emailSendingAdaptive(limit: 200, orderBy:[datetime_ASC], filter:{datetime_geq:\"2026-12-04T00:00:00Z\"}) { datetime status sendingDomain messageId errorCause errorDetail } } } }"}
EOF
secrets run CF_API_TOKEN=CLOUDFLARE_TOKEN -- sh -c 'curl -s https://api.cloudflare.com/client/v4/graphql \
  -H "Authorization: Bearer $CF_API_TOKEN" -H "content-type: application/json" --data @/tmp/q.json'
```

`GET /accounts/{id}/email/sending/messages/{message_id}` returns only the stored raw message (Email
preview), not its attempts. The id must include its angle brackets, URL-encoded (`%3C…%40…%3E`).

## Send a probe

```bash
secrets run CF_API_TOKEN=CLOUDFLARE_TOKEN -- sh -c '
curl -s -X POST https://api.cloudflare.com/client/v4/accounts/e94a36090777d8eea8968737e7c9ffe8/email/sending/send \
  -H "Authorization: Bearer $CF_API_TOKEN" -H "content-type: application/json" \
  -d "{\"to\":\"adam@algd.store\",\"from\":{\"address\":\"licence@mail.pagetree.dev\",\"name\":\"Pagetree\"},\"subject\":\"probe\",\"text\":\"probe\"}"'
```

## Sending setup

- Key email is sent from `licence@mail.pagetree.dev`, replies go to `support@pagetree.dev`. Sending
  from a subdomain keeps the sending reputation clear of the apex, which also carries Email Routing.
  `licence@pagetree.dev` remains an allowed sender.
- `_dmarc.pagetree.dev` and `_dmarc.mail.pagetree.dev` are `v=DMARC1; p=none; rua=mailto:support@pagetree.dev`.
  MX, SPF (`include:_spf.mx.cloudflare.net`) and DKIM (`cf-bounce._domainkey`) are published for both.
  The suppression list is empty and reputation is `healthy`.
- `preview_enabled` is off for `pagetree.dev` and on for `mail.pagetree.dev`.
- `/api/health` reports `licences_issued`, `email_accepted` and `email_failed`. `email_accepted` counts
  sends the provider accepted, including queued ones, never deliveries.
- The Stripe webhook (`we_1UiO09ISCz7PyaP9fEGV7tCA`) never fails because of email: the licence is
  issued and stored first, and a failed send is recorded as `email_failed:<session>`. The handler
  answers 200 either way, so Stripe does not retry by itself. A manual redelivery from the Stripe
  dashboard retries the send, and the buyer can also use `/lost`.

## Operator runbook

1. `curl -s https://pagetree.dev/api/health`: compare `licences_issued` with `email_accepted`.
2. If a buyer reports no email, look the send up in `emailSendingAdaptive` (above). A 4xx
   `errorDetail` means the receiving server is deferring it and Cloudflare is retrying. A 5xx means it
   was refused, so send the key from `/claim?session_id=…` or `/lost` by another route.
3. A buyer who has lost the post-payment page can still be served from `/claim?session_id=…`; the key
   is stored in KV under `p:<licence id>` and `b:<email hash>`.
