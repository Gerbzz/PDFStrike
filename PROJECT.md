# PDFStrike

PDFStrike is a local-first PDF workbench in the PWDS Strike Suite. It pairs a native Rust/egui desktop PDF editor (`apps/pdfcraft`) with an immutable `.pdfstrike` project archive and edit-journal CLI (`apps/pdfstrike` + `crates/pdfstrike-project`) and an automation/MCP engine CLI (`apps/pdfcraft-cli`).

## Architecture

PDFStrike is organized as a single Rust 2024 Cargo workspace (`resolver = "3"`, MSRV `1.95`):

- **`apps/pdfcraft`** (`pdfcraft.exe`): Native desktop GUI application using `eframe` / `egui` (`wgpu` Direct3D 12 with OpenGL fallback on Windows). Includes `legacy_import.rs` to replay `.pdfstrike` archives into editable PDF tabs without modifying the source archive on disk.
- **`apps/pdfstrike`** (`pdfstrike.exe`): First-party command-line tool for creating, editing, undoing/redoing, and safely exporting `.pdfstrike` project archives.
- **`apps/pdfcraft-cli`** (`pdfcraft-cli.exe`): Headless PDF inspection, rendering, redaction audit, batch processing, UI control, and opt-in MCP stdio server.
- **`crates/pdfstrike-project`**: Core `.pdfstrike` archive format and bounded edit journal (page reorder/delete/rotate, review notes, highlights, named text/checkbox AcroForm fields, undo/redo, non-overwriting PDF export).
- **`crates/*`**: Core PDF engine crates (`cos`, `crypt`, `filters`, `fonts`, `content`, `render`, `annot`, `forms`, `xfa`, `edit`, `organize`, `redact`, `sign`, `preflight`, `optimize`, `a11y`, `ocr`, `export`, `print`, `engine`, `ui-egui`, `automation`).

## Upstream Baseline & Provenance

- **Upstream donor**: [`storytold/pdfcraft`](https://github.com/storytold/pdfcraft) `v0.23.1` pinned at commit `ebbcabe3f90b9dc6a5dbd91cc90500eefda7ae72`.
- **Licensing & attribution**: Upstream donor crates retain their `MIT OR Apache-2.0` licensing, `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ATTRIBUTION.md`, and `ATTRIBUTION.toml`. First-party PDFStrike manifests (`apps/pdfcraft`, `apps/pdfstrike`, `crates/pdfstrike-project`) and provenance boundaries are documented in [`SOURCE_SCOPE.md`](SOURCE_SCOPE.md).

## Strike Branding & Customizations

- **Visual identity**: Original PDFStrike geometric artwork (`assets/branding/PDFStrike-geometric.svg`, `assets/app-icon/pdfstrike-geometric.ico` embedded in Windows resources via `apps/pdfcraft/build.rs`) and PWDS display mark in the About dialog.
- **Isolated local data**: Settings, recovery snapshots, OCR user dictionaries, clipboard image caches, and single-instance sockets are isolated under `%APPDATA%\PDFStrike` and `%LOCALAPPDATA%\PDFStrike` on Windows (or `PDFStrikeData` beside the executable when a `portable.txt` / `PDFStrike.portable` marker is present), keeping PDFStrike completely separate from upstream PdfCraft profiles.
- **Offline & privacy posture**: Upstream auto-update network checks and ArtCraft community prompts/links are disabled; Help/About links point to `Gerbzz/PDFStrike` and PWDS.
- **Launcher integration**: Root [`strike-app.json`](strike-app.json) declares canonical metadata (`id`, `repo`, `lane`, `binary_name`, `portable_zip_pattern`, `appdata_dir`, `release_workflow`) for PWDS Strike Launcher discovery and packaging.

## Build & Validation

Requires Rust `1.95+` (edition `2024`).

```powershell
# Workspace metadata check
cargo metadata --no-deps

# Build desktop GUI and CLIs
cargo build --release --locked -p pdfcraft -p pdfstrike -p pdfcraft-cli

# Run first-party project & CLI tests
cargo test -p pdfstrike-project -p pdfstrike
```

## Windows Release Workflow

[`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml) runs on `windows-latest` for manual `workflow_dispatch` runs and `v*` tag pushes:

1. Compiles `pdfcraft.exe`, `pdfstrike.exe`, and `pdfcraft-cli.exe` for `x86_64-pc-windows-msvc` with `PDFSTRIKE_REQUIRE_WINRES=1` and `PDFCRAFT_REQUIRE_WINRES=1` to guarantee embedded icons and `VERSIONINFO` metadata.
2. Verifies PE headers and CLI `--help` / `--version` smoke checks.
3. Packages `PDFStrike-windows-x64.zip` along with `build-manifest.json` (version, commit, binary roles, sizes, and SHA-256 checksums) and `SHA256SUMS.txt`.
4. Uploads the workflow artifact and, on `v*` tags, publishes a GitHub Release on `Gerbzz/PDFStrike`.
