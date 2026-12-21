use gpui::{TextSystem, font, px};
use std::borrow::Cow;

pub fn register_code_fonts(text: &TextSystem) -> anyhow::Result<()> {
    const FACES: [&[u8]; 4] = [
        include_bytes!("../../assets/fonts/jetbrains-mono/JetBrainsMono-Regular.ttf"),
        include_bytes!("../../assets/fonts/jetbrains-mono/JetBrainsMono-Italic.ttf"),
        include_bytes!("../../assets/fonts/jetbrains-mono/JetBrainsMono-Bold.ttf"),
        include_bytes!("../../assets/fonts/jetbrains-mono/JetBrainsMono-BoldItalic.ttf"),
    ];
    text.add_fonts(FACES.into_iter().map(Cow::Borrowed).collect())
}

pub(super) fn code_family(preferred: &'static str, text: &TextSystem) -> &'static str {
    // GPUI can silently substitute Helvetica. Terminal columns are measured
    // with '0', so a proportional substitute puts the caret off the text.
    [preferred, "Menlo", "Monaco", "JetBrains Mono"]
        .into_iter()
        .find(|&family| {
            let id = text.resolve_font(&font(family));
            if text.get_font_for_id(id).is_none_or(|f| f.family != family) {
                return false;
            }
            let width = |ch| text.advance(id, px(13.), ch).ok().map(|s| s.width);
            width('0').is_some_and(|cell| {
                cell > px(0.)
                    && ['i', 'W', ' ']
                        .into_iter()
                        .all(|ch| width(ch) == Some(cell))
            })
        })
        .unwrap_or("Courier")
}
