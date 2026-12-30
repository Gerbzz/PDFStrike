//! PDFStrike's signature Spotify Matte Neutral Dark + PWDS Strike Orange theme, plus crisp Light.
//!
//! Pure neutral dark grays (`R == G == B`: `#000000`, `#121212`, `#181818`, `#242424`, `#282828`,
//! `#2A2A2A`, `#333333`) with PWDS Strike Orange (`#F97316` / `#FB923C` / `#EA580C`) accents and
//! pure `#000000` ink on filled orange primary buttons (7.48:1 WCAG AAA contrast).

use std::sync::{Arc, OnceLock};

use craft::theme::{ThemeDef, ThemeId};
use craft::theme_store::{Op, SuiteClient};

/// Stable theme identifier registered in the in-memory suite library.
pub const THEME_ID: &str = "pdfstrike.strike";

/// `craft-design-theme` v1 definition for PDFStrike (Dark + Light variants).
pub const THEME_JSON: &str = r##"{
  "schema": "craft-design-theme",
  "schema_version": 1,
  "id": "pdfstrike.strike",
  "name": "PDFStrike",
  "version": 1,
  "variants": "both",
  "contrast_intent": "standard",
  "seeds": {
    "accent": "#f97316",
    "neutral": "#181818",
    "status": {
      "bad": "#ef4444",
      "good": "#22c55e",
      "info": "#f97316",
      "warn": "#f59e0b"
    }
  },
  "shape": null,
  "light": {
    "seeds": {
      "accent": "#c2410c",
      "neutral": "#f5f5f5",
      "status": {
        "bad": "#dc2626",
        "good": "#16a34a",
        "info": "#c2410c",
        "warn": "#d97706"
      }
    },
    "accent.border": "#ea580c",
    "accent.hover": "#9a3412",
    "accent.on_soft": "#9a3412",
    "accent.pressed": "#7c2d12",
    "accent.soft": "#fff0e5",
    "accent.solid": "#c2410c",
    "accent.strong": "#c2410c",
    "accent.strong_hover": "#9a3412",
    "accent.strong_pressed": "#7c2d12",
    "accent.text": "#c2410c",
    "line.border": "#d4d4d4",
    "line.control_edge": "#c4c4c4",
    "line.divider": "#e5e5e5",
    "line.focus": "#c2410c",
    "state.hover": "#efefef",
    "state.pressed": "#e5e5e5",
    "state.selected": "#fff0e5",
    "state.selected_hover": "#ffe2cc",
    "status.info.bg": "#fff5ed",
    "status.info.border": "#fed7aa",
    "status.info.fg": "#9a3412",
    "status.info.on_neutral": "#9a3412",
    "status.info.solid": "#c2410c",
    "status.info.solid_hover": "#9a3412",
    "status.info.solid_pressed": "#7c2d12",
    "surface.background": "#ebebeb",
    "surface.canvas": "#f5f5f5",
    "surface.chrome": "#ffffff",
    "surface.control": "#f2f2f2",
    "surface.page": "#f5f5f5",
    "surface.panel": "#ffffff",
    "surface.raised": "#ffffff",
    "surface.sunken": "#fafafa",
    "text.disabled": "#767676",
    "text.faint": "#666666",
    "text.muted": "#525252",
    "text.normal": "#141414",
    "text.on_accent": "#ffffff",
    "text.on_selected": "#141414",
    "text.on_strong": "#ffffff"
  },
  "dark": {
    "accent.border": "#f97316",
    "accent.hover": "#fb923c",
    "accent.on_soft": "#fb923c",
    "accent.pressed": "#ea580c",
    "accent.soft": "#3c2718",
    "accent.solid": "#f97316",
    "accent.strong": "#f97316",
    "accent.strong_hover": "#fb923c",
    "accent.strong_pressed": "#ea580c",
    "accent.text": "#fb923c",
    "line.border": "#333333",
    "line.control_edge": "#333333",
    "line.divider": "#2a2a2a",
    "line.focus": "#f97316",
    "state.hover": "#242424",
    "state.pressed": "#282828",
    "state.selected": "#382416",
    "state.selected_hover": "#462d1b",
    "status.bad.bg": "#2b1517",
    "status.bad.border": "#6b2326",
    "status.bad.fg": "#f87171",
    "status.bad.on_neutral": "#f87171",
    "status.bad.solid": "#f87171",
    "status.bad.solid_hover": "#fca5a5",
    "status.bad.solid_pressed": "#ef4444",
    "status.good.bg": "#13261a",
    "status.good.border": "#1e5631",
    "status.good.fg": "#4ade80",
    "status.good.on_neutral": "#4ade80",
    "status.good.solid": "#22c55e",
    "status.good.solid_hover": "#4ade80",
    "status.good.solid_pressed": "#16a34a",
    "status.info.bg": "#242424",
    "status.info.border": "#333333",
    "status.info.fg": "#fb923c",
    "status.info.on_neutral": "#fb923c",
    "status.info.solid": "#f97316",
    "status.info.solid_hover": "#fb923c",
    "status.info.solid_pressed": "#ea580c",
    "status.warn.bg": "#2a2112",
    "status.warn.border": "#664d19",
    "status.warn.fg": "#fbbf24",
    "status.warn.on_neutral": "#fbbf24",
    "status.warn.solid": "#f59e0b",
    "status.warn.solid_hover": "#fbbf24",
    "status.warn.solid_pressed": "#d97706",
    "surface.background": "#000000",
    "surface.canvas": "#121212",
    "surface.chrome": "#181818",
    "surface.control": "#242424",
    "surface.lane": "#181818",
    "surface.page": "#121212",
    "surface.panel": "#181818",
    "surface.raised": "#242424",
    "surface.sunken": "#121212",
    "text.disabled": "#727272",
    "text.faint": "#949494",
    "text.muted": "#b3b3b3",
    "text.normal": "#ffffff",
    "text.on_accent": "#000000",
    "text.on_selected": "#ffffff",
    "text.on_status": "#000000",
    "text.on_strong": "#000000"
  }
}"##;

/// Parsed [`ThemeId`] for PDFStrike's default theme.
pub fn theme_id() -> Option<ThemeId> {
    ThemeId::parse(THEME_ID).ok()
}

/// Cached [`ThemeDef`] parsed once from [`THEME_JSON`].
pub fn theme_def() -> Option<Arc<ThemeDef>> {
    static DEF: OnceLock<Option<Arc<ThemeDef>>> = OnceLock::new();
    DEF.get_or_init(|| craft::theme::format::parse(THEME_JSON.as_bytes()).ok().map(|file| Arc::new(file.theme))).clone()
}

/// In-memory theme suite pre-populated with PDFStrike's Spotify Dark + Strike Orange theme.
pub fn default_suite() -> SuiteClient {
    let mut suite = SuiteClient::memory();
    suite.watch().request(Op::Import { bytes: Arc::from(THEME_JSON.as_bytes()), as_copy: false });
    suite.sync();
    suite
}

#[cfg(test)]
mod tests {
    use super::*;
    use craft::theme::{Appearance, Contrast, Mode, Rgba, Size, TextSize, resolve};

    fn is_pure_neutral(c: Rgba) -> bool {
        c.0[0] == c.0[1] && c.0[1] == c.0[2]
    }

    #[test]
    fn strike_theme_parses_and_passes_contrast_in_both_modes() {
        let file = craft::theme::format::parse(THEME_JSON.as_bytes()).expect("valid craft-design-theme JSON");
        assert_eq!(file.theme.id.as_str(), THEME_ID);

        for mode in [Mode::Dark, Mode::Light] {
            let appearance = Appearance { mode, contrast: Contrast::Standard, size: Size::Comfortable, text_size: TextSize::Small, reduced_motion: false };
            let resolved = resolve(&file.theme, appearance, None);
            assert!(resolved.warnings.is_empty(), "contrast warnings in {mode:?}: {:?}", resolved.warnings);
        }
    }

    #[test]
    fn dark_theme_uses_pure_spotify_neutral_surfaces_and_strike_orange_accents() {
        let def = theme_def().expect("theme parses");
        let resolved = resolve(
            &def,
            Appearance { mode: Mode::Dark, contrast: Contrast::Standard, size: Size::Comfortable, text_size: TextSize::Small, reduced_motion: false },
            None,
        );
        let c = &resolved.tokens.color;

        // Exact Spotify neutral dark palette (R == G == B, zero blue/navy/purple cast).
        assert_eq!(c.surface.background, Rgba::rgb(0x00, 0x00, 0x00));
        assert_eq!(c.surface.canvas, Rgba::rgb(0x12, 0x12, 0x12));
        assert_eq!(c.surface.page, Rgba::rgb(0x12, 0x12, 0x12));
        assert_eq!(c.surface.panel, Rgba::rgb(0x18, 0x18, 0x18));
        assert_eq!(c.surface.chrome, Rgba::rgb(0x18, 0x18, 0x18));
        assert_eq!(c.surface.raised, Rgba::rgb(0x24, 0x24, 0x24));
        assert_eq!(c.surface.control, Rgba::rgb(0x24, 0x24, 0x24));
        assert_eq!(c.state.hover, Rgba::rgb(0x24, 0x24, 0x24));
        assert_eq!(c.state.pressed, Rgba::rgb(0x28, 0x28, 0x28));
        assert_eq!(c.line.divider, Rgba::rgb(0x2A, 0x2A, 0x2A));
        assert_eq!(c.line.border, Rgba::rgb(0x33, 0x33, 0x33));
        for neutral in [
            c.surface.background,
            c.surface.canvas,
            c.surface.page,
            c.surface.panel,
            c.surface.chrome,
            c.surface.raised,
            c.surface.sunken,
            c.surface.control,
            c.state.hover,
            c.state.pressed,
            c.line.divider,
            c.line.border,
            c.text.normal,
            c.text.muted,
            c.text.faint,
            c.text.disabled,
        ] {
            assert!(is_pure_neutral(neutral), "expected pure neutral R==G==B, got {neutral:?}");
        }

        // Exact PWDS Strike Orange primary accents + pure black text on orange fills.
        assert_eq!(c.accent.solid, Rgba::rgb(0xF9, 0x73, 0x16));
        assert_eq!(c.accent.strong, Rgba::rgb(0xF9, 0x73, 0x16));
        assert_eq!(c.accent.hover, Rgba::rgb(0xFB, 0x92, 0x3C));
        assert_eq!(c.accent.strong_hover, Rgba::rgb(0xFB, 0x92, 0x3C));
        assert_eq!(c.accent.pressed, Rgba::rgb(0xEA, 0x58, 0x0C));
        assert_eq!(c.accent.strong_pressed, Rgba::rgb(0xEA, 0x58, 0x0C));
        assert_eq!(c.text.on_strong, Rgba::rgb(0x00, 0x00, 0x00));
        assert_eq!(c.text.on_accent, Rgba::rgb(0x00, 0x00, 0x00));
    }

    #[test]
    fn default_suite_registers_pdfstrike_theme() {
        let suite = default_suite();
        let id = theme_id().expect("theme id");
        assert!(suite.in_library(&id), "PDFStrike theme should be listed in Preferences > Appearance");
        assert!(suite.preview(&id).is_some(), "PDFStrike theme should resolve a preview");
    }
}
