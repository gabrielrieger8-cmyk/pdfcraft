//! The macOS style interface: a preference, off by default, with one round close button at the
//! right of the tab strip, rounded menus with the system blue highlight, and the system blue as
//! the accent.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_ui_egui::PdfCraftApp;
use pdfcraft_ui_egui::theme::{self, MAC_HIGHLIGHT, ThemeKind, Tokens};
use pdfcraft_ui_egui::window_controls::MAC_CLOSE_BUTTON;

fn harness(mac: bool) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1100.0, 700.0)).build_eframe(move |_cc| {
        let mut app = PdfCraftApp::new();
        app.set_option("language", "en").unwrap();
        app.set_option("theme", "light").unwrap();
        app.mac_style = mac;
        app
    });
    h.run_steps(4);
    h
}

/// Whether a rectangle or circle filled with `color` is painted on `area`.
fn paints(h: &Harness<'static, PdfCraftApp>, color: egui::Color32, area: egui::Rect) -> bool {
    fn any(shape: &egui::Shape, color: egui::Color32, area: egui::Rect) -> bool {
        match shape {
            egui::Shape::Vec(v) => v.iter().any(|s| any(s, color, area)),
            egui::Shape::Rect(r) => r.fill == color && r.rect.intersects(area),
            egui::Shape::Circle(c) => c.fill == color && area.contains(c.center),
            _ => false,
        }
    }
    h.output().shapes.iter().any(|clipped| any(&clipped.shape, color, area))
}

/// The tab strip: the top 38 points of the window.
const STRIP: f32 = 38.0;

/// The window's own close button: the one labelled Close that sits in the tab strip (a panel
/// has a Close button of its own).
fn window_close<'h>(h: &'h Harness<'static, PdfCraftApp>) -> Option<egui_kittest::Node<'h>> {
    let mut found: Vec<_> = h.query_all_by_label("Close").filter(|n| n.rect().center().y < STRIP).collect();
    assert!(found.len() <= 1, "one close button in the strip at most");
    found.pop()
}

#[test]
fn it_is_off_by_default_and_changes_nothing_then() {
    assert!(!PdfCraftApp::new().mac_style);
    let h = harness(false);
    assert!(!theme::mac_style(&h.ctx));
    let t = Tokens::get(&h.ctx);
    let plain = Tokens::for_kind(ThemeKind::Light);
    assert!(!t.mac);
    assert_eq!((t.accent, t.divider), (plain.accent, plain.divider));
    assert!(window_close(&h).is_none(), "the desktop draws the window buttons");
    assert_eq!(h.ctx.global_style().visuals.menu_corner_radius, egui::CornerRadius::same(8));
}

#[test]
fn it_has_one_close_button_at_the_right_end_of_the_tab_strip() {
    let h = harness(true);
    let t = Tokens::get(&h.ctx);
    assert!(t.mac);
    assert_eq!(t.accent, MAC_HIGHLIGHT);
    if !MAC_CLOSE_BUTTON {
        assert!(window_close(&h).is_none(), "switched off: the strip has no close button");
        assert!(h.query_by_label("Minimize").is_none() && h.query_by_label("Maximize").is_none());
        return;
    }
    let rect = window_close(&h).expect("a close button in the strip").rect();
    assert!(rect.right() > 1100.0 - 40.0, "at the right end of the strip: {rect:?}");
    // Nothing else in the strip is to its right, and there is no minimize or maximize.
    for other in ["Preferences", "Keyboard shortcuts"] {
        assert!(h.get_by_label(other).rect().right() <= rect.left() + 0.5, "{other} is left of the close button");
    }
    assert!(h.query_by_label("Minimize").is_none() && h.query_by_label("Maximize").is_none());
    // Round and red while the window is in front.
    assert!(paints(&h, egui::Color32::from_rgb(0xFF, 0x5F, 0x57), rect));
}

#[test]
fn the_close_button_closes_the_window_like_the_desktops_own() {
    let mut h = harness(true);
    if !MAC_CLOSE_BUTTON {
        assert!(window_close(&h).is_none(), "switched off: no button to click");
        return;
    }
    window_close(&h).expect("a close button in the strip").click();
    // The command is sent in the frame the click lands in: look at each frame's own output.
    let mut commands: Vec<egui::ViewportCommand> = Vec::new();
    for _ in 0..3 {
        h.step();
        commands.extend(h.output().viewport_output.values().flat_map(|v| v.commands.iter().cloned()));
    }
    assert!(commands.contains(&egui::ViewportCommand::Close), "{commands:?}");
}

#[test]
fn it_replaces_the_app_drawn_window_buttons() {
    use pdfcraft_ui_egui::window_controls::{Button, Layout};
    let mut h = Harness::builder().with_size(egui::vec2(1100.0, 700.0)).build_eframe(|_cc| {
        let mut app = PdfCraftApp::new();
        app.set_option("language", "en").unwrap();
        // A desktop that leaves the frame to the app (GNOME on Wayland).
        app.window_controls = Some(Layout { left: vec![], right: vec![Button::Minimize, Button::Maximize, Button::Close] });
        app
    });
    h.run_steps(4);
    assert!(h.query_by_label("Minimize").is_some() && h.query_by_label("Maximize").is_some());
    h.state_mut().set_mac_style(true);
    h.run_steps(4);
    assert!(h.query_by_label("Minimize").is_none() && h.query_by_label("Maximize").is_none());
    assert_eq!(window_close(&h).is_some(), MAC_CLOSE_BUTTON);
}

#[test]
fn menus_are_rounded_and_highlight_in_the_system_blue() {
    let mut h = harness(true);
    let v = h.ctx.global_style().visuals.clone();
    assert_eq!(v.menu_corner_radius, egui::CornerRadius::same(9));
    assert_eq!(v.selection.stroke.color, MAC_HIGHLIGHT);
    // The context's own style is not left with the menu rows: a dialog's buttons stay as they are.
    assert_ne!(v.widgets.hovered.weak_bg_fill, MAC_HIGHLIGHT);
    // A menu of the bar: the row under the pointer is filled with the highlight.
    crate::support::open_menu(&mut h, "View");
    let row = crate::support::menu_row(&h, "Display theme").rect();
    assert!(!paints(&h, MAC_HIGHLIGHT, row));
    crate::support::menu_row(&h, "Display theme").hover();
    h.run_steps(3);
    assert!(paints(&h, MAC_HIGHLIGHT, row), "the hovered menu row is highlighted");
    assert_ne!(h.ctx.global_style().visuals.widgets.hovered.weak_bg_fill, MAC_HIGHLIGHT);
    // Without the style the same row has the theme's quiet hover.
    let mut plain = harness(false);
    crate::support::open_menu(&mut plain, "View");
    let row = crate::support::menu_row(&plain, "Display theme").rect();
    crate::support::menu_row(&plain, "Display theme").hover();
    plain.run_steps(3);
    assert!(!paints(&plain, MAC_HIGHLIGHT, row));
}

#[test]
fn drop_down_lists_highlight_like_menus_only_in_this_style() {
    // A drop-down's pop-up starts from the context's style and is then given this modifier.
    let h = harness(true);
    let mut popup = (*h.ctx.global_style()).clone();
    theme::combo_popup_style(&mut popup);
    assert_eq!(popup.visuals.widgets.hovered.weak_bg_fill, MAC_HIGHLIGHT);
    assert_eq!(popup.visuals.widgets.hovered.fg_stroke.color, egui::Color32::WHITE);
    // The chosen entry is marked quietly, in the text colour, so the highlight is the pointer's.
    assert_ne!(popup.visuals.selection.bg_fill, MAC_HIGHLIGHT);
    assert_eq!(popup.visuals.selection.stroke.color, Tokens::get(&h.ctx).text);
    assert_eq!(popup.visuals.override_text_color, None, "the highlighted row's text can be white");
    // Without the style the pop-up is left exactly as it was.
    let plain = harness(false);
    let before = (*plain.ctx.global_style()).clone();
    let mut popup = before.clone();
    theme::combo_popup_style(&mut popup);
    assert_eq!(popup, before);
}

#[test]
fn the_command_toggles_it_and_it_is_saved() {
    let mut h = harness(false);
    assert!(h.state_mut().execute("view.mac_style"));
    h.run_steps(3);
    assert!(h.state().mac_style && theme::mac_style(&h.ctx) && Tokens::get(&h.ctx).mac);
    let saved = h.state().persist();
    let mut restored = PdfCraftApp::new();
    restored.restore(&saved);
    assert!(restored.mac_style);
    assert!(h.state_mut().execute("view.mac_style"));
    h.run_steps(3);
    assert!(!h.state().mac_style && !Tokens::get(&h.ctx).mac);
    assert_eq!(Tokens::get(&h.ctx).accent, Tokens::for_kind(ThemeKind::Light).accent);
    h.state_mut().set_option("mac-style", "true").unwrap();
    assert!(h.state().mac_style);
    assert!(h.state_mut().set_option("mac-style", "sometimes").is_err());
}

#[test]
fn the_interface_font_is_the_users_own_and_only_where_it_is_installed() {
    // The faces are named, never embedded: with none installed the families are as before.
    let plain = theme::installed_font_definitions(theme::CjkPreference::Default);
    assert!(!plain.font_data.contains_key(theme::MAC_REGULAR));
    assert_eq!(plain.families[&egui::FontFamily::Proportional].first().map(String::as_str), Some("Inter"));
    let mut h = harness(true);
    h.run_steps(2);
    let installed = h.ctx.fonts(|f| f.definitions().font_data.contains_key(theme::MAC_REGULAR));
    let first = h.ctx.fonts(|f| f.definitions().families[&egui::FontFamily::Proportional].first().cloned());
    if installed {
        assert_eq!(first.as_deref(), Some(theme::MAC_REGULAR));
        // Inter stays behind it for what the face lacks, and code keeps its own face.
        assert!(h.ctx.fonts(|f| f.definitions().families[&egui::FontFamily::Proportional].iter().any(|n| n == "Inter")));
        assert_eq!(h.ctx.fonts(|f| f.definitions().families[&egui::FontFamily::Monospace].first().cloned()).as_deref(), Some("JetBrainsMono"));
    } else {
        assert_eq!(first.as_deref(), Some("Inter"));
    }
}
