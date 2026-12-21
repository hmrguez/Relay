use super::*;
impl Markdown {
    pub(super) fn popup(&self, cx: &mut ContextMd) -> impl IntoElement {
        let mut menu = col()
            .w(px(226.))
            .p(px(6.))
            .bg(tone(MENU))
            .border_1()
            .border_color(tone(EDGE))
            .rounded(px(10.))
            .shadow_lg()
            .occlude()
            .text_size(px(13.))
            .line_height(px(18.))
            .on_mouse_down(MouseButton::Left, |_, w, cx| {
                cx.stop_propagation();
                w.prevent_default();
            });
        let choices = self.commands();
        if choices.is_empty() {
            menu = menu.child(dim("No matching blocks").p(px(8.)));
        }
        for (i, (symbol, name, action)) in choices.into_iter().enumerate() {
            menu = menu.child(
                row()
                    .id(("command", i))
                    .debug_selector(|| format!("choose-{i}"))
                    .h(px(30.))
                    .rounded(px(6.))
                    .gap(px(8.))
                    .px(px(7.))
                    .cursor_pointer()
                    .when(self.menu == Some(i), |s| s.bg(tone(SELECTED)))
                    .on_mouse_move(cx.listener(move |v, _, _, cx| {
                        if v.menu != Some(i) {
                            v.menu = Some(i);
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |v, _, w, cx| v.choose(action, w, cx)))
                    .child(
                        row()
                            .justify_center()
                            .w(px(22.))
                            .text_color(tone(MUTED))
                            .child(match action {
                                commands::Command::Duplicate => icon("copy").into_any_element(),
                                commands::Command::Delete => icon("delete").into_any_element(),
                                commands::Command::Turn(Kind::Bullet) => {
                                    icon("bullets").into_any_element()
                                }
                                commands::Command::Turn(Kind::Task(_)) => {
                                    icon("task").into_any_element()
                                }
                                commands::Command::Turn(Kind::Quote) => {
                                    icon("quote").into_any_element()
                                }
                                commands::Command::Turn(Kind::Code) => {
                                    icon("code").into_any_element()
                                }
                                commands::Command::Turn(Kind::Divider) => {
                                    icon("minus").into_any_element()
                                }
                                _ => div().child(symbol).into_any_element(),
                            }),
                    )
                    .child(name),
            );
        }
        deferred(anchored().child(menu)).with_priority(2)
    }
}

impl Markdown {
    pub(super) fn format_inline(&mut self, marker: &str, w: &mut Window, cx: &mut ContextMd) {
        let Some(edit) = &self.editing else { return };
        edit.input.update(cx, |s, cx| {
            let r = s.selected_text_range(false, w, cx).unwrap().range;
            let t = s.text();
            let a = t.offset_utf16_to_offset(r.start);
            let b = t.offset_utf16_to_offset(r.end);
            let text = s.value();
            let selected = &text[a..b];
            let value = if let Some(inner) = selected
                .strip_prefix(marker)
                .and_then(|s| s.strip_suffix(marker))
            {
                inner.to_owned()
            } else {
                format!("{marker}{selected}{marker}")
            };
            s.replace_text_in_range(Some(r), &value, w, cx);
            if a == b {
                s.set_cursor_position(s.text().offset_to_position(a + marker.len()), w, cx);
            }
        })
    }

    pub(super) fn format_bar(&self, cx: &mut ContextMd) -> impl IntoElement {
        let mut bar = row()
            .p(px(4.))
            .bg(tone(MENU))
            .rounded(px(8.))
            .border_1()
            .border_color(tone(EDGE))
            .shadow_lg()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, w, cx| {
                w.prevent_default();
                cx.stop_propagation();
            });
        for (marker, label, tip) in [
            ("**", "B", "Bold   ⌘B"),
            ("*", "I", "Italic   ⌘I"),
            ("~~", "S", "Strikethrough"),
            ("`", "<>", "Inline code"),
        ] {
            bar = bar.child(
                row()
                    .id(tip)
                    .debug_selector(|| format!("format-{label}"))
                    .w(px(32.))
                    .h(px(26.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .justify_center()
                    .text_size(px(14.))
                    .line_height(px(18.))
                    .text_color(tone(INK))
                    .when(label == "B", |s| s.font_weight(FontWeight::BOLD))
                    .when(label == "I", |s| s.italic())
                    .hover(|s| s.bg(tone(HOVER)))
                    .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
                    .child(div().when(label == "S", |s| s.line_through()).child(label))
                    .on_click(cx.listener(move |v, _, w, cx| v.format_inline(marker, w, cx))),
            );
        }
        deferred(anchored().anchor(Corner::BottomLeft).child(bar)).with_priority(2)
    }
}
