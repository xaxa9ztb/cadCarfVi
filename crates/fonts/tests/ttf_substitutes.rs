//! A text style naming a Windows font this computer lacks (Arial Unicode MS, which Vietnamese
//! drawings often name) draws with an open font standing in for it, not the stroke font.
//! Registering a font is process-wide, so this is one test in its own binary (run beside other
//! tests, it would change their fallback fonts).

use cadcraft_fonts::{TextFont, ttf};

/// The repository's own Vietnamese face (`assets/fonts/be-vietnam-pro/`, OFL-1.1).
static BE_VIETNAM_PRO: &[u8] = include_bytes!("../../../assets/fonts/be-vietnam-pro/BeVietnamPro-Regular.ttf");

#[test]
fn a_missing_windows_font_draws_with_a_stand_in() {
    if ttf::find("Arial Unicode MS").is_some() {
        return; // This computer has it: nothing stands in.
    }
    ttf::register("BeVietnamPro-Regular.ttf", BE_VIETNAM_PRO.to_vec());
    for name in ["Arial Unicode MS", "ARIALUNI.TTF", "arial.ttf", "Times New Roman", "Tahoma"] {
        let font = TextFont::resolve(name);
        assert!(font.is_outline(), "{name} has a stand-in");
        if let TextFont::Outline(face) = font {
            assert!(face.has_glyph('ữ') || name != "Arial Unicode MS", "the stand-in for {name} has the Vietnamese letters");
        }
    }
    assert!(!TextFont::resolve("no-such-font.ttf").is_outline(), "other names keep the stroke font");
}
