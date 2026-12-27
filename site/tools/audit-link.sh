#!/usr/bin/env bash
# Create the $490 website PDF audit product, price and payment link, and print their ids.
#   site/tools/audit-link.sh --sandbox http://localhost:8787      (Stripe CLI session, test mode)
#   secrets run STRIPE_ORG_LIVE_KEY -- bash site/tools/audit-link.sh --live
# It stops if an active audit product already exists, so it is safe to run twice.
# Afterwards: put the link id in AUDIT_LINK and its url under "audit" in PAYMENT_LINK_URLS
# (site/wrangler.jsonc). Never add it to PAYMENT_LINKS: those links issue licence keys.
set -euo pipefail

case "${1:-}" in
  --sandbox)
    BASE="${2:-http://localhost:8787}"
    get() { stripe get "/v1/$1" 2>/dev/null; }
    post() { local r="$1"; shift; stripe post "/v1/$r" "$@" 2>/dev/null; }
    ;;
  --live)
    BASE="https://pagetree.dev"
    api() {
      local r="$1"; shift
      curl -4 -sS "https://api.stripe.com/v1/$r" -H @- "$@" <<H
Authorization: Bearer $STRIPE_ORG_LIVE_KEY
Stripe-Version: 2025-08-27.basil
Stripe-Context: acct_1UKO7rISCz7PyaP9
H
    }
    get() { api "$1"; }
    post() { api "$@"; }
    ;;
  *) echo "usage: audit-link.sh --sandbox [base url] | --live" >&2; exit 2 ;;
esac

# Print a created object's id, or stop with Stripe's own message.
id() { jq -er 'if .id then .id else error(.error.message // "no id returned") end'; }

LIST="$(get 'products?active=true&limit=100')"
jq -e '.data' >/dev/null <<<"$LIST" || { echo "could not list products" >&2; exit 1; }
FOUND="$(jq -r '[.data[] | select(.active and .metadata.product == "pagetree" and .metadata.tier == "audit") | .id] | join(" ")' <<<"$LIST")"
if [ -n "$FOUND" ]; then
  echo "an audit product already exists: $FOUND" >&2
  exit 1
fi

TAG=(-d "metadata[product]=pagetree" -d "metadata[tier]=audit")
PRODUCT="$(post products -d "name=Pagetree website PDF audit" \
  -d "description=Accessibility check of one public website, up to 1,000 PDFs: a spreadsheet of findings, a two-page summary and one repeat check." \
  "${TAG[@]}" | id)"
PRICE="$(post prices -d "product=$PRODUCT" -d currency=usd -d unit_amount=49000 "${TAG[@]}" | id)"
post payment_links -d "line_items[0][price]=$PRICE" -d "line_items[0][quantity]=1" \
  -d "custom_fields[0][key]=website" -d "custom_fields[0][type]=text" \
  -d "custom_fields[0][label][type]=custom" -d "custom_fields[0][label][custom]=Website address to audit" \
  -d "custom_fields[1][key]=organization" -d "custom_fields[1][type]=text" \
  -d "custom_fields[1][label][type]=custom" -d "custom_fields[1][label][custom]=Organization" \
  -d billing_address_collection=required -d "invoice_creation[enabled]=true" "${TAG[@]}" \
  -d "after_completion[type]=redirect" \
  -d "after_completion[redirect][url]=$BASE/audit-order?session_id={CHECKOUT_SESSION_ID}" |
  jq --arg product "$PRODUCT" --arg price "$PRICE" \
    'if .id then {link: .id, url, livemode, active, product: $product, price: $price} else error(.error.message) end'
