use super::*;

// A flex child can be measured at its intrinsic width before a sibling
// shrinks it. Shape against the final cell so the ellipsis stays visible.
pub(in crate::app::ui) fn fitted(text: String, keep_tail: bool) -> Div {
    label(text, keep_tail, None)
}

pub(in crate::app::ui) fn file_label(path: &Path) -> Div {
    label(
        name(path),
        true,
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.display().to_string()),
    )
}

fn label(text: String, keep_tail: bool, detail: Option<String>) -> Div {
    div().h(px(18.)).min_w_0().flex_1().overflow_hidden().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, w, cx| {
                let style = w.text_style();
                let size = style.font_size.to_pixels(w.rem_size());
                let line = fit(text, keep_tail, bounds.size.width, |s| {
                    w.text_system()
                        .shape_line(s.clone(), size, &[style.to_run(s.len())], None)
                });
                let offset = line.width + px(6.);
                let _ = line.paint(bounds.origin, bounds.size.height, w, cx);
                if let Some(detail) = detail.filter(|_| bounds.size.width - offset > px(30.)) {
                    let mut style = style;
                    style.color = tone(MUTED).into();
                    let line = fit(detail, true, bounds.size.width - offset, |s| {
                        w.text_system()
                            .shape_line(s.clone(), size, &[style.to_run(s.len())], None)
                    });
                    let _ = line.paint(
                        bounds.origin + point(offset, px(0.)),
                        bounds.size.height,
                        w,
                        cx,
                    );
                }
            },
        )
        .size_full(),
    )
}

fn fit(
    text: String,
    tail: bool,
    width: Pixels,
    shape: impl Fn(SharedString) -> ShapedLine,
) -> ShapedLine {
    let text: SharedString = text.replace(['\r', '\n'], " ").into();
    let line = shape(text.clone());
    if line.width <= width {
        return line;
    }
    let mut lo = 0;
    let mut hi = text.chars().count();
    let mut best = shape("…".into());
    while lo < hi {
        let n = (lo + hi).div_ceil(2);
        let suffix = if tail { n.div_ceil(2) } else { 0 };
        let prefix = n - suffix;
        let start = text
            .char_indices()
            .nth(prefix)
            .map_or(text.len(), |(i, _)| i);
        let end = text
            .char_indices()
            .rev()
            .nth(suffix)
            .map_or(0, |(i, c)| i + c.len_utf8());
        let candidate = shape(format!("{}…{}", &text[..start], &text[end..]).into());
        if candidate.width <= width {
            lo = n;
            best = candidate;
        } else {
            hi = n - 1;
        }
    }
    best
}

pub(in crate::app::ui) fn label_width(s: &str, w: &Window) -> f32 {
    let s: SharedString = s.replace(['\r', '\n'], " ").into();
    let run = w.text_style().to_run(s.len());
    f32::from(w.text_system().shape_line(s, px(13.), &[run], None).width).ceil() + 3.
}
