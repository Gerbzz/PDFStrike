//! PDFStrike's original geometric brand mark, drawn from `assets/branding/PDFStrike-geometric.svg`.

use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};

const MARK: &[u8] = include_bytes!("../../../assets/branding/PDFStrike-geometric.svg");

/// The square PDFStrike mark at `size`.
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let _ = Picture::svg("PDFStrike".to_string(), MARK).extent(size).show(ui);
}
