# Provenance

Pagetree is AGPL-3.0-only. Copyright ALGD LTD.

## aspic

`crates/pdfobj` and `crates/pdftext` are derived from **aspic**
(https://github.com/Huckcity/aspic), copyright ALGD LTD, AGPL-3.0-only, at commit
`d22dd4289c1e9d432d0d606f1c278d4bbcb7c893` (2026-12-02). The same copyright holder relicenses
that subset for Pagetree. Aspic's public AGPL and its commercial licence for third parties are
unaffected.

Files taken and extended: `lexer`, `object`, `filters`, `crypt`, `document`, `writer`,
`content`, `fonts/*` (CMap, ToUnicode, TrueType/CFF/Type1, encodings), and the `xmp`, `icc`,
`jpx`, `appearance` modules where used. The embedded font tables in `fonts/data.rs` remain
third-party data under their original terms; see the upstream NOTICE.

## pdf.js (repair page only)

The repair page draws previews of a file's pictures with Mozilla's **pdf.js** (`pdfjs-dist` 6.5.438,
Apache-2.0, https://github.com/mozilla/pdf.js), unmodified. `site/build.sh` copies it from npm with its
licence, and with the licences of the JBIG2, OpenJPEG and qcms decoders it carries. It is not part of
the engine, the command-line tool or the API.

## Third-party judges (not linked, invoked as subprocesses)

- veraPDF — GPL-3.0+/MPL-2.0, https://verapdf.org
- Poppler (`pdftoppm`, `pdftotext`) — GPL-2.0+
- MuPDF (`mutool`) — AGPL-3.0
- qpdf — Apache-2.0
- pdfcpu — Apache-2.0
- PDFium, for cross-checks only where used.
