use super::*;
impl Ide {
    pub(in crate::app::ui) fn dialog_view(&self, d: &Dialog, cx: &Cx) -> Div {
        if let Body::Run(f) = &d.body {
            return self.run_form(d, f, cx);
        }
        let info = d.body.copy();
        let git = matches!(d.body, Body::Git(_));
        let content = panel()
            .w(px(440.))
            .bg(tone(RAISED))
            .border_color(tone(EDGE))
            .shadow_lg()
            .track_focus(&d.focus)
            .tab_group()
            .child(
                row()
                    .px(px(18.))
                    .pt(px(16.))
                    .gap(px(8.))
                    .child(
                        icon(match &d.body {
                            Body::Git(op) => action_icons::operation(op),
                            Body::RetrySession(..) => "agents",
                            Body::Discard(_) => "delete",
                            _ => "upload",
                        })
                        .size(px(16.)),
                    )
                    .child(heading(info.title).text_size(px(17.)).line_height(px(23.)))
                    .child(spacer())
                    .child(
                        control("dismiss-dialog", cx, |v, w, cx| {
                            v.close_dialog(false, w, cx)
                        })
                        .tab_stop(false)
                        .size(px(26.))
                        .justify_center()
                        .child(icon("close")),
                    ),
            )
            .child(
                col()
                    .id("dialog-info")
                    .overflow_y_scroll()
                    .max_h(px(240.))
                    .px(px(20.))
                    .pt(px(10.))
                    .pb(px(18.))
                    .gap(px(12.))
                    .child(
                        div()
                            .whitespace_normal()
                            .line_height(px(20.))
                            .text_color(tone(INK))
                            .child(info.description),
                    )
                    .when(git, |d| {
                        d.child(
                            row()
                                .gap(px(6.))
                                .text_size(px(12.))
                                .text_color(tone(MUTED))
                                .child(folder_icon(&self.root))
                                .child(dim(name(&self.root)))
                                .child(icon("chevron-right").size(px(12.)))
                                .child(dim(self.branch.clone())),
                        )
                    }),
            )
            .child(d.actions(info.accept, info.caution, cx));
        backdrop().child(appear(cx, "confirm", content))
    }
}
impl Dialog {
    fn actions(&self, label: &'static str, caution: bool, cx: &Cx) -> Div {
        row()
            .flex_none()
            .px(px(16.))
            .py(px(12.))
            .gap(px(8.))
            .border_t_1()
            .border_color(tone(EDGE))
            .child(spacer())
            .child(
                control("cancel-dialog", cx, |v, w, cx| v.close_dialog(false, w, cx))
                    .track_focus(&self.cancel)
                    .px(px(11.))
                    .h(px(30.))
                    .child("Cancel"),
            )
            .child(
                button_control(row().id("accept-dialog"))
                    .cursor_pointer()
                    .rounded(px(7.))
                    .active(|d| d.opacity(0.7))
                    .on_click(cx.listener(|v, _, w, cx| {
                        cx.stop_propagation();
                        v.close_dialog(true, w, cx)
                    }))
                    .track_focus(&self.accept)
                    .h(px(30.))
                    .px(px(12.))
                    .gap(px(8.))
                    .bg(tone(ACCENT))
                    .text_color(tone(ON_ACCENT))
                    .when(caution, |d| {
                        d.bg(Hsla::from(tone(DANGER)).opacity(0.13))
                            .text_color(tone(DANGER))
                    })
                    .hover(|d| d.opacity(0.86))
                    .child(label)
                    .child(div().text_size(px(12.)).opacity(0.82).child(if caution {
                        "⌘↵"
                    } else {
                        "↵"
                    })),
            )
    }
}
