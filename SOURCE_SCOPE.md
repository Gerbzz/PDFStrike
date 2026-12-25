# PDFStrike source scope

PDFStrike adapts pinned `storytold/pdfcraft` source at commit `ebbcabe3f90b9dc6a5dbd91cc90500eefda7ae72` (`v0.23.1`, **+9,787 commits** ahead of the prior `b8ddf71e30959dc8a5ca4b66c40b8fcaea68cf76` snapshot from October 2026). All upstream PdfCraft donor crates retain their original MIT/Apache-2.0 license files, `ATTRIBUTION.md`/`ATTRIBUTION.toml`, `NOTICE`, Lucide icons, and font licenses.

## Unified workspace (2026-12-25)

The prior dual-workspace layout (`apps/pdfstrike` + `vendor/pdfcraft` alongside a separate `native/pdfstrike` workspace) has been consolidated into the single `v0.23.1` root workspace:

- `crates/pdfstrike-project/` — first-party `.pdfstrike` project archive and bounded edit journal (pages reorder/delete/rotate, manual-coordinate note/highlight, named text/checkbox AcroForm edits, undo/redo, safe non-overwriting PDF export). No first-party license grant is asserted in its manifest.
- `apps/pdfstrike/` — first-party CLI re-exporting `pdfstrike-project` from the same workspace core. No first-party license grant is asserted in its manifest.
- `apps/pdfcraft/` — pure desktop GUI shell on `storytold/pdfcraft` `v0.23.1` with `legacy_import.rs` importing legacy `.pdfstrike` archives as editable PDF tabs (the old read-locked `project_ui.rs` panel with raw coordinate spinboxes was retired), branded with PDFStrike's geometric artwork (`assets/branding/`, `assets/app-icon/pdfstrike-geometric.*`), isolated settings/recovery/dictionary directories (`%APPDATA%\PDFStrike`, `%LOCALAPPDATA%\PDFStrike`), and disabled upstream auto-update checks. No first-party license grant is asserted in its manifest.

## Removed upstream automation and trademarks

Upstream `.github/workflows/*`, `AGENTS.md`, `CLAUDE.md`, `docs/brand/*` (ArtCraft trademarks), and `assets/app-icon/*` (PdfCraft icons) were deleted on the first commit of `upgrade/craft-20261225` so upstream CI, agent rules, and trademarks do not carry into PDFStrike.

## Redaction protections

The October 2026 redaction backports (`d695bc56545944fe9c7181901c61d0bf1c11c887` and `236ce9a064379854447fec59dcdeb61bcbea22bc`) are both ancestors of `storytold/pdfcraft` `ebbcabe3f90b9dc6a5dbd91cc90500eefda7ae72` and are included natively in `crates/redact`.

## Fixtures and exclusions

The packaged fixture PDFs and `native-compat.pdfstrike` under `fixtures/pdfstrike/` are self-authored synthetic test data. Prior verified screenshot provenance remains documented in `docs/SCREENSHOT_PROVENANCE.md` and `assets/screenshots/`. Excluded: local build/target caches, private projects, and machine-specific evidence.
