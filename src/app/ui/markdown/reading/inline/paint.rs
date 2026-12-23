use super::*;

// A narrow column can wrap just the leading or trailing display padding.
pub(super) fn contains_code(line: Range<usize>, span: &Range<usize>) -> bool {
    let pad = '\u{a0}'.len_utf8();
    line.start.max(span.start + pad) < line.end.min(span.end - pad)
}

pub(super) fn background(
    layout: TextLayout,
    prose: Arc<Prose>,
    selection: Option<Range<usize>>,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, _, w, _| {
            let height = layout.line_height();
            let mut origin = layout.bounds().origin;
            let mut offset = 0;
            let mut spans = prose.code.iter().peekable();
            while let Some(line) = layout.line_layout_for_index(offset) {
                let raw = &line.unwrapped_layout;
                let ends = line
                    .wrap_boundaries
                    .iter()
                    .map(|b| raw.runs[b.run_ix].glyphs[b.glyph_ix].index)
                    .chain([line.len()]);
                let mut start = offset;
                for end in ends {
                    let end = offset + end;
                    let x =
                        |i: usize| raw.x_for_index(i - offset) - raw.x_for_index(start - offset);
                    let spare = layout.bounds().size.width - x(end);
                    let shift = match w.text_style().text_align {
                        TextAlign::Left => px(0.),
                        TextAlign::Center => spare / 2.,
                        TextAlign::Right => spare,
                    };
                    let mut paint = |span: &Range<usize>, inset: Pixels, radius: Pixels, color| {
                        let a = start.max(span.start);
                        let b = end.min(span.end);
                        if a < b {
                            let area = Bounds::new(
                                origin + point(shift + x(a), inset),
                                size(x(b) - x(a), height - inset * 2.),
                            );
                            w.paint_quad(fill(area, tone(color)).corner_radii(radius));
                        }
                    };
                    while let Some(span) = spans.peek() {
                        if span.start >= end {
                            break;
                        }
                        if contains_code(start..end, span) {
                            paint(span, height * 0.12, px(6.), HOVER);
                        }
                        if span.end > end {
                            break;
                        }
                        spans.next();
                    }
                    if let Some(selection) = &selection {
                        paint(selection, px(0.), px(0.), SELECTION);
                    }
                    start = end;
                    origin.y += height;
                }
                offset += line.len() + 1;
                if offset > prose.text.len() {
                    break;
                }
            }
        },
    )
    .absolute()
    .size_full()
}
