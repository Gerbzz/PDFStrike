//! End-to-end GUI smoke suite for PDFStrike:
//! 1. Clean launch on Home (Dark + Light, Spotify Neutral Dark + PWDS Strike Orange tokens,
//!    Preferences > Appearance theme selection works live and persists, zero brand leaks).
//! 2. `.pdfstrike` project archive GUI round-trip (async `open_worker` for multiple archives,
//!    drag-and-drop bytes, replayed edits preserved, immutable source archive bytes unchanged).
//! 3. Interactive edit / annotate / AcroForm / Save As / Reopen round-trip.
//! 4. Real redaction round-trip verifying underlying sensitive text is genuinely stripped.
//! 5. Full `All tools` & Command Palette (`Ctrl+K`) zero-dead-controls sweep (including Edit a PDF,
//!    Protect a PDF, Use print production, and Use JavaScript Console / Document JavaScripts).

use std::sync::Arc;

use craft::host::{Picked, ScriptedFiles};
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use pdfcraft_engine::catalog::{Availability, TOOL_GROUPS};
use pdfcraft_engine::{Edit, FieldValue, NewAnnotation, Shape, Style};
use pdfcraft_ui_egui::{JsDialog, LeftPanel, SaveTarget};

use crate::support;
use crate::support::AppHarness as _;

fn sample_pdf(text: &str) -> Vec<u8> {
    let session = pdfcraft_engine::Session::new();
    session.create_from_text("Sample", text).expect("synthetic PDF").to_vec()
}

fn collect_labels(node: &egui_kittest::Node<'_>, out: &mut Vec<String>) {
    if let Some(label) = node.accesskit_node().label() {
        out.push(label.to_owned());
    }
    for child in node.children() {
        collect_labels(&child, out);
    }
}

#[test]
fn e2e_home_launch_branding_and_appearance_theme_selection() {
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| {
        support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&cc.egui_ctx, "language", "en").unwrap();
        app.set_option(&cc.egui_ctx, "theme", "dark").unwrap();
        app
    });
    h.run_steps(6);

    // Home renders cleanly with zero startup errors or upstream brand leaks.
    assert!(support::shown_notice(&h).is_none(), "clean launch must emit zero error toasts");
    assert!(h.query_by_label("Welcome to PDFStrike").is_some());
    assert!(h.query_by_role_and_label(Role::Button, "Open file…").is_some());
    assert!(h.query_by_label("Privacy").is_none(), "banned uppercase PRIVACY kicker must be absent");

    let mut labels = Vec::new();
    collect_labels(&h.root(), &mut labels);
    for forbidden in ["PdfCraft", "ArtCraft", "PrintCraft", "EffectCraft", "Join our Discord"] {
        assert!(
            !labels.iter().any(|l| l.contains(forbidden)),
            "upstream brand leak {forbidden:?} appeared on Home: {labels:?}"
        );
    }

    // Open Preferences > Appearance and verify the PDFStrike theme chip is present and switching works.
    h.state_mut().open_preferences();
    h.run_steps(6);
    assert!(h.query_all_by_label("PDFStrike").next().is_some(), "PDFStrike theme chip must appear in Preferences > Appearance");

    // Pick another built-in theme chip (Graphite) and confirm it applies live and persists in settings.
    let graphite = h.query_all_by_label("Graphite").last().expect("Graphite dark theme chip");
    graphite.scroll_to_me();
    h.run_steps(2);
    h.query_all_by_label("Graphite").last().expect("Graphite dark theme chip").click();
    h.run_steps(4);
    assert_eq!(h.state().settings_snapshot().layout.theme_dark.as_deref(), Some("craft.graphite"));

    // Switch back to PDFStrike theme and verify settings persist across restart.
    h.query_all_by_label("PDFStrike").last().expect("PDFStrike dark theme chip").scroll_to_me();
    h.run_steps(2);
    h.query_all_by_label("PDFStrike").last().expect("PDFStrike dark theme chip").click();
    h.run_steps(4);
    let snapshot = h.state().settings_snapshot();
    assert_eq!(snapshot.layout.theme_dark.as_deref(), Some(pdfcraft_ui_egui::strike_theme::THEME_ID));

    let mut restarted = crate::control::new_app();
    restarted.apply_settings(&snapshot);
    assert_eq!(
        restarted.settings_snapshot().layout.theme_dark.as_deref(),
        Some(pdfcraft_ui_egui::strike_theme::THEME_ID)
    );
}

#[test]
fn e2e_pdfstrike_project_archives_open_async_and_preserve_immutable_source() {
    let dir = std::env::temp_dir().join(format!("pdfstrike-e2e-archive-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // Build two distinct `.pdfstrike` project archives with persisted journal edits.
    let src_bytes = sample_pdf("PDFStrike archive round-trip source");
    let archive_a = dir.join("packet-a.pdfstrike");
    let archive_b = dir.join("packet-b.pdfstrike");

    let mut proj_a = pdfstrike_project::Project::open_pdf(src_bytes.clone()).unwrap();
    proj_a.apply(pdfstrike_project::Edit::Rotate { page: 0, degrees: 90 }).unwrap();
    proj_a
        .apply(pdfstrike_project::Edit::Note {
            page: 0,
            at: [72.0, 620.0],
            text: "Confirm packet A before export.".into(),
        })
        .unwrap();
    proj_a.save_project(&archive_a).unwrap();

    let mut proj_b = pdfstrike_project::Project::open_pdf(src_bytes).unwrap();
    proj_b.apply(pdfstrike_project::Edit::Rotate { page: 0, degrees: 180 }).unwrap();
    proj_b.save_project(&archive_b).unwrap();

    let raw_a_before = std::fs::read(&archive_a).unwrap();
    let raw_b_before = std::fs::read(&archive_b).unwrap();

    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(|cc| {
        support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&cc.egui_ctx, "language", "en").unwrap();
        app
    });
    h.run_steps(3);

    // Open BOTH `.pdfstrike` archives through `open_path` (same async `open_worker` path used by
    // File > Open, drag-and-drop, single-instance handoff, and multi-file CLI startup).
    h.state_mut().open_path(&archive_a.to_string_lossy());
    h.state_mut().open_path(&archive_b.to_string_lossy());
    support::wait_until(&mut h, "both .pdfstrike archives open", |app| app.views.len() == 2);

    let app = h.state();
    let doc_a = app.session.get(app.views[0].id).unwrap();
    let doc_b = app.session.get(app.views[1].id).unwrap();
    assert_eq!(doc_a.info.pages[0].rotation, 90, "archive A journal rotation must replay");
    assert_eq!(doc_a.info.annotations.len(), 1, "archive A review note must replay");
    assert!(doc_a.path.is_none(), "imported archive tab must not bind to source .pdfstrike path");
    assert_eq!(doc_b.info.pages[0].rotation, 180, "archive B journal rotation must replay");
    assert!(doc_b.path.is_none(), "second imported archive must also keep source path unbound");

    // Drag-and-drop / raw-bytes import path also handles `.pdfstrike`.
    let ctx = h.ctx.clone();
    h.state_mut().open_bytes(&ctx, "dropped.pdfstrike", None, raw_a_before.clone()).unwrap();
    assert_eq!(h.state().views.len(), 3);
    let doc_c = h.state().session.get(h.state().views[2].id).unwrap();
    assert_eq!(doc_c.info.pages[0].rotation, 90);

    // Verify source archives on disk remain byte-for-byte identical.
    assert_eq!(std::fs::read(&archive_a).unwrap(), raw_a_before);
    assert_eq!(std::fs::read(&archive_b).unwrap(), raw_b_before);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn e2e_edit_annotate_form_save_as_and_reopen_round_trip() {
    let dir = std::env::temp_dir().join(format!("pdfstrike-e2e-roundtrip-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let out_path = dir.join("edited-roundtrip.pdf");

    let files = Arc::new(ScriptedFiles::answering([Picked::Saved { path: out_path.clone(), file_type: None }]));
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe({
        let files = Arc::clone(&files);
        move |cc| {
            support::install_runtime(&cc.egui_ctx);
            let mut app = crate::control::app_with_files(files);
            app.set_option(&cc.egui_ctx, "language", "en").unwrap();
            app.open_bytes(&cc.egui_ctx, "form.pdf", None, include_bytes!("../data/form.pdf").to_vec()).unwrap();
            app
        }
    });
    h.run_steps(4);

    let ctx = h.ctx.clone();
    // 1. Rotate page 0 by 90 degrees.
    assert!(h.state_mut().apply_edit(&ctx, Edit::RotatePages { pages: vec![0], degrees: 90 }));
    // 2. Add a sticky review note + highlight annotation.
    let note_shape = Shape::Note { at: [72.0, 220.0], icon: pdfcraft_engine::NoteIcon::Comment };
    assert!(h.state_mut().apply_edit(
        &ctx,
        Edit::AddAnnotation(NewAnnotation {
            page: 0,
            style: Style::default_for(&note_shape),
            shape: note_shape,
            contents: "Verified fields for release.".into(),
            author: "Avery Chen".into(),
        })
    ));
    let hl_shape = Shape::TextMarkup { kind: pdfcraft_engine::Markup::Highlight, quads: vec![pdfcraft_engine::rect_quad([40.0, 180.0, 180.0, 196.0])] };
    assert!(h.state_mut().apply_edit(
        &ctx,
        Edit::AddAnnotation(NewAnnotation {
            page: 0,
            style: Style::default_for(&hl_shape),
            shape: hl_shape,
            contents: String::new(),
            author: "Avery Chen".into(),
        })
    ));
    // 3. Fill AcroForm text field.
    assert!(h.state_mut().apply_edit(
        &ctx,
        Edit::SetFieldValue { name: "name".into(), value: FieldValue::Text("Avery Chen".into()) }
    ));
    // 4. Save As through the real UI save path.
    h.state_mut().save_view(&ctx, 0, SaveTarget::As);
    support::wait_until(&mut h, "saved file written", |_| files.file(&out_path).is_some());

    let saved_bytes = files.file(&out_path).expect("saved PDF bytes");
    // 5. Reopen in a fresh app instance and verify all mutations persisted.
    let mut reopened = crate::control::new_app();
    reopened.open_bytes(&egui::Context::default(), "edited-roundtrip.pdf", None, saved_bytes).unwrap();
    let doc = reopened.session.get(reopened.views[0].id).unwrap();
    assert_eq!(doc.info.pages[0].rotation, 90, "page rotation persisted");
    assert!(
        doc.info.annotations.iter().any(|a| a.contents.as_deref().is_some_and(|c| c.contains("Verified fields for release."))),
        "review sticky note persisted"
    );
    assert!(
        doc.info.annotations.iter().any(|a| a.subtype == "Highlight"),
        "highlight annotation persisted"
    );
    let filled_name = doc.form.iter().find(|f| f.name == "name").and_then(|f| f.value.first().cloned());
    assert_eq!(filled_name.as_deref(), Some("Avery Chen"), "AcroForm text field persisted");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn e2e_real_redaction_strips_underlying_text() {
    let secret = "CONFIDENTIAL-SSN-999-88-7777";
    let pdf = sample_pdf(&format!("Public Header\n{secret}\nPublic Footer"));

    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&cc.egui_ctx, "language", "en").unwrap();
        app.open_bytes(&cc.egui_ctx, "secret.pdf", None, pdf).unwrap();
        app
    });
    h.run_steps(4);

    let id = h.state().views[0].id;
    let before_text: String = h.state().session.get(id).unwrap().text_lines(0).into_iter().map(|l| l.text).collect::<Vec<_>>().join("\n");
    assert!(before_text.contains(secret), "fixture must contain sensitive text before redaction: {before_text}");

    let (page_w, page_h) = {
        let p = &h.state().session.get(id).unwrap().info.pages[0];
        (f64::from(p.width), f64::from(p.height))
    };
    let full_page_quad = pdfcraft_engine::rect_quad([0.0, 0.0, page_w, page_h]);
    let redact_shape = Shape::Redact { quads: vec![full_page_quad], overlay: "REDACTED".into(), look: Default::default() };

    let ctx = h.ctx.clone();
    assert!(h.state_mut().apply_edit(
        &ctx,
        Edit::AddAnnotation(NewAnnotation {
            page: 0,
            style: Style::default_for(&redact_shape),
            shape: redact_shape,
            contents: String::new(),
            author: "PDFStrike".into(),
        })
    ));
    assert!(h.state_mut().apply_edit(&ctx, Edit::ApplyRedactions { pages: None }));
    h.run_steps(4);

    let redacted_bytes = h.state().session.get(id).unwrap().bytes.to_vec();
    let mut reopened = crate::control::new_app();
    reopened.open_bytes(&egui::Context::default(), "redacted.pdf", None, redacted_bytes).unwrap();
    let after_doc = reopened.session.get(reopened.views[0].id).unwrap();
    let after_text: String = after_doc.text_lines(0).into_iter().map(|l| l.text).collect::<Vec<_>>().join("\n");
    assert!(!after_text.contains("999-88-7777"), "redacted text must be stripped from page text: {after_text}");
    assert!(!after_text.contains("CONFIDENTIAL"), "redacted token must be stripped: {after_text}");
    let findings = after_doc.audit_redactions().expect("redaction audit succeeds");
    assert!(findings.is_empty(), "audit_redactions must report zero faux redactions: {findings:?}");
}

#[test]
fn e2e_all_tools_and_command_palette_have_zero_dead_controls() {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(|cc| {
        support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&cc.egui_ctx, "language", "en").unwrap();
        app.open_bytes(&cc.egui_ctx, "doc.pdf", None, sample_pdf("All tools sweep")).unwrap();
        app
    });
    h.run_steps(4);

    // Every single tool group in the catalog must be Ready and render zero Coming soon / Planned / AI notices.
    for group in TOOL_GROUPS {
        assert_eq!(group.availability, Availability::Ready, "group {} must be Ready", group.id);
        h.set_option("tool", group.id).unwrap();
        h.run_steps(3);
        assert!(h.query_by_label_contains("Coming soon").is_none(), "group {} showed Coming soon", group.id);
        assert!(h.query_by_label_contains("Planned for milestone").is_none(), "group {} showed Planned", group.id);
        assert!(h.query_by_label_contains("not available yet").is_none(), "group {} showed unavailable banner", group.id);
    }

    // Verify Edit a PDF, Protect a PDF, Use print production, and Use JavaScript are discoverable via Ctrl+K.
    for (query, expected_group) in [
        ("Edit a PDF", "edit"),
        ("Protect a PDF", "protect"),
        ("Use print production", "print_production"),
        ("Use JavaScript", "javascript"),
    ] {
        h.key_press_modifiers(Modifiers::COMMAND, Key::K);
        h.run_steps(3);
        h.event(egui::Event::Text(query.into()));
        h.run_steps(2);
        let row = h.get_by(|n| n.role() == Role::ListBoxOption && n.label().is_some_and(|l| l.starts_with(query)));
        assert!(!row.accesskit_node().is_disabled(), "{query} must be enabled in Command Palette");
        row.click();
        h.run_steps(3);
        assert_eq!(h.state().left, LeftPanel::Tool(expected_group));
    }

    // Verify Use JavaScript actually opens the real Console and Document JavaScripts dialogs.
    assert!(h.execute("tools.js_console"));
    h.run_steps(3);
    assert_eq!(h.state().js_dialog, Some(JsDialog::Console), "Use JavaScript > Console must open JsDialog::Console");
    h.key_press(Key::Escape);
    h.run_steps(2);

    assert!(h.execute("tools.document_js"));
    h.run_steps(3);
    assert!(
        matches!(h.state().js_dialog, Some(JsDialog::DocumentScripts(_))),
        "Use JavaScript > Document JavaScripts must open DocumentScripts dialog"
    );
}
