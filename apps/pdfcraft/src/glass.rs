//! The translucent tab strip (Preferences ▸ Appearance) needs a window whose surface is
//! transparent, and that is chosen when the window is created, before the saved preferences are
//! restored into the app. So the one preference is read here, once, straight from the settings
//! file; the app is told the answer and paints the strip translucent only when the window can
//! show it.

use std::collections::HashMap;
use std::path::Path;

/// Settings larger than this are not read for the one preference: the window then starts opaque.
const MAX_SETTINGS_BYTES: u64 = 64 << 20;

/// Whether this launch's window gets a transparent surface: `--glass-top true|false` when the
/// command line says, the saved preference otherwise. Anything unreadable is "no".
pub fn wanted(settings_dir: Option<&Path>, options: &[(String, String)]) -> bool {
    let asked = options.iter().rev().find(|(key, _)| key == "glass-top" || key == "glass_top").and_then(|(_, value)| value.parse::<bool>().ok());
    asked.unwrap_or_else(|| settings_dir.is_some_and(|dir| saved(&dir.join("app.ron"))))
}

/// The preference in eframe's settings file: a RON map of strings, PdfCraft's own state being
/// the JSON under its key.
fn saved(file: &Path) -> bool {
    if !std::fs::metadata(file).is_ok_and(|meta| meta.is_file() && meta.len() <= MAX_SETTINGS_BYTES) {
        return false;
    }
    let Ok(text) = std::fs::read_to_string(file) else { return false };
    let Ok(entries) = ron::from_str::<HashMap<String, String>>(&text) else { return false };
    entries
        .get("pdfcraft")
        .or_else(|| entries.get(super::LEGACY_STORAGE_KEY))
        .is_some_and(|json| pdfcraft_ui_egui::PdfCraftApp::persisted_glass_top(json))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(name: &str, body: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("pdfcraft-glass-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("app.ron"), body).unwrap();
        dir
    }

    #[test]
    fn the_saved_preference_decides_and_the_command_line_overrides_it() {
        let mut app = pdfcraft_ui_egui::PdfCraftApp::new();
        app.glass_top = true;
        let on = HashMap::from([("pdfcraft".to_string(), app.persist())]);
        let on = settings("on", &ron::to_string(&on).unwrap());
        app.glass_top = false;
        let off = HashMap::from([("pdfcraft".to_string(), app.persist())]);
        let off = settings("off", &ron::to_string(&off).unwrap());
        assert!(wanted(Some(&on), &[]));
        assert!(!wanted(Some(&off), &[]));
        let option = |value: &str| vec![("glass-top".to_string(), value.to_string())];
        assert!(!wanted(Some(&on), &option("false")));
        assert!(wanted(Some(&off), &option("true")));
        // A value that is not a choice leaves the saved preference in charge.
        assert!(wanted(Some(&on), &option("maybe")));
        for dir in [on, off] {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn unreadable_settings_give_an_opaque_window() {
        assert!(!wanted(None, &[]));
        let missing = std::env::temp_dir().join(format!("pdfcraft-glass-{}-missing", std::process::id()));
        assert!(!wanted(Some(&missing), &[]));
        for (name, body) in [("garbage", "not ron at all {{{"), ("no-key", "{\"window\": \"x\"}"), ("bad-json", "{\"pdfcraft\": \"{glass_top\"}")] {
            let dir = settings(name, body);
            assert!(!wanted(Some(&dir), &[]), "{name}");
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
