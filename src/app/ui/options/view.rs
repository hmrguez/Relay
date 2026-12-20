use super::*;
impl Ide {
    pub(in crate::app::ui) fn options_view(&self, w: &Window, cx: &Cx) -> Div {
        let o = &self.options;
        let width = (f32::from(w.viewport_size().width) - 44.).min(1020.);
        let height = (f32::from(w.viewport_size().height) - 68.).min(802.);
        let nav = self.settings_sidebar(width, height, cx);
        let content = match o.section {
            Section::Appearance => self.appearance(height, cx),
            Section::General => self.general(cx),
            Section::Languages => self.languages(cx),
            Section::Keys => self.shortcuts(cx),
        };
        let body = col()
            .h_full()
            .flex_1()
            .px(px(if width > 900. { 54. } else { 25. }))
            .pt(px(if height < 790. { 32. } else { 48. }))
            .child(content)
            .child(
                row()
                    .h(px(if height < 670. { 54. } else { 68. }))
                    .flex_none()
                    .gap(px(9.))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(12.))
                            .whitespace_normal()
                            .text_color(tone(WARNING))
                            .child(if o.section == Section::Appearance && !o.color.valid(cx) {
                                "Enter a six-digit hex color.".into()
                            } else {
                                o.message.clone()
                            }),
                    )
                    .child(
                        control("discard", cx, |v, w, cx| v.options_close(false, w, cx))
                            .h(px(30.))
                            .px(px(12.))
                            .child("Cancel"),
                    )
                    .child(
                        control("apply", cx, |v, w, cx| v.options_close(true, w, cx))
                            .h(px(30.))
                            .px(px(14.))
                            .bg(tone(ACCENT))
                            .text_color(tone(ON_ACCENT))
                            .child("Save changes"),
                    ),
            );
        let dialog = row()
            .relative()
            .tab_group()
            .track_focus(&o.focus)
            .w(px(width))
            .h(px(height))
            .rounded(px(13.))
            .border_1()
            .border_color(tone(EDGE))
            .bg(tone(RAISED))
            .overflow_hidden()
            .shadow_lg()
            .child(nav)
            .child(body)
            .child(
                control("close-settings", cx, |v, w, cx| {
                    v.options_close(false, w, cx)
                })
                .track_focus(&o.close_focus)
                .absolute()
                .top(px(12.))
                .right(px(12.))
                .p(px(6.))
                .child(icon("close")),
            );
        backdrop().child(appear(cx, "preferences", dialog))
    }
}
