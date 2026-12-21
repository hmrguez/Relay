use super::*;
impl Documentation {
    pub(in crate::app::ui) fn view(
        &self,
        window: &mut Window,
        cx: &mut Cx,
    ) -> Option<impl IntoElement + use<>> {
        let card = self.card.as_ref()?;
        let up = card.origin.y > window.viewport_size().height / 2.;
        let pos = card.origin + point(px(-12.), px(if up { -16. } else { 16. }));
        let body = TextView::markdown("doc-body", card.body.clone(), window, cx)
            .style(
                TextViewStyle::default()
                    .paragraph_gap(rems(0.65))
                    .heading_font_size(|_, _| px(16.))
                    .code_block(
                        StyleRefinement::default()
                            .rounded(px(7.))
                            .bg(tone(EDITOR))
                            .p(px(10.))
                            .font_family(Theme::global(cx).mono_font_family.clone())
                            .text_size(px(14.))
                            .line_height(px(22.)),
                    ),
            )
            // Let the scroll container measure the full Markdown height.
            .h_auto()
            .selectable(true);
        let bounds = card.bounds.clone();
        let popup = col()
            .w(px(cx.global::<Preferences>().behavior.doc_width.into()))
            .rounded(px(12.))
            .bg(tone(MENU))
            .shadow_lg()
            .border_1()
            .border_color(tone(EDGE))
            .occlude()
            .child(
                canvas(move |b, _, _| bounds.set(b), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            )
            .child(
                row()
                    .px(px(14.))
                    .h(px(38.))
                    .gap(px(8.))
                    .flex_none()
                    .border_b_1()
                    .border_color(tone(EDGE))
                    .child(file_icon(&card.path))
                    .child(heading("Documentation"))
                    .child(spacer())
                    .map(|d| {
                        let key = if card.pinned {
                            "esc".into()
                        } else {
                            hint(&A::Editor(EditorAction::Documentation), cx)
                        };
                        d.when(!key.is_empty(), |d| d.child(keycap(key)))
                    }),
            )
            .child(
                div()
                    .id("doc-scroll")
                    .max_h(px(
                        (f32::from(window.viewport_size().height) * 0.43 - 38.).min(370.)
                    ))
                    .overflow_y_scroll()
                    .track_scroll(&card.scroll)
                    .px(px(15.))
                    .py(px(12.))
                    .whitespace_normal()
                    .text_size(px(14.))
                    .line_height(px(22.))
                    .text_color(tone(INK))
                    .child(body),
            )
            .on_mouse_down_out(cx.listener(|v, _, _, cx| {
                v.editor.docs.dismiss(cx);
            }));
        Some(
            anchored()
                .anchor(if up {
                    Corner::BottomLeft
                } else {
                    Corner::TopLeft
                })
                .position(pos)
                .snap_to_window_with_margin(px(10.))
                .child(appear(cx, "docs", popup)),
        )
    }
}
