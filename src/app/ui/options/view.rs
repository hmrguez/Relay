use super::*;
impl Ide {
    pub(in crate::app::ui) fn options_view(&self, w: &Window, cx: &Cx) -> Div {
        let o = &self.options;
        let width = (f32::from(w.viewport_size().width) - 44.).min(1020.);
        let height = (f32::from(w.viewport_size().height) - 68.).min(802.);
        let top = if height < 560. {
            22.
        } else if height < 790. {
            32.
        } else {
            48.
        };
        let footer = if height < 670. { 54. } else { 68. };
        let nav = self.settings_sidebar(width, height, cx);
        let content = match o.section {
            Section::Appearance => self.appearance(height - top - footer - 2., cx),
            Section::Languages => self.languages(cx),
            Section::Keys => self.shortcuts(cx),
            section => self.settings_page(section, cx),
        };
        let body = col()
            .h_full()
            .flex_1()
            .px(px(if width > 900. { 54. } else { 25. }))
            .pt(px(top))
            .child(content)
            .child(
                row()
                    .h(px(footer))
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
                            } else if o.section == Section::Appearance
                                && o.message.is_empty()
                                && Theme::global(cx).mono_font_family != o.draft.font.family()
                            {
                                format!(
                                    "{} is unavailable. Using {}.",
                                    o.draft.font.family(),
                                    Theme::global(cx).mono_font_family
                                )
                            } else {
                                o.message.clone()
                            }),
                    )
                    .child(
                        control("discard", cx, |v, w, cx| v.options_close(false, w, cx))
                            .track_focus(&o.discard_focus)
                            .map(cancel),
                    )
                    .child(
                        plain_control("apply", cx, |v, w, cx| v.options_close(true, w, cx))
                            .debug_selector(|| "save-settings".into())
                            .map(primary)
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
