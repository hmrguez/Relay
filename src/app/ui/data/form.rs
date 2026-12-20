use super::*;
impl Ide {
    pub(in crate::app::ui) fn source_form(&self, f: &connections::Form, cx: &Cx) -> Div {
        let pg = f.kind == Kind::Postgres;
        let labels: &[&str] = if pg {
            &[
                "Name", "Host", "Port", "User", "Database", "SSL mode", "Password",
            ]
        } else {
            &[
                "Name",
                "Endpoint URL",
                "Region",
                "AWS profile",
                "Bucket",
                "Root prefix",
            ]
        };
        let mut fields = col()
            .px(px(16.))
            .rounded(px(11.))
            .bg(tone(MENU))
            .border_1()
            .border_color(tone(EDGE));
        for (i, label) in labels.iter().enumerate() {
            fields = fields.child(
                row()
                    .h(px(43.))
                    .gap(px(14.))
                    .when(i > 0, |d| d.border_t_1().border_color(tone(EDGE)))
                    .child(div().w(px(130.)).child(*label))
                    .child(
                        row()
                            .flex_1()
                            .h(px(30.))
                            .bg(tone(RAISED))
                            .border_1()
                            .border_color(tone(EDGE))
                            .in_focus(|d| d.border_color(tone(LINK)))
                            .rounded(px(8.))
                            .px(px(9.))
                            .child(
                                Input::new(&f.fields[i])
                                    .appearance(false)
                                    .p_0()
                                    .bordered(false)
                                    .text_size(px(13.)),
                            ),
                    ),
            );
        }
        let dialog = panel()
            .track_focus(&f.focus)
            .tab_group()
            .w(px(588.))
            .p(px(22.))
            .gap(px(14.))
            .bg(tone(RAISED))
            .border_color(tone(EDGE))
            .shadow_lg()
            .child(
                row()
                    .gap(px(9.))
                    .child(icon(if pg { "db" } else { "inbox" }).size(px(19.)))
                    .child(
                        heading(if pg {
                            "PostgreSQL connection"
                        } else {
                            "S3 connection"
                        })
                        .text_size(px(18.))
                        .line_height(px(25.)),
                    )
                    .child(spacer())
                    .child(
                        tool(
                            "close",
                            "Close connection settings",
                            A::Data(SourceAction::Cancel),
                            cx,
                        )
                        .track_focus(&f.close),
                    ),
            )
            .child(fields)
            .child(dim(if pg {
                "The password stays in memory. Leave it blank to use .pgpass."
            } else {
                "Relay uses AWS CLI credentials. Leave the endpoint blank for AWS."
            }))
            .when(!f.feedback.is_empty(), |d| {
                d.child(
                    div()
                        .id("test-feedback")
                        .max_h(px(40.))
                        .overflow_y_scroll()
                        .whitespace_normal()
                        .text_color(tone(MUTED))
                        .child(f.feedback.clone()),
                )
            })
            .child(
                row()
                    .gap(px(8.))
                    .child(button(
                        "test-conn",
                        "Test connection",
                        A::Data(SourceAction::Save(true)),
                        cx,
                    ))
                    .child(spacer())
                    .child(button(
                        "cancel-conn",
                        "Cancel",
                        A::Data(SourceAction::Cancel),
                        cx,
                    ))
                    .child(
                        button(
                            "save-conn",
                            "Save connection",
                            A::Data(SourceAction::Save(false)),
                            cx,
                        )
                        .track_focus(&f.save)
                        .bg(tone(ACCENT))
                        .text_color(tone(ON_ACCENT)),
                    ),
            );
        backdrop().child(appear(cx, "connection", dialog))
    }
}
