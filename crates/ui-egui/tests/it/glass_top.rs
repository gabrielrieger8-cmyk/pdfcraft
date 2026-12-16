//! The translucent tab strip: a preference, off by default, that paints the tab strip with a
//! tint the desktop behind the window shows through. It only shows in a window the host created
//! with a transparent surface.

use egui_kittest::Harness;
use pdfcraft_ui_egui::PdfCraftApp;
use pdfcraft_ui_egui::theme::{self, ThemeKind, Tokens};

fn harness(preference: bool, translucent_window: bool) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1100.0, 700.0)).build_eframe(move |_cc| {
        let mut app = PdfCraftApp::new();
        app.set_option("language", "en").unwrap();
        app.set_option("theme", "light").unwrap();
        app.glass_top = preference;
        app.translucent_window = translucent_window;
        app
    });
    h.run_steps(4);
    h
}

/// The fills of the wide rectangles (panel backgrounds) that start above `y`.
fn panel_fills(h: &Harness<'static, PdfCraftApp>, y: f32) -> Vec<egui::Color32> {
    fn collect(shape: &egui::Shape, y: f32, out: &mut Vec<egui::Color32>) {
        match shape {
            egui::Shape::Vec(v) => v.iter().for_each(|s| collect(s, y, out)),
            egui::Shape::Rect(r) if r.rect.width() > 1000.0 && r.rect.top() < y && r.fill != egui::Color32::TRANSPARENT => out.push(r.fill),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        collect(&clipped.shape, y, &mut out);
    }
    out
}

#[test]
fn it_is_off_by_default_and_saved_with_the_preferences() {
    let app = PdfCraftApp::new();
    assert!(!app.glass_top && !app.translucent_window);
    assert_eq!(app.glass_opacity, 90);
    let h = harness(false, true);
    assert_eq!(theme::glass_alpha(&h.ctx), None);
    let t = Tokens::get(&h.ctx);
    assert_eq!(t.top_fill(), t.titlebar, "the tab strip is opaque");
    // Saved, restored, and read by the host before the window exists.
    let mut app = PdfCraftApp::new();
    assert!(!PdfCraftApp::persisted_glass_top(&app.persist()));
    app.set_glass_top(true);
    app.set_glass_opacity(75);
    let saved = app.persist();
    assert!(PdfCraftApp::persisted_glass_top(&saved));
    let mut restored = PdfCraftApp::new();
    restored.restore(&saved);
    assert!(restored.glass_top);
    assert_eq!(restored.glass_opacity, 75);
    // The tint: 90 % unless the settings say otherwise, clamped, and never an error.
    let opacity = |v: serde_json::Value| {
        let mut app = PdfCraftApp::new();
        app.restore(&serde_json::json!({ "glass_opacity": v }).to_string());
        app.glass_opacity
    };
    use serde_json::json;
    assert_eq!((opacity(json!(75)), opacity(json!(300)), opacity(json!(0)), opacity(json!("thick")), opacity(json!(null))), (75, 100, 40, 90, 90));
    assert!(!PdfCraftApp::persisted_glass_top("not json"));
    assert!(!PdfCraftApp::persisted_glass_top(r#"{"glass_top":"yes"}"#));
}

#[test]
fn in_a_transparent_window_only_the_tab_strip_is_translucent() {
    let h = harness(true, true);
    let t = Tokens::get(&h.ctx);
    assert_eq!(t.glass, Some(230));
    let fill = t.top_fill();
    assert!(fill.a() > 200 && fill.a() < 255, "a hint of the desktop, not a view of it: alpha {}", fill.a());
    // The strip is painted with it, once; the mode bar under it stays opaque, so the active tab
    // still runs into it without a seam.
    let fills = panel_fills(&h, 60.0);
    assert_eq!(fills.iter().filter(|c| **c == fill).count(), 1, "{fills:?}");
    assert!(fills.contains(&t.chrome), "the mode bar keeps its opaque fill: {fills:?}");
    assert!(!fills.contains(&t.titlebar), "nothing opaque is left under the strip: {fills:?}");
    // Both themes keep their text readable over the tint on a mid-grey desktop.
    for kind in [ThemeKind::Light, ThemeKind::Dark] {
        let t = Tokens { glass: Some(230), ..Tokens::for_kind(kind) };
        let a = f32::from(t.top_fill().a()) / 255.0;
        let over = |c: u8| (f32::from(c) * a + 128.0 * (1.0 - a)) as u8;
        let [r, g, b, _] = t.titlebar.to_array();
        let shown = egui::Color32::from_rgb(over(r), over(g), over(b));
        assert!(theme::contrast(t.text, shown) >= 4.5, "text on the tint: {}", theme::contrast(t.text, shown));
    }
}

#[test]
fn in_an_opaque_window_the_preference_changes_nothing() {
    let h = harness(true, false);
    assert_eq!(theme::glass_alpha(&h.ctx), None);
    let t = Tokens::get(&h.ctx);
    assert_eq!(t.top_fill(), t.titlebar);
    let fills = panel_fills(&h, 60.0);
    assert!(fills.contains(&t.titlebar) && fills.iter().all(|c| c.is_opaque()), "{fills:?}");
    // A transparent window clears to nothing each frame; any other keeps eframe's colour.
    use eframe::App as _;
    assert_ne!(h.state().clear_color(&h.ctx.global_style().visuals), [0.0; 4]);
    let glass = harness(true, true);
    assert_eq!(glass.state().clear_color(&glass.ctx.global_style().visuals), [0.0; 4]);
}

#[test]
fn the_command_and_the_options_set_the_preference() {
    let mut h = harness(false, true);
    assert!(h.state_mut().execute("view.glass_top"));
    h.run_steps(3);
    assert!(h.state().glass_top);
    assert_eq!(theme::glass_alpha(&h.ctx), Some(230));
    // The opacity alone changes the tint and leaves the switch on; out of range is refused.
    h.state_mut().set_option("glass-opacity", "70").unwrap();
    h.run_steps(3);
    assert_eq!(theme::glass_alpha(&h.ctx), Some(179));
    assert!(h.state_mut().set_option("glass-opacity", "5").is_err());
    assert!(h.state_mut().set_option("glass-opacity", "thick").is_err());
    assert_eq!(h.state().glass_opacity, 70);
    assert!(h.state_mut().execute("view.glass_top"));
    h.run_steps(3);
    assert!(!h.state().glass_top);
    assert_eq!(theme::glass_alpha(&h.ctx), None);
    h.state_mut().set_option("glass-top", "true").unwrap();
    h.run_steps(3);
    assert_eq!(theme::glass_alpha(&h.ctx), Some(179));
    assert!(h.state_mut().set_option("glass-top", "perhaps").is_err());
}
