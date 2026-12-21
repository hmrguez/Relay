use super::*;
pub(super) fn highlight(text: String, q: &str) -> StyledText {
    let mut spans = Vec::new();
    let mut chars = text.char_indices();
    let style = HighlightStyle {
        color: Some(tone(LINK).into()),
        font_weight: Some(FontWeight::SEMIBOLD),
        ..Default::default()
    };
    for wanted in q.chars() {
        let Some((i, c)) = chars.find(|(_, c)| c.to_lowercase().next() == Some(wanted)) else {
            return StyledText::new(text);
        };
        spans.push((i..i + c.len_utf8(), style));
    }
    StyledText::new(text).with_highlights(spans)
}
