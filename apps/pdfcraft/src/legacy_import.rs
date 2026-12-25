//! Legacy `.pdfstrike` archive importer for the unified PDFStrike desktop app.
//!
//! Older PDFStrike previews locked `.pdfstrike` documents in Read mode behind a manual
//! coordinate side panel. On the `storytold/pdfcraft` v0.23.1 shell, opening a `.pdfstrike`
//! archive replays its bounded journal via [`pdfstrike_project::Project`] and opens the
//! resulting PDF bytes directly in the native editor tab so every modern edit, organize,
//! comment, form, redaction, and incremental-save tool works unobstructed.

use std::path::Path;

use pdfcraft_ui_egui::PdfCraftApp;
use pdfstrike_project::Project;

/// Opens a legacy `.pdfstrike` project archive as an editable document tab without altering
/// the archive file on disk.
pub fn open_legacy_project(app: &mut PdfCraftApp, ctx: &egui::Context, path: &Path) {
    let display = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let result = Project::open_project(path).and_then(|project| project.export_pdf());
    match result {
        Ok(bytes) => {
            if let Err(err) = app.open_bytes(ctx, &display, None, bytes) {
                app.notify(format!("Could not open legacy project {display}: {err}"));
            } else {
                app.notify(format!("Imported legacy project {display} as an editable PDF (original archive unchanged)."));
            }
        }
        Err(err) => app.notify(format!("Could not import legacy project {display}: {err}")),
    }
}
