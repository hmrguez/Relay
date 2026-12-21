#[path = "../src/palette/font.rs"]
mod font;

use gpui::{Application, font, px};

fn main() {
    let app = Application::headless();
    let text = app.text_system();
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
