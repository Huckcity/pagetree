# Pagetree Identity

```identity
product: pagetree
domain: pagetree.dev
accent: "#0d5c50"
palette:
  paper: "#f5f3ec"
  paper-alt: "#ebe7dc"
  surface: "#ffffff"
  ink: "#141b24"
  ink-muted: "#424d5a"
  accent: "#0d5c50"
  accent-dark: "#09433a"
  accent-tint: "#e2f0ec"
  danger: "#9e2a2b"
  danger-tint: "#fae8e8"
  warn: "#7a4b00"
  warn-tint: "#fdf3dc"
  border: "#757065"
  rule: "#858074"
  code-bg: "#141b24"
  code-fg: "#eef2f5"
  code-muted: "#9fb0be"
type:
  display: '"Newsreader", "Charter", "Bitstream Charter", "Sitka Text", Cambria, Georgia, serif'
  body: '"Public Sans", ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto, sans-serif'
  mono: '"IBM Plex Mono", ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace'
motif: "archival drafting-proof sheet with a structural tag-tree margin rail and ruled ISO 14289 conformance stamp"
voice: "factual preflight inspector grounded in ISO 14289 clauses and measured veraPDF counts"
buyer: "accessibility coordinators, court and government publishing teams, university accessibility officers, and PDF remediation specialists"
```

## Buyer world and visual direction

Pagetree sits on the desk of people who sign off public documents before publication: court clerks, university accessibility coordinators, government publishing officers, and document remediation teams. Their daily references are preflight sheets, PDF tag trees, red-pencil clause annotations, and ISO 14289-1 and ISO 14289-2 validation reports.

The surface follows an archival drafting-proof sheet:

- Warm chalk proof paper (`#f5f3ec`) with crisp white inspection panels (`#ffffff`) and recessed proof bands (`#ebe7dc`).
- Deep slate ink (`#141b24`) for primary text and tabular figures, with muted slate (`#424d5a`) for clause metadata.
- Structural proof-mark spruce (`#0d5c50`) as the single primary accent for passing marks, active controls, and links.
- Error crimson (`#9e2a2b`) reserved for failing conformance stamps and error counts; ochre (`#7a4b00`) for warnings.
- System serif, sans, and monospace stacks with zero external font downloads so no visitor request leaves the browser.

This palette and motif stay fully distinct from sibling estate products: no amber parchment, no specimen-jar tags, no rounded soft-shadow cards, and no decorative gradients.

## Measured contrast (WCAG AA)

Every foreground and background pair is checked directly from CSS custom properties in `web/style.css`:

| Pair | Hex values | Contrast | Requirement |
|---|---|---:|---|
| Primary ink on chalk paper | `#141b24` on `#f5f3ec` | 15.61:1 | >= 4.5:1 |
| Primary ink on white surface | `#141b24` on `#ffffff` | 17.33:1 | >= 4.5:1 |
| Muted ink on chalk paper | `#424d5a` on `#f5f3ec` | 7.75:1 | >= 4.5:1 |
| Muted ink on recessed band | `#424d5a` on `#ebe7dc` | 6.96:1 | >= 4.5:1 |
| Spruce accent on chalk paper | `#0d5c50` on `#f5f3ec` | 7.10:1 | >= 4.5:1 |
| Spruce accent on spruce wash | `#0d5c50` on `#e2f0ec` | 6.72:1 | >= 4.5:1 |
| White text on spruce control | `#ffffff` on `#0d5c50` | 7.88:1 | >= 4.5:1 |
| Error crimson on chalk paper | `#9e2a2b` on `#f5f3ec` | 6.71:1 | >= 4.5:1 |
| Error crimson on crimson wash | `#9e2a2b` on `#fae8e8` | 6.30:1 | >= 4.5:1 |
| Warning ochre on ochre wash | `#7a4b00` on `#fdf3dc` | 6.72:1 | >= 4.5:1 |
| Code text on slate block | `#eef2f5` on `#141b24` | 15.39:1 | >= 4.5:1 |
| Control border on chalk paper | `#757065` on `#f5f3ec` | 4.44:1 | >= 3.0:1 |
| Hairline rule on chalk paper | `#858074` on `#f5f3ec` | 3.54:1 | >= 3.0:1 |

## Signature details

1. **Structural tag-tree margin rail**: Beside the browser checker sits a ruled vertical margin column displaying the PDF logical tree hierarchy (`Document` -> `Sect` -> `H1` / `P` / `Table` / `Figure` / `Artifact`) with monospaced node markers that update when a file is inspected.
2. **Ruled conformance stamp**: Every inspection result opens with a double-ruled proof stamp stating the verdict (`PASS` or `FAIL`), the standard (`ISO 14289-1` or `ISO 14289-2`), and a textual symbol (`✓` or `✕`) so conformance status is clear without relying on colour.

## Voice rules

Pagetree writes plain, complete sentences that name what the tool checks, what it repairs, what the independent judges measured, and where human review remains necessary. Headings are plain labels or direct statements set in a single style.

| Surface | Write this | Avoid this |
|---|---|---|
| Hero heading | Check and repair PDF/UA-1 and PDF/UA-2 accessibility locally. | Accessibility compliance that works, *checked in seconds*. |
| Checker empty state | Drop a PDF here or choose a file to inspect it against ISO 14289-1 or ISO 14289-2 in this browser tab. | Ready to supercharge your PDF accessibility? |
| Invalid file error | Pagetree could not parse this file as a PDF. Choose a valid PDF document and try again. | Oops! Something went wrong reading your file. |
| Semantic accuracy note | Semantic remediation is assisted. Human review of headings, tables, and complex reading order remains necessary. | Near-perfect AI tagging with zero manual effort. |
| Legal scope note | Pagetree reports ISO 14289-1 and ISO 14289-2 conformance findings. It does not provide legal advice or certify statutory compliance. | Full ADA and EAA legal compliance guaranteed. |
| Claim page heading | Your Pagetree licence key is ready. | Unlock Pro magic now! |
| Key verification error | This key does not match the Pagetree signing key. Copy the full PGT1 string and try again. | Invalid token. |

## Invariants for future edits

- Keep every benchmark figure tied to the published `bench/scoreboard` output (`veraPDF 1.30.4`).
- State both the 376/376 (100.0%) rebuilt UA-1 pass rate and the measured semantic role accuracy (38.6% across 376 real documents, 41.0% on 152 strict UA-1 documents, 88.8% on 19 conformance fixtures) openly on the page.
- Never load external web fonts, analytics scripts, or third-party tracking assets.
- Render all untrusted PDF filenames, validation messages, and licence text via DOM text nodes so cross-site scripting cannot occur.
- Maintain responsive layout with zero horizontal overflow at 1280 px and 380 px.
