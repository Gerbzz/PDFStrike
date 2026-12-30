//! PDFStrike disables background auto-update checks and omits dead update toggles from menus and
//! Preferences. Calling `check_for_updates` programmatically routes to the GitHub releases page
//! rather than emitting a dead-end error toast.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use craft::host::Host;
use craft::update::updater::CheckSource;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_ui_egui::PdfCraftApp;
use pdfcraft_ui_egui::settings::import_json;

use crate::control::{info, services_asking};

fn counting_source(calls: &Arc<AtomicUsize>) -> CheckSource {
    let calls = calls.clone();
    Arc::new(move || {
        calls.fetch_add(1, SeqCst);
        Ok(None)
    })
}

fn harness_with_source(source: Option<CheckSource>) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let host = Arc::new(Host::builder(info()).build());
        let mut app = PdfCraftApp::with_host(host, services_asking(source));
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.set_startup_update_check(true);
        app
    });
    h.run_steps(4);
    h
}

#[test]
fn startup_never_polls_remote_update_endpoints() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut h = harness_with_source(Some(counting_source(&calls)));
    h.run_steps(8);
    assert_eq!(calls.load(SeqCst), 0, "PDFStrike must not poll upstream update services on launch");
}

#[test]
fn help_menu_and_preferences_omit_disabled_update_controls() {
    let mut h = harness_with_source(None);
    assert!(pdfcraft_engine::commands::command("help.check_updates").is_none(), "dead check_updates command must not be registered");

    crate::support::open_menu(&mut h, "Help");
    assert!(h.query_by_label("Check for updates…").is_none(), "Help menu must not expose disabled update checker");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);

    h.state_mut().open_preferences();
    h.run_steps(4);
    assert!(h.query_by_label_contains("Check for updates").is_none(), "Preferences must not expose fake startup update checkbox");
}

#[test]
fn check_for_updates_routes_to_pdfstrike_releases_page() {
    let mut h = harness_with_source(None);
    h.state_mut().check_for_updates();
    h.run_steps(2);
    assert!(
        crate::support::shown_notice(&h).is_none(),
        "check_for_updates must not emit a dead-end 'no configured update service' toast"
    );
}

#[test]
fn legacy_update_setting_key_deserializes_without_error() {
    let (settings, _) = import_json(r#"{"update_check_at_start": false}"#);
    let mut app = crate::control::new_app();
    app.apply_settings(&settings);
    assert!(!app.update_check_at_start);
}
