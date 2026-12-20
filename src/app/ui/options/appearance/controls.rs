use super::*;
impl Ide {
    pub(super) fn color_controls(&self, compact: bool, cx: &Cx) -> Div {
        let e = &self.options.color;
        let key = e.selected;
        let color = value(key);
        let other = match key {
            COMMENT => [EDITOR, ADDED, REMOVED, MODIFIED]
                .into_iter()
                .min_by(|a, b| {
                    palette::contrast(color, value(*a))
                        .total_cmp(&palette::contrast(color, value(*b)))
                })
                .unwrap(),
            AVATAR | ACCENT => ON_ACCENT,
            ON_ACCENT => ACCENT,
            TERM_BG => TERM_FG,
            EDITOR | ACTIVE_LINE | ADDED | REMOVED | MODIFIED => CODE,
            _ if key.group() == "Terminal" => TERM_BG,
            _ if matches!(key.group(), "Syntax" | "Editor") => EDITOR,
            FRAME | BG | MENU | RAISED | SELECTED | HOVER => INK,
            _ => BG,
        };
        let ratio = palette::contrast(color, value(other));
        let mut edit = col()
            .h_full()
            .flex_1()
            .gap(px(if compact { 5. } else { 12. }))
            .p(px(if compact { 9. } else { 16. }))
            .bg(tone(MENU))
            .rounded(px(11.))
            .border_1()
            .border_color(tone(EDGE))
            .child(
                row()
                    .gap(px(7.))
                    .child(heading(key.name()).truncate())
                    .child(spacer())
                    .child(
                        control("reset-color", cx, move |v, w, cx| {
                            v.set_color(key.base(v.options.draft.palette.preset), w, cx)
                        })
                        .p(px(5.))
                        .gap(px(6.))
                        .child(icon("undo-2").size(px(13.)))
                        .child(dim("Reset")),
                    ),
            )
            .child(
                row()
                    .gap(px(10.))
                    .child(swatch(color, 34.))
                    .child(
                        row()
                            .h(px(34.))
                            .flex_1()
                            .rounded(px(8.))
                            .bg(tone(RAISED))
                            .border_1()
                            .border_color(tone(if e.valid(cx) { EDGE } else { DANGER }))
                            .px(px(10.))
                            .in_focus(|d| d.border_color(tone(LINK)))
                            .child(
                                Input::new(&e.input)
                                    .appearance(false)
                                    .p_0()
                                    .bordered(false)
                                    .text_size(px(13.))
                                    .font_family(Theme::global(cx).mono_font_family.clone()),
                            ),
                    )
                    .child(
                        control("copy-hex", cx, move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(hex(color)))
                        })
                        .p(px(6.))
                        .child(icon("copy"))
                        .tooltip(|w, cx| Tooltip::new("Copy hex value").build(w, cx)),
                    ),
            );
        for (i, (label, slider)) in ["Hue", "Saturation", "Lightness"]
            .into_iter()
            .zip(&e.sliders)
            .enumerate()
        {
            let n = slider.read(cx).value().start();
            edit = edit.child(
                keyboard_control(row().id(("color-slider", i)))
                    .rounded(px(5.))
                    .on_key_down(cx.listener(move |v, event: &KeyDownEvent, w, cx| {
                        let step = if event.keystroke.modifiers.shift {
                            10.
                        } else {
                            1.
                        };
                        let max = if i == 0 { 360. } else { 100. };
                        let value = match event.keystroke.key.as_str() {
                            "left" | "down" => n - step,
                            "right" | "up" => n + step,
                            "home" => 0.,
                            "end" => max,
                            _ => return,
                        };
                        v.options.color.sliders[i]
                            .update(cx, |s, cx| s.set_value(value.clamp(0., max), w, cx));
                        let color = v.options.color.slider_color(cx);
                        v.options.draft.palette.set(v.options.color.selected, color);
                        v.options.color.set_hex(color, w, cx);
                        v.preview(cx);
                        cx.stop_propagation();
                        w.prevent_default();
                    }))
                    .gap(px(11.))
                    .h(px(23.))
                    .child(dim(label).w(px(74.)))
                    .child(div().flex_1().child(Slider::new(slider)))
                    .child(
                        div()
                            .w(px(40.))
                            .text_right()
                            .text_size(px(12.))
                            .child(format!("{n:.0}{}", if i == 0 { "°" } else { "%" })),
                    ),
            );
        }
        let mut suggestions = row().gap(px(6.));
        for (i, (angle, label)) in [
            (30., "Analogous +30°"),
            (-30., "Analogous −30°"),
            (120., "Triad +120°"),
            (-120., "Triad −120°"),
            (180., "Complement 180°"),
        ]
        .into_iter()
        .enumerate()
        {
            let c = harmony(color, angle);
            suggestions = suggestions.child(
                control(("harmony", i), cx, move |v, w, cx| v.set_color(c, w, cx))
                    .h(px(29.))
                    .flex_1()
                    .p(px(2.))
                    .child(div().size_full().rounded(px(6.)).bg(rgb(c)))
                    .tooltip(move |w, cx| {
                        Tooltip::new(format!("{label}   {}", hex(c))).build(w, cx)
                    }),
            );
        }
        edit.child(div().h(px(1.)).bg(tone(EDGE)))
            .child(
                row()
                    .child(heading(if compact {
                        "Harmonies"
                    } else {
                        "Color harmonies"
                    }))
                    .child(spacer())
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(tone(MUTED))
                            .child(format!("{ratio:.1}∶1 vs {}", other.name())),
                    ),
            )
            .child(suggestions)
            .when(!compact, |d| {
                d.child(
                    div()
                        .text_size(px(12.))
                        .whitespace_normal()
                        .text_color(tone(MUTED))
                        .child("Analogous, triadic and complementary hues."),
                )
            })
    }
}
