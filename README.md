<p align="center">
  <img src="assets/branding/PDFStrike-geometric.svg" alt="PDFStrike: a review band binds two offset pages" width="160" height="160">
</p>

<h1 align="center">PDFStrike</h1>

<p align="center">
  <a href="https://prowebdevsolutions.com"><picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/branding/PWDS-logo-orange.svg">
    <img src="assets/branding/PWDS-logo.png" alt="PWDS company logo" width="120">
  </picture></a>
</p>

<p align="center"><strong>Make focused changes while keeping the original PDF.</strong></p>

PDFStrike pairs an editable `.pdfstrike` project with a new PDF export. Reorder or rotate pages, add a note or highlight, fill supported text and checkbox fields, then revise with undo and redo.

## Unified workspace (`storytold/pdfcraft` v0.23.1)

This branch (`upgrade/craft-20261225`) consolidates PDFStrike onto `storytold/pdfcraft` **`ebbcabe3f90b9dc6a5dbd91cc90500eefda7ae72`** (`v0.23.1`, **+9,787 commits** ahead of the prior `b8ddf71e` snapshot):

- **`crates/pdfstrike-project`** — single `.pdfstrike` archive and edit-journal core (source retained immutably; safe non-overwriting PDF export).
- **`apps/pdfstrike`** — CLI built directly on `pdfstrike-project` (no duplicate `vendor/pdfcraft` core).
- **`apps/pdfcraft`** — pure native desktop app on `storytold/pdfcraft` `v0.23.1`, with PDFStrike geometric branding, isolated `%APPDATA%\PDFStrike` / `%LOCALAPPDATA%\PDFStrike` storage, disabled upstream auto-update checks, and `legacy_import.rs` to import legacy `.pdfstrike` project archives as fully editable PDF tabs (retiring the old read-locked `project_ui.rs` side panel and manual PDF-point coordinate spinboxes).
- Upstream `.github/workflows/*`, `AGENTS.md`, `CLAUDE.md`, `docs/brand/*`, and `assets/app-icon/*` were removed on the first commit of `upgrade/craft-20261225`.

## Build and test

Requires Rust `1.95+` (workspace uses edition `2024`).

```powershell
cargo check --workspace
cargo test -p pdfstrike-project -p pdfstrike
cargo build -p pdfcraft -p pdfstrike
```

See [SOURCE_SCOPE.md](SOURCE_SCOPE.md) for provenance, license boundaries, and redaction notes. Prior verified native screenshots are documented in [docs/SCREENSHOT_PROVENANCE.md](docs/SCREENSHOT_PROVENANCE.md).

## Current status and limits

This is a **Windows alpha source preview**; no installer is supplied. Project commands cover one-page move/delete/rotate, manual-coordinate note/highlight, named text/checkbox AcroForm fields, and Undo/Redo. The underlying PdfCraft shell exposes more tools; those edits are **not** persisted in `.pdfstrike` journals.

## PWDS brand artwork

The company mark in this masthead is the existing [official PWDS logo](https://github.com/Gerbzz/PWDS-Website/blob/main/public/prowebdevsolutions-logo.png), with the [official orange display asset](https://prowebdevsolutions.com/images/prowebdevsolutions-logo-orange.svg) for dark backgrounds. The app icon above it is original PDFStrike artwork.
