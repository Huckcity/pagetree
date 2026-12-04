# Licence email delivery — incident report (2026-12-03)

Status: **open.** Every send through Cloudflare Email Sending on account
`e94a36090777d8eea8968737e7c9ffe8` is accepted with the recipient under `queued` (not
`delivered`), and no Pagetree message had reached `adam@algd.store` by 00:05 UTC on 4 December,
about 6 hours after the first send. Cloudflare support case **#02468838** (P3, zones `pagetree.dev`
and `batchmark.dev`) was opened at about 23:50 UTC on 3 December with the escalation text below.
The Amsterdam incident was still in "monitoring" at 00:05 UTC. Cloudflare stores the messages (they can be fetched by id), so they were accepted
into its pipeline; whether they will still be delivered is unknown. No customer is affected:
Stripe shows 0 checkout sessions on all four live Pagetree payment links (checked 22:30 UTC), and
a buyer's key is shown on the post-payment `/claim` page regardless of email.

Everything below was re-checked at 22:20–22:40 UTC unless marked otherwise.

## Leading lead: a Cloudflare network incident in Amsterdam

Cloudflare's status page has had "Network Performance Issues in Dallas and Amsterdam" open since
18:25 UTC (minor; "a fix has been implemented and we are monitoring" at 20:34 UTC). The first
Pagetree send was at 18:12 UTC. The recipient domain's MX is `eu1-smtp.messagingengine.com`
(Fastmail), and the one delayed message that did arrive was handed to Fastmail's `ams-mx-02` in
Amsterdam. This is a timing correlation, not proof: the Batchmark control from the same minute
arrived at 21:18 UTC, while the Pagetree messages had not by 22:37 UTC.

## What the mailbox shows (received headers)

| message | `Date:` header | handed to Fastmail | delay | return path |
|---|---|---|---|---|
| Stowproof test, 30 Nov | 21:19:33 | 21:19:41 | 8 s | `cf-bounce.stowproof.com` |
| Unpane test, 29–30 Nov | 29 Nov 15:57:01 | 30 Nov 22:06:40 | 30 h | `cf-bounce.unpane.com` |
| Batchmark test, 2 Dec | 20:49:13 | 20:49:20 | 7 s | SRS via `batchmark.dev` |
| Batchmark control, 3 Dec | 18:31:03 | 21:18:50 | 2 h 48 min | `cf-bounce.mail.batchmark.dev` |

So the same `cf-bounce` path has delivered in seconds and in hours; long delays have happened
before (Unpane, 29 Nov). All four passed DKIM for both the sending domain and
`cloudflare-email.net`.

## Sends from this incident

Message ids were looked up with `GET /accounts/{id}/email/sending/messages/{message_id}`, where
the id **includes its angle brackets, URL-encoded** (`%3C…%40…%3E`). Without the brackets every
lookup answers `404 email.message.error.message_not_found`, which is what an earlier session saw
and misread as "not stored". "Stored" means Email preview kept a copy (preview is on for
`mail.pagetree.dev` and `mail.batchmark.dev`; it was switched off for `pagetree.dev` at
20:48:07 UTC).

| `Date:` (UTC) | transport | from | to | message id | stored |
|---|---|---|---|---|---|
| ~18:12 | `wrangler email sending send` | `licence@pagetree.dev` | `adam@algd.store` | not captured | — |
| 18:28:14 | REST | `licence@pagetree.dev` | `adam@algd.store` | `<JDzFSMKmDWp7ZtCpikB6BTcocO5Gs3zEr4R8@pagetree.dev>` | yes |
| 18:31:03 | REST | `licence@pagetree.dev` | `adam.p.gibbons@gmail.com` | `<il0N62ugdLC3fRziHlIzyeEIJWh4A9m50cV5@pagetree.dev>` | yes |
| 18:31:03 | REST (control) | `licence@mail.batchmark.dev` | `adam@algd.store` | `<f06ZsY0qtpaVLKx91phMjbQb3Rf7K8s1pVdT@mail.batchmark.dev>` | yes — arrived 21:18:50 |
| 20:48:12 | REST | `licence@pagetree.dev` | `adam@algd.store` | `<cE4TqqmWn0rbEQGOMm3erNxaG6D23V2dj3hn@pagetree.dev>` | yes |
| ~20:49 | Workers `send_email` binding | `licence@pagetree.dev` | `adam@algd.store` | `<fnnpkBEsiA4bLaXqSg7f9uoOPRRgCIHvphip@pagetree.dev>` | no (preview off) |
| ~20:50 | REST | `licence@pagetree.dev` | `adam@algd.store` | `<gP31xKLdLIiYSM2J6u6EocjDUcrprtBsVJ6c@pagetree.dev>` | no (preview off) |
| 20:51:54 | REST, subdomain sender | `licence@mail.pagetree.dev` | `adam@algd.store` | `<pz1VYfZxNOlXPDUC9n9He7dwsWLH3IKFJnrO@mail.pagetree.dev>` | yes |
| 21:52:13 | REST, subdomain sender | `licence@mail.pagetree.dev` | `adam@algd.store` | `<rUZ7t0Bb7VHlY2mkHYfBXI4wRFvkVbeU8PDU@mail.pagetree.dev>` | yes |
| 22:37:47 | REST, subdomain sender | `licence@mail.pagetree.dev` | `adam@algd.store` | `<wVCf9VRtbbDthFBWDVxO5YvtG6eAOpLnhL10@mail.pagetree.dev>` | — |

Times marked `~` come from an earlier session's notes and could not be re-checked. The Gmail
recipient could not be checked from here: this session has no access to that mailbox, and a
throwaway test inbox was not allowed. Fetching a stored message by id returns its raw source only,
not its delivery attempts.

## Checked and not the cause

| hypothesis | check | result |
|---|---|---|
| DNS records missing | `cf email-sending subdomains dns status` on both subdomains; `dig` against 1.1.1.1 | MX, SPF (`include:_spf.mx.cloudflare.net`) and DKIM (`cf-bounce._domainkey`) present on both |
| DMARC rejecting | `dig _dmarc.pagetree.dev`, `_dmarc.mail.pagetree.dev` | both `p=none` |
| Suppression list | `GET …/email/sending/suppressions` | empty |
| Quota | `cf email-sending limits get` | 100/day (it read 200/day earlier today), `usage.sent` 0, `recipient_mode: arbitrary` |
| Reputation hold | `cf email-sending reputation get` | `healthy`, `grace_started_at: null` |
| Email preview holding mail | Cloudflare docs: preview only stores a copy for the Activity log | not a hold |
| Recipient mailbox | Fastmail JMAP search over all mailboxes | receives other mail; the Batchmark control arrived |

`usage.sent` has stayed 0 through every accepted send, including the Batchmark control that was
delivered, so it does not track deliveries and says nothing either way.

## Escalation text for Cloudflare

> Account `e94a36090777d8eea8968737e7c9ffe8`, Email Sending. Since 2026-12-03 18:12 UTC every send
> to a Fastmail-hosted recipient (MX `eu1-smtp.messagingengine.com`) is answered with the recipient
> under `queued`. A send from `mail.batchmark.dev` at 18:31 UTC was handed to the recipient's MX at
> 21:18 UTC (2 h 48 min); sends from `pagetree.dev` and `mail.pagetree.dev` between 18:28 and 22:37
> UTC had not arrived by 22:37 UTC. The messages are stored (retrievable by id), DNS for both
> sending subdomains is complete, the suppression list is empty and reputation is `healthy`. Is
> this related to the Amsterdam network incident opened at 18:25 UTC, what decides `queued`
> instead of `delivered`, and is there a way to see a queued message's delivery attempts? Message
> ids: the stored ids in the table above.

## Reproduce

```bash
secrets run CF_API_TOKEN=CLOUDFLARE_TOKEN -- sh -c '
curl -s -X POST https://api.cloudflare.com/client/v4/accounts/e94a36090777d8eea8968737e7c9ffe8/email/sending/send \
  -H "Authorization: Bearer $CF_API_TOKEN" -H "content-type: application/json" \
  -d "{\"to\":\"adam@algd.store\",\"from\":{\"address\":\"licence@pagetree.dev\",\"name\":\"Pagetree\"},\"subject\":\"probe\",\"text\":\"probe\"}"'
cf email-sending limits get
```

## What changed on our side

- `_dmarc.pagetree.dev` and `_dmarc.mail.pagetree.dev` are `v=DMARC1; p=none; rua=mailto:support@pagetree.dev`
  (the estate rule: never `p=reject` before SPF/DKIM alignment is verified in received headers).
- `preview_enabled` is off for `pagetree.dev` and on for `mail.pagetree.dev` (the sender in use).
- `mail.pagetree.dev` is onboarded as a second sending subdomain, and key email now goes from
  `licence@mail.pagetree.dev` — the estate rule is to send from a subdomain, never the apex, so the
  sending reputation stays clear of the apex that also carries Email Routing. `licence@pagetree.dev`
  remains an allowed sender.
- `/api/health` reports `licences_issued`, `email_accepted` and `email_failed`. They count what the
  provider accepted since they were added on 2026-12-03, never deliveries.
- The Stripe webhook (`we_1UiO09ISCz7PyaP9fEGV7tCA`, enabled, live, listening for
  `checkout.session.completed` among others) never fails because of email: the licence is issued and
  stored first, and a failed send is recorded as `email_failed:<session>`. The handler answers 200
  either way, so Stripe does not retry on its own; a manual redelivery from the Stripe dashboard
  retries the send, and the buyer can also use `/lost`.

## Operator runbook

1. `curl -s https://pagetree.dev/api/health` — compare `licences_issued` with `email_accepted`.
2. If `email_accepted` grows while buyers report no mail, the provider is at fault: re-run the
   reproduction above and escalate with the message ids.
3. A buyer who has lost the post-payment page can still be served from `/claim?session_id=…`; the key
   is stored in KV under `p:<licence id>` and `b:<email hash>`.
4. Before trusting delivery again, send one probe and read the received headers:
   `Authentication-Results` must show `spf=pass` and `dkim=pass` aligned to `pagetree.dev`; only then
   tighten DMARC from `p=none`.
