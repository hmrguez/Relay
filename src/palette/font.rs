use gpui::{TextSystem, font, px};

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
