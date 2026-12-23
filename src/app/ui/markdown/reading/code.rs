use super::*;

pub(super) fn panel(block: &Block, preview: Option<Preview>, w: &mut Window, cx: &mut App) -> Div {
    let origin = origin(&preview);
    let lang = block
        .prefix
        .trim_start_matches(['`', '~'])
        .split_whitespace()
        .next()
        .unwrap_or("");
    let label = match lang {
        "" | "text" | "txt" | "plaintext" => "Plain text",
        "js" => "JavaScript",
        "ts" => "TypeScript",
        "rs" | "rust" => "Rust",
        "py" | "python" => "Python",
        "sh" | "bash" => "Shell",
        "json" => "JSON",
        _ => lang,
    };
    let default_wrap = origin == Origin::Chat || wrap_preview(cx);
    let wrap = w.use_keyed_state(("wrap-code", default_wrap as usize), cx, |_, _| {
        default_wrap
    });
    let wrapped = *wrap.read(cx);
    let action = |name, tip: &'static str| {
        row()
            .id(name)
            .size(px(30.))
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .hover(|d| d.bg(tone(HOVER)))
            .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
            .child(icon(name))
    };
    let raw = block.body.clone();
    let header = row()
        .h(px(44.))
        .pl(px(18.))
        .pr(px(10.))
        .gap(px(7.))
        .text_color(tone(CODE))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .child(icon("code"))
        .child(div().truncate().child(label.to_owned()))
        .child(spacer())
        .child(
            action(
                "wrap",
                if wrapped {
                    "Disable line wrapping"
                } else {
                    "Wrap lines"
                },
            )
            .debug_selector(|| "wrap-code".into())
            .when(wrapped, |d| d.bg(tone(HOVER)))
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                wrap.update(cx, |wrap, cx| {
                    *wrap = !*wrap;
                    cx.notify();
                });
            }),
        )
        .child(
            action("copy", "Copy code")
                .debug_selector(|| "copy-code".into())
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    cx.write_to_clipboard(ClipboardItem::new_string(raw.clone()));
                }),
        );
    let (font, height) = type_size(Kind::Code, false, false);
    let code = if let Some(view) = preview {
        inline::literal(&block.body, lang, view, w, cx)
            .font_family(Theme::global(cx).mono_font_family.clone())
            .text_size(px(font))
            .line_height(px(height))
            .into_any_element()
    } else {
        let style = TextViewStyle::default().code_block(
            StyleRefinement::default()
                .bg(transparent_black())
                .p_0()
                .font_family(Theme::global(cx).mono_font_family.clone())
                .text_size(px(font))
                .line_height(px(height)),
        );
        TextView::markdown("source", block.source(), w, cx)
            .h_auto()
            .style(style)
            .selectable(true)
            .into_any_element()
    };
    let source = div()
        .id("code-content")
        .debug_selector(|| "code-content".into())
        .w_full()
        .when(!wrapped, |d| {
            // TextView itself takes the viewport width even with wrapping off.
            // Give the scroll container the full width of the longest line.
            let mut style = w.text_style();
            style.font_family = Theme::global(cx).mono_font_family.clone();
            let width = block
                .body
                .lines()
                .map(|line| {
                    let text: SharedString = line.replace('\t', "    ").into();
                    let run = style.to_run(text.len());
                    w.text_system()
                        .shape_line(text, px(font), &[run], None)
                        .width
                })
                .fold(px(0.), Pixels::max);
            d.min_w(width + px(1.))
        })
        .child(code);
    col()
        .w_full()
        .bg(tone(RAISED))
        .border_1()
        .border_color(tone(LINE))
        .rounded(px(18.))
        .overflow_hidden()
        .child(header)
        .child(
            div()
                .w_full()
                .px(relative(0.035))
                .pt(px(3.))
                .pb(px(16.))
                .child(
                    div()
                        .id("code-scroll")
                        .w_full()
                        .when(!wrapped, |d| d.overflow_x_scroll().whitespace_nowrap())
                        .child(source),
                ),
        )
}
