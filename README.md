<p align="center">
  <a href="https://gerbzz.github.io/PDFStrike/"><strong>PDFStrike website</strong></a>
  &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/PDFStrike/releases/latest">Windows download</a>
  &nbsp; · &nbsp; <a href="https://gerbzz.github.io/PDFStrike/#ch-timeline">Gallery</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/PDFStrike/"><img src="assets/branding/PDFStrike.png" alt="Approved PDFStrike PWDS Strike v2 logo" width="144" height="144" /></a>
</p>

<h1 align="center">PDFStrike</h1>

<p align="center">
  <a href="https://prowebdevsolutions.com"><picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/branding/PWDS-logo-orange.svg">
    <img src="assets/branding/PWDS-logo.png" alt="PWDS company logo" width="120">
  </picture></a>
</p>

<p align="center">
  <strong>Make focused PDF changes while keeping the original file intact.</strong>
</p>

<p align="center">
  Native Rust &amp; egui &nbsp; · &nbsp; Windows x64 &nbsp; · &nbsp; <a href="SOURCE_SCOPE.md">Source scope &amp; licenses</a> &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/PDFStrike/actions/workflows/release-windows.yml">Windows builds</a> &nbsp; · &nbsp; <a href="SECURITY.md">Security</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/PDFStrike/"><img src="docs/assets/pdfstrike-workspace.png" width="100%" alt="PDFStrike desktop workspace showing an open project packet with the original PDF retained" /></a>
</p>

<p align="center">
  <img src="docs/assets/pdfstrike-overview.svg" alt="Keep original, Edit and annotate, Export cleanly." width="100%" />
</p>

PDFStrike pairs a native Rust desktop PDF workbench (`pdfcraft.exe`) with immutable `.pdfstrike` project archives and edit journals (`pdfstrike.exe`) plus a headless PDF engine and opt-in MCP CLI (`pdfcraft-cli.exe`). Reorder or rotate pages, add review notes and highlights, fill supported AcroForm fields, audit redactions, and export clean PDFs without overwriting your source file.

## Quick start

1. Download the [latest Windows x64 ZIP](https://github.com/Gerbzz/PDFStrike/releases/latest) (`PDFStrike-windows-x64.zip`) and verify its digest against `SHA256SUMS.txt` or `build-manifest.json`.
2. Extract the archive and open **`pdfcraft.exe`** for the native desktop editor, or run **`pdfstrike.exe`** and **`pdfcraft-cli.exe`** from PowerShell.
3. Open any standalone PDF directly, or open a `.pdfstrike` archive via **File > Open**, drag-and-drop, or CLI arguments — PDFStrike replays its edit journal asynchronously off the UI thread into an editable PDF tab while leaving the archive untouched on disk.
4. Settings, crash recovery, and logs stay isolated in `%APPDATA%\PDFStrike` and `%LOCALAPPDATA%\PDFStrike` (or in `PDFStrikeData` beside the executable when a `portable.txt` / `PDFStrike.portable` marker is present), with upstream auto-update checks disabled.

```powershell
# Verify your Windows release archive
Get-FileHash .\PDFStrike-windows-x64.zip -Algorithm SHA256

# Create a non-destructive .pdfstrike project archive and export a clean PDF
.\pdfstrike.exe new source.pdf review.pdfstrike
.\pdfstrike.exe rotate review.pdfstrike 1 90
.\pdfstrike.exe note review.pdfstrike 1 72 620 "Confirm packet order before export."
.\pdfstrike.exe export review.pdfstrike exported.pdf
```

## Workspace gallery

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/pdfstrike-review-note.png"><img src="docs/assets/pdfstrike-review-note.png" width="100%" alt="PDFStrike Comments panel with a saved review note and yellow page marker" /></a>
      <br/><strong>Review notes &amp; highlights</strong><br/>
      Place PDF-point notes and highlight rectangles in a bounded undo/redo journal, or annotate directly in the desktop editor.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/pdfstrike-forms-filled.png"><img src="docs/assets/pdfstrike-forms-filled.png" width="100%" alt="PDFStrike Forms view showing populated text and checkbox AcroForm fields" /></a>
      <br/><strong>AcroForm text &amp; checkbox fields</strong><br/>
      Inspect interactive fields, highlight fillable regions, and update named text and checkbox fields with live preview.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/pdfstrike-window-overview.png"><img src="docs/assets/pdfstrike-window-overview.png" width="100%" alt="Native Windows PDFStrike window showing the geometric titlebar icon and project panel" /></a>
      <br/><strong>Native Windows desktop shell</strong><br/>
      Pure Rust/egui window with Direct3D 12 wgpu rendering, automatic OpenGL fallback, and embedded PDFStrike geometric icons.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/pdfstrike-window-fields.png"><img src="docs/assets/pdfstrike-window-fields.png" width="100%" alt="Standalone PDF in PDFStrike showing the interactive Fields panel" /></a>
      <br/><strong>Headless automation &amp; redaction audits</strong><br/>
      Use <code>pdfcraft-cli.exe</code> to render, split, combine, OCR, optimize, audit faux redactions, or run opt-in sandboxed stdio MCP sessions.
    </td>
  </tr>
</table>

Verified native screenshot provenance and SHA-256 manifests are documented in [docs/SCREENSHOT_PROVENANCE.md](docs/SCREENSHOT_PROVENANCE.md).

## Development

<details>
<summary><strong>Workspace guide</strong> · Unified Rust 2024 workspace on <code>storytold/pdfcraft</code> v0.23.1</summary>

This workspace consolidates PDFStrike onto pinned `storytold/pdfcraft` **`ebbcabe3f90b9dc6a5dbd91cc90500eefda7ae72`** (`v0.23.1`, **+9,787 commits** ahead of the prior `b8ddf71e` snapshot):

| Package | What it does |
| --- | --- |
| [`apps/pdfcraft`](apps/pdfcraft) | Pure native desktop app (`pdfcraft.exe`) on `storytold/pdfcraft` `v0.23.1` with PDFStrike geometric branding, isolated `%APPDATA%\PDFStrike` / `%LOCALAPPDATA%\PDFStrike` storage, disabled upstream auto-update checks, and `legacy_import.rs` to import `.pdfstrike` project archives as editable PDF tabs. |
| [`apps/pdfstrike`](apps/pdfstrike) | First-party CLI (`pdfstrike.exe`) built directly on `pdfstrike-project` for creating, editing, undoing/redoing, and safely exporting `.pdfstrike` project archives. |
| [`apps/pdfcraft-cli`](apps/pdfcraft-cli) | Headless PDF engine CLI (`pdfcraft-cli.exe`) supporting `info`, `render`, `text`, `edit`, `combine`, `extract`, `split`, `check`, `audit`, `batch`, `run`, `ui`, and opt-in `mcp`. |
| [`crates/pdfstrike-project`](crates/pdfstrike-project) | Single `.pdfstrike` archive and bounded edit-journal core (source PDF retained immutably; safe non-overwriting PDF export). |
| [`crates/*`](crates) | Pure-Rust PDF engine crates (`cos`, `filters`, `crypt`, `fonts`, `content`, `render`, `annot`, `forms`, `xfa`, `edit`, `organize`, `redact`, `audit`, `sign`, `preflight`, `optimize`, `a11y`, `ocr`, `export`, `print`, `engine`, `ui-egui`, `automation`). |

Upstream `.github/workflows/*`, `AGENTS.md`, `CLAUDE.md`, `docs/brand/*`, and `assets/app-icon/*` were removed on the initial consolidation commit so upstream CI, agent rules, and trademarks do not carry into PDFStrike.

</details>

<details>
<summary><strong>Build and verify on Windows</strong> · Requires Rust 1.95+ (edition 2024)</summary>

Run these commands in PowerShell from the repository root:

```powershell
cargo check --workspace
cargo test -p pdfstrike-project -p pdfstrike
$env:PDFSTRIKE_REQUIRE_WINRES = "1"
$env:PDFCRAFT_REQUIRE_WINRES = "1"
cargo build --release --locked -p pdfcraft -p pdfstrike -p pdfcraft-cli
py -3 scripts/verify_branding.py --root . --exe target\release\pdfcraft.exe
```

</details>

## Provenance, limits & attribution

- **Project journal scope**: `.pdfstrike` project commands cover page move/delete/rotate, manual-coordinate note/highlight annotations, named text/checkbox AcroForm fields, Undo/Redo, and non-overwriting PDF export. Direct edits made inside the broader PDFStrike editor shell save to standard PDF files rather than `.pdfstrike` journals.
- **Upstream attribution & licenses**: Upstream `storytold/pdfcraft` donor crates retain their `MIT OR Apache-2.0` licensing ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE), [ATTRIBUTION.md](ATTRIBUTION.md)). See [SOURCE_SCOPE.md](SOURCE_SCOPE.md) for provenance, first-party manifest boundaries, and redaction backport notes, and [PROJECT.md](PROJECT.md) for architecture and Windows release details.
- **PWDS brand artwork**: The company mark in this masthead is the existing [official PWDS logo](https://github.com/Gerbzz/PWDS-Website/blob/main/public/prowebdevsolutions-logo.png), with the [official orange display asset](https://prowebdevsolutions.com/images/prowebdevsolutions-logo-orange.svg) for dark backgrounds. The app icon above it is original PDFStrike artwork.
