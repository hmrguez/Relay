use super::*;

pub const BAR_HEIGHT: f32 = 16.;
pub const COMMENT_BUTTON: Pixels = px(20.);
pub const MARKER: Pixels = px(10.);
pub const INSET: Pixels = px(5.);
pub const FONT_SIZE: Pixels = px(13.);

// Both columns pan together. The full-width scrollbar represents twice the
// travel of either column in split mode, so its thumb keeps the same ratio.
#[derive(Default)]
pub struct Horizontal {
    pub handle: ScrollHandle,
    pub content_width: Pixels,
    limit: Pixels,
    split: bool,
    measured: std::sync::Weak<Diff>,
    expanded: bool,
    font: SharedString,
    pub longest: Pixels,
}

impl Horizontal {
    pub fn overflowing(&self) -> bool {
        self.limit > px(0.)
    }

    pub fn reset(&self) {
        self.handle.set_offset(Point::default());
    }

    fn scale(&self) -> f32 {
        if self.split { 2. } else { 1. }
    }

    pub fn offset(&self) -> Pixels {
        self.handle.offset().x / self.scale()
    }

    pub fn pan(&self, delta: Pixels) {
        let x = (self.handle.offset().x + delta * self.scale()).clamp(-self.limit, px(0.));
        self.handle.set_offset(point(x, px(0.)));
    }
}

impl Vcs {
    pub fn gutter_width(&self) -> Pixels {
        if self.pull_source().is_none() {
            return px(43.);
        }
        // Keep the comment column fixed across folds and both sides of the diff.
        let digits = self.diff.rows.len().max(10).ilog10() + 1;
        px(4.) + COMMENT_BUTTON + px(5.) + px(8. * digits as f32) + px(6.)
    }

    pub(super) fn fit_horizontal(&mut self, width: f32, w: &Window, cx: &App) {
        let gutter = self.gutter_width();
        let h = &mut self.horizontal;
        if cx.global::<Preferences>().behavior.wrap_diff {
            h.limit = px(0.);
            h.reset();
            return;
        }

        let font = &Theme::global(cx).mono_font_family;
        let diff = &self.diff;
        if h.measured.as_ptr() != Arc::as_ptr(diff)
            || h.expanded != self.expanded
            || h.font != *font
        {
            h.measured = Arc::downgrade(diff);
            h.expanded = self.expanded;
            h.font = font.clone();
            let mut style = w.text_style();
            style.font_family = font.clone();
            let measure = |line: &str| {
                w.text_system()
                    .layout_line(line, FONT_SIZE, &[style.to_run(line.len())], None)
                    .width
            };
            // Only the longest ASCII line needs shaping in a monospaced font.
            // Measure other scripts with the actual fallback glyphs.
            let mut longest_ascii = "";
            let mut widest = px(0.);
            for text in diff.visible_lines(self.expanded) {
                if text.is_ascii() {
                    if text.len() > longest_ascii.len() {
                        longest_ascii = text;
                    }
                } else {
                    widest = widest.max(measure(text));
                }
            }
            h.longest = widest.max(measure(longest_ascii));
        }
        h.split = !self.unified;
        let track = px(width - 2.);
        // Gutter, optional +/- marker, text inset and cell border.
        let marker = if self.unified { MARKER } else { px(0.) };
        let fixed = gutter + marker + INSET + px(1.);
        let available = (track / h.scale()).floor() - fixed;
        h.limit = (h.longest.ceil() - available).max(px(0.)) * h.scale();
        h.content_width = track + h.limit;
        h.pan(px(0.));
    }
}
