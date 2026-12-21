#[path = "../src/palette/font.rs"]
mod font;

use gpui::{Application, FontWeight, font, px};

fn main() {
    let app = Application::headless();
    let text = app.text_system();
    font::register_code_fonts(&text).unwrap();
    let name = "JetBrains Mono";
    assert_eq!(font::code_family(name, &text), name);
    let faces = [
        font(name),
        font(name).italic(),
        font(name).bold(),
        font(name).bold().italic(),
    ];
    let ids = faces.map(|face| text.resolve_font(&face));
    for (i, id) in ids.iter().enumerate() {
        assert!(!ids[..i].contains(id), "missing bundled style {i}");
        for ch in ['0', 'i', 'W', ' '] {
            let width = text.advance(*id, px(13.), ch).unwrap().width;
            assert!((f32::from(width) - 7.8).abs() < 0.001);
        }
    }
    // Even if a system installation offers extra weights, only the four
    // bundled faces should participate in matching this family.
    let mut heavy = font(name);
    heavy.weight = FontWeight::EXTRA_BOLD;
    assert_eq!(text.resolve_font(&heavy), ids[2]);

    let family = font::code_family("Relay Missing Code Font", &text);
    let id = text.resolve_font(&font(family));
    let width = |ch| f32::from(text.advance(id, px(13.), ch).unwrap().width);
    let input = "ls -l ".repeat(8);
    let caret = width('0') * input.len() as f32;
    let end: f32 = input.chars().map(width).sum();
    assert!((caret - end).abs() < 0.1, "caret {caret}, text {end}");
    assert_eq!(family, "Menlo");
    assert_eq!(font::code_family("Helvetica", &text), "Menlo");
    assert_eq!(font::code_family("Monaco", &text), "Monaco");
}
