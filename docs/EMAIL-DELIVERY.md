# Licence email delivery — incident report (2026-12-03)

Status: **open, provider-side: delayed delivery.** Every send through Cloudflare Email Sending on
account `e94a36090777d8eea8968737e7c9ffe8` is accepted with the recipient under `queued`, and the
queue releases mail hours later. The `mail.batchmark.dev` control sent at 18:31 UTC was delivered
at 21:18:52 UTC (2 h 48 min), and an estate test from `unpane.com` took 30 h on 29–30 Nov. None of
the Pagetree messages from 18:12 UTC onwards had arrived by 21:55 UTC. No customer is affected: no
licence has been sold yet, and a buyer's key is delivered on the post-payment `/claim` page
regardless of email.

## Delayed, not lost

Received headers of the delivered control (`<f06ZsY0qtpaVLKx91phMjbQb3Rf7K8s1pVdT@mail.batchmark.dev>`):
`Date: 18:31:03 +0000`, handed to Fastmail by `ba-cai.cloudflare-email.net` at 21:18:50 UTC,
`Return-Path: bounces@cf-bounce.mail.batchmark.dev`, `dkim=pass` for both `mail.batchmark.dev` and
`cloudflare-email.net`. Every message on the `cf-bounce` return path in the mailbox shows a delay;
the one immediate delivery (Batchmark, 2 Dec, 7 s) carried an SRS return path through
`batchmark.dev` instead. A `queued` result therefore means "will be retried later", not "lost", and
the API offers no way to see when.

## Symptom

`POST /accounts/{account_id}/email/sending/send` (and `wrangler email sending send`, and the
Workers `send_email` binding) answer

```json
{"success":true,"result":{"message_id":"<…@pagetree.dev>","delivered":[],"queued":["adam@algd.store"],
 "permanent_bounces":[],"suppressed_recipients":[]}}
```

and the message never arrives. `cf email-sending limits get` keeps reporting
`{"quota":{"value":200,"unit":"day"},"usage":{"sent":0,"over_quota":false}}`.

## Evidence

| when (UTC) | transport | from | to | message id |
|---|---|---|---|---|
| 18:12 | `wrangler email sending send` | `licence@pagetree.dev` | `adam@algd.store` | (not captured) |
| 18:28 | REST | `licence@pagetree.dev` | `adam@algd.store` | `<JDzFSMKmDWp7ZtCpikB6BTcocO5Gs3zEr4R8@pagetree.dev>` |
| 18:35 | REST | `licence@pagetree.dev` | `adam.p.gibbons@gmail.com` | `<il0N62ugdLC3fRziHlIzyeEIJWh4A9m50cV5@pagetree.dev>` |
| 18:35 | REST (control) | `licence@mail.batchmark.dev` | `adam@algd.store` | `<f06ZsY0qtpaVLKx91phMjbQb3Rf7K8s1pVdT@mail.batchmark.dev>` |
| 20:48 | REST, email preview off | `licence@pagetree.dev` | `adam@algd.store` | `<cE4TqqmWn0rbEQGOMm3erNxaG6D23V2dj3hn@pagetree.dev>` |
| 20:49 | Workers `send_email` binding | `licence@pagetree.dev` | `adam@algd.store` | `<fnnpkBEsiA4bLaXqSg7f9uoOPRRgCIHvphip@pagetree.dev>` |
| 20:50 | REST, DMARC `p=none` | `licence@pagetree.dev` | `adam@algd.store` | `<gP31xKLdLIiYSM2J6u6EocjDUcrprtBsVJ6c@pagetree.dev>` |
| 20:51 | REST, subdomain sender | `licence@mail.pagetree.dev` | `adam@algd.store` | `<pz1VYfZxNOlXPDUC9n9He7dwsWLH3IKFJnrO@mail.pagetree.dev>` |
| 21:52 | REST, subdomain sender | `licence@mail.pagetree.dev` | `adam@algd.store` | `<rUZ7t0Bb7VHlY2mkHYfBXI4wRFvkVbeU8PDU@mail.pagetree.dev>` |

- The control row matters: `mail.batchmark.dev` (sending subdomain `2c31556505064bed9dc41269cf48842a`,
  created 2026-12-02T20:48:45Z) delivered a message to the same mailbox 7 seconds after sending
  yesterday; today's control queued and arrived 2 h 48 min late.
- `cf email-sending get <message-id>` returns `404 email.message.error.message_not_found` for every
  id above, so the messages are not in the store the Activity log reads.
- The Fastmail mailbox (`adam@algd.store`) showed no Pagetree message in any mailbox at 21:55 UTC,
  3 h 43 min after the first attempt; it kept receiving other mail throughout, including the
  delayed Batchmark control at 21:18.
- Cloudflare's status page lists Email Sending as operational.

## Ruled out

| hypothesis | test | result |
|---|---|---|
| DNS not ready | `cf email-sending subdomains dns status` for `pagetree.dev` (`a66eee7e…`) and `mail.pagetree.dev` (`9b767764…`) | `status: ready`, `errors: []` on both |
| DMARC `p=reject` rejecting unauthenticated mail | `_dmarc.pagetree.dev` and `_dmarc.mail.pagetree.dev` relaxed to `v=DMARC1; p=none; rua=mailto:support@pagetree.dev` | still queued, still undelivered |
| Email preview storage blocking the pipeline | `preview_enabled` set to `false` on `pagetree.dev` | no change |
| Wrong sender or unverified domain | apex sender and `mail.pagetree.dev` sender, both onboarded and `enabled` | both queue |
| Suppression list | `GET /accounts/{id}/email/sending/suppressions` | empty |
| Quota or reputation hold | `limits` 200/day with usage 0; `reputation` `healthy`, `grace_started_at: null` | not limited |
| Workers binding behaves differently from REST | throwaway Worker with `send_email`, invoked over HTTPS | accepted, same behaviour, no delivery feedback |
| Recipient mailbox is broken | Fastmail inbox keeps receiving other mail (DMARC reports, spam) | mailbox fine |

## Reproduce

```bash
secrets run CF_API_TOKEN=CLOUDFLARE_TOKEN -- sh -c '
curl -s -X POST https://api.cloudflare.com/client/v4/accounts/e94a36090777d8eea8968737e7c9ffe8/email/sending/send \
  -H "Authorization: Bearer $CF_API_TOKEN" -H "content-type: application/json" \
  -d "{\"to\":\"adam@algd.store\",\"from\":{\"address\":\"licence@pagetree.dev\",\"name\":\"Pagetree\"},\"subject\":\"probe\",\"text\":\"probe\"}"'
cf email-sending limits get
```

## Escalation text for Cloudflare

> Account `e94a36090777d8eea8968737e7c9ffe8`, Email Sending. Since 2026-12-03 18:12 UTC every send is
> accepted with `queued` and a message id, and delivery is delayed by hours or does not happen:
> `usage.sent` remains 0,
> `GET /accounts/{id}/email/sending/messages/{message_id}` returns
> `404 email.message.error.message_not_found` for every id, and no message reached the recipient's
> mail server (checked in the mailbox). Sending subdomains `pagetree.dev`
> (`a66eee7ef485483a9f8ffe614443899c`) and `mail.pagetree.dev` (`9b76776449ab467d8fdaf1e09d44c947`)
> both report DNS `ready`; account reputation is `healthy`; the suppression list is empty; quota is
> 200/day with usage 0. A send from `mail.batchmark.dev` at 18:31 UTC queued the same way and was
> handed to the recipient's MX by `ba-cai.cloudflare-email.net` at 21:18 UTC, 2 h 48 min late; the
> same subdomain delivered in 7 s on 2026-12-02. What causes a send to be queued instead of
> delivered, and can queued messages be inspected? Message ids: (the ids in the table above).

## What changed on our side

- `_dmarc.pagetree.dev` and `_dmarc.mail.pagetree.dev` are `v=DMARC1; p=none; rua=mailto:support@pagetree.dev`
  (the estate rule: never `p=reject` before SPF/DKIM alignment is verified in received headers).
- `preview_enabled` is off for `pagetree.dev`.
- `mail.pagetree.dev` is onboarded as a second sending subdomain, and key email now goes from
  `licence@mail.pagetree.dev` — the estate rule is to send from a subdomain, never the apex, so the
  sending reputation stays clear of the apex that also carries Email Routing. `licence@pagetree.dev`
  remains an allowed sender.
- `/api/health` now reports `licences_issued`, `email_accepted` and `email_failed` (Worker version
  `e4050811-f9c6-423f-9198-1c7cc324ea75`), so a gap between accepted sends and what buyers receive is
  visible without reading logs.
- The Stripe webhook never fails because of email: the licence is issued and stored first, a failed
  send is recorded as `email_failed:<session>`, and a redelivery retries it.

## Operator runbook

1. `curl -s https://pagetree.dev/api/health` — compare `licences_issued` with `email_accepted`.
2. If `email_accepted` grows while buyers report no mail, the provider is at fault: re-run the
   reproduction above and escalate with the message ids.
3. A buyer who has lost the post-payment page can still be served from `/claim?session_id=…`; the key
   is stored in KV under `p:<licence id>` and `b:<email hash>`.
4. Before trusting delivery again, send one probe and read the received headers:
   `Authentication-Results` must show `spf=pass` and `dkim=pass` aligned to `pagetree.dev`; only then
   tighten DMARC from `p=none`.
