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
        let mut fields = form_fields();
        for (i, label) in labels.iter().enumerate() {
            fields = fields.child(form_row(i, label, &f.fields[i], false, cx));
        }
        let dialog = form_panel(588., &f.focus)
            .child(
                row()
                    .gap(px(9.))
                    .child(icon(if pg { "db" } else { "bucket" }).size(px(19.)))
                    .child(
                        heading(if pg {
                            "PostgreSQL connection"
                        } else {
                            "S3 connection"
                        })
                        .text_size(px(17.))
                        .line_height(px(23.)),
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
            .child(if pg && f.credential_id.is_some() {
                row()
                    .child(dim("Leave blank to keep the saved Keychain password."))
                    .child(spacer())
                    .child(
                        button(
                            "clear-password",
                            "Clear password",
                            A::Data(SourceAction::ClearPassword),
                            cx,
                        )
                        .debug_selector(|| "clear-password".into()),
                    )
            } else if pg {
                dim("Passwords are saved in macOS Keychain. Leave blank for .pgpass.")
            } else {
                dim("Relay uses AWS CLI credentials. Leave the endpoint blank for AWS.")
            })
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
                    .child(click("cancel-conn", A::Data(SourceAction::Cancel), cx).map(cancel))
                    .child(
                        primary_button(
                            "save-conn",
                            "Save connection",
                            A::Data(SourceAction::Save(false)),
                            cx,
                        )
                        .track_focus(&f.save),
                    ),
            );
        backdrop().child(appear(cx, "connection", dialog))
    }
}
