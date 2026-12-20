use super::*;
use sources::Kind;
impl Ide {
    pub(super) fn source_form(&self, f: &connections::Form, cx: &Cx) -> Div {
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
    pub(super) fn db_panel(&self, width: f32, cx: &Cx) -> Div {
        let add = A::Pick(Picker::Sources);
        let bucket = self.source().is_some_and(|s| s.kind == Kind::S3);
        let mut tools = strip()
            .id(("data-strip", self.picker.mode.is_some() as usize))
            .child(heading("Data"))
            .child(spacer())
            .child(tool(
                "folder-open",
                "Connect SQLite",
                A::Sql(DatabaseAction::Connect),
                cx,
            ))
            .child(tool("plus", "New Data Source", add.clone(), cx));
        if bucket {
            tools = tools.child(tool(
                "arrow-up",
                "Upload File…",
                A::Data(SourceAction::Upload),
                cx,
            ))
        } else if self.console.db.is_some() || self.source().is_some() {
            tools = tools.child(tool(
                "square-terminal",
                "Query Console",
                A::Data(SourceAction::Console),
                cx,
            ))
        }
        let mut panel = panel().w(px(width)).flex_none().h_full().child(
            tools
                .child(tool(
                    "refresh",
                    "Refresh Data Source",
                    A::Data(SourceAction::Refresh),
                    cx,
                ))
                .child(tool("panel-right-close", "Hide Database", A::Db, cx)),
        );
        if self.settings.databases.is_empty() && self.settings.sources.is_empty() {
            return panel.child(
                col()
                    .flex_1()
                    .justify_center()
                    .items_center()
                    .gap(px(9.))
                    .child(icon("db").size(px(32.)).mb(px(5.)))
                    .child(heading("No data sources"))
                    .child(
                        div()
                            .text_color(tone(MUTED))
                            .child("SQLite, PostgreSQL or S3")
                            .text_size(px(12.)),
                    )
                    .child(
                        button("add-data", "Add data source", add, cx)
                            .mt(px(6.))
                            .child(keycap(hint(&A::Pick(Picker::Sources), cx))),
                    ),
            );
        }
        if !self.data.feedback.is_empty() {
            panel = panel.child(
                div()
                    .id("source-status")
                    .overflow_y_scroll()
                    .max_h(px(96.))
                    .p(px(8.))
                    .whitespace_normal()
                    .text_color(tone(WARNING))
                    .child(self.data.feedback.clone()),
            )
        }
        let mut list = col()
            .id("connections")
            .flex_1()
            .overflow_y_scroll()
            .p(px(8.));
        for (i, s) in self.settings.sources.iter().enumerate() {
            let active = self.data.active == Some(i);
            let pg = s.kind == Kind::Postgres;
            list = list.child(
                click(("source", i), A::Data(SourceAction::Open(i)), cx)
                    .group("source")
                    .h(px(29.))
                    .flex_none()
                    .gap(px(7.))
                    .when(active, |d| d.bg(tone(SELECTED)))
                    .child(
                        icon(if active {
                            "chevron-down"
                        } else {
                            "chevron-right"
                        })
                        .size(px(13.)),
                    )
                    .child(
                        icon(if pg { "db" } else { "inbox" }).text_color(tone(if pg {
                            LINK
                        } else {
                            WARNING
                        })),
                    )
                    .child(div().truncate().child(s.name.clone()))
                    .child(dim(s.database.clone()).flex_1())
                    .child(
                        click(
                            ("edit-source", i),
                            A::Data(SourceAction::Form(s.kind, Some(i))),
                            cx,
                        )
                        .child(icon("settings"))
                        .tooltip(|w, cx| Tooltip::new("Data Source Properties").build(w, cx)),
                    )
                    .child(
                        click(("forget-source", i), A::Data(SourceAction::Forget(i)), cx)
                            .child(icon("close"))
                            .invisible()
                            .group_hover("source", |d| d.visible())
                            .tooltip(|w, cx| {
                                Tooltip::new("Remove connection from Relay").build(w, cx)
                            }),
                    ),
            );
            if !active {
                continue;
            }
            if pg {
                let mut schema = String::new();
                for (j, t) in self.data.schema.iter().enumerate() {
                    if t.len() < 3 {
                        continue;
                    }
                    let folded = self.data.collapsed.contains(&t[0]);
                    if t[0] != schema {
                        schema = t[0].clone();
                        list = list.child(
                            click(
                                ("schema", j),
                                A::Data(SourceAction::Schema(schema.clone())),
                                cx,
                            )
                            .pl(px(19.))
                            .gap(px(7.))
                            .h(px(29.))
                            .flex_none()
                            .child(icon(if folded {
                                "chevron-right"
                            } else {
                                "chevron-down"
                            }))
                            .child(icon("folder"))
                            .child(schema.clone()),
                        )
                    }
                    if folded {
                        continue;
                    }
                    let sql = format!(
                        "SELECT * FROM {}.{} LIMIT 200",
                        sources::quote(&schema),
                        sources::quote(&t[1])
                    );
                    let columns = format!(
                        "SELECT column_name, data_type, is_nullable, column_default FROM information_schema.columns WHERE table_schema = '{}' AND table_name = '{}' ORDER BY ordinal_position",
                        schema.replace('\'', "''"),
                        t[1].replace('\'', "''")
                    );
                    list = list.child(
                        click(("relation", j), A::Data(SourceAction::Preview(sql)), cx)
                            .pl(px(56.))
                            .gap(px(7.))
                            .h(px(29.))
                            .flex_none()
                            .child(
                                icon(if t[2] == "VIEW" { "eye" } else { "frame" })
                                    .text_color(tone(LINK)),
                            )
                            .child(div().truncate().flex_1().child(t[1].clone()))
                            .child(
                                click(("columns", j), A::Data(SourceAction::Preview(columns)), cx)
                                    .child(icon("inspector").size(px(14.)))
                                    .tooltip(|w, cx| Tooltip::new("Columns").build(w, cx)),
                            ),
                    );
                }
            } else {
                list = list.child(
                    click(
                        "bucket-root",
                        A::Data(SourceAction::Folder(s.mode.clone())),
                        cx,
                    )
                    .gap(px(7.))
                    .h(px(29.))
                    .pl(px(24.))
                    .flex_none()
                    .child(icon("folder-open"))
                    .child(dim(s.database.clone())),
                );
                for (j, key) in self.data.folders.iter().enumerate() {
                    let rel = key
                        .strip_prefix(&s.mode)
                        .unwrap_or(key)
                        .strip_suffix('/')
                        .unwrap_or(key);
                    let depth = rel.matches('/').count().min(6);
                    let label = rel
                        .rsplit('/')
                        .next()
                        .filter(|s| !s.is_empty())
                        .unwrap_or("/");
                    let open = self.data.prefix.starts_with(key);
                    list = list.child(
                        click(
                            ("prefix", j),
                            A::Data(SourceAction::Folder(key.clone())),
                            cx,
                        )
                        .gap(px(7.))
                        .h(px(29.))
                        .pl(px(44. + 16. * depth as f32))
                        .flex_none()
                        .when(&self.data.prefix == key, |d| d.bg(tone(HOVER)))
                        .child(
                            icon(if open { "folder-open" } else { "folder" })
                                .when(open, |i| i.text_color(tone(WARNING))),
                        )
                        .child(div().truncate().child(label.to_owned())),
                    );
                }
            }
        }
        for (i, p) in self.settings.databases.iter().enumerate() {
            let active = self.console.db.as_ref() == Some(p);
            list = list.child(
                click(("db", i), A::Sql(DatabaseAction::Open(p.clone())), cx)
                    .h(px(29.))
                    .flex_none()
                    .gap(px(7.))
                    .child(icon(if active {
                        "chevron-down"
                    } else {
                        "chevron-right"
                    }))
                    .child(icon("db"))
                    .child(div().truncate().flex_1().child(name(p)))
                    .child(
                        click(
                            ("forget-db", i),
                            A::Sql(DatabaseAction::Forget(p.clone())),
                            cx,
                        )
                        .child(icon("close")),
                    ),
            );
            if active {
                for (j, t) in self.console.tables.iter().enumerate() {
                    list = list.child(
                        click(("table", j), A::Sql(DatabaseAction::Preview(t.clone())), cx)
                            .h(px(29.))
                            .pl(px(37.))
                            .gap(px(6.))
                            .flex_none()
                            .child(icon("frame").text_color(tone(LINK)))
                            .child(div().truncate().child(t.clone())),
                    )
                }
            }
        }
        panel.child(list)
    }

    pub(super) fn objects(&self, s: &sources::Source, cx: &Cx) -> Div {
        let prefix = &self.data.prefix;
        let mut bar = strip().child(icon("inbox")).child(
            click(
                "root-prefix",
                A::Data(SourceAction::Folder(s.mode.clone())),
                cx,
            )
            .h(px(26.))
            .child(div().truncate().child(s.database.clone())),
        );
        if prefix != &s.mode {
            let up = prefix
                .trim_end_matches('/')
                .rsplit_once('/')
                .map_or("", |(parent, _)| &prefix[..parent.len() + 1]);
            let up = if up.starts_with(&s.mode) { up } else { &s.mode };
            bar = bar
                .child(icon("chevron-right").size(px(12.)))
                .child(dim(prefix.clone()))
                .child(tool(
                    "arrow-up",
                    "Parent folder",
                    A::Data(SourceAction::Folder(up.into())),
                    cx,
                ));
        }
        let items = &self.data.listing.items;
        let mut list = col().id("objects").flex_1().overflow_y_scroll().p(px(8.));
        for (i, (key, size, folder)) in items.iter().enumerate() {
            let is_folder = *folder;
            let uri = format!("s3://{}/{}", s.database, key);
            let name = key
                .strip_prefix(prefix)
                .unwrap_or(key)
                .trim_end_matches('/')
                .to_owned();
            let action = if *folder {
                SourceAction::Folder(key.clone())
            } else {
                SourceAction::Download(key.clone())
            };
            list = list.child(
                click(("object", i), A::Data(action), cx)
                    .h(px(38.))
                    .px(px(10.))
                    .gap(px(10.))
                    .flex_none()
                    .child(if *folder {
                        row().child(icon("folder").text_color(tone(WARNING)))
                    } else {
                        file_icon(Path::new(&name))
                    })
                    .child(div().truncate().flex_1().child(name))
                    .child(dim(size.clone()).text_size(px(12.)))
                    .child(
                        keyboard_control(row().id(("copy-uri", i)))
                            .size(px(26.))
                            .justify_center()
                            .rounded(px(7.))
                            .hover(|d| d.bg(tone(SELECTED)))
                            .child(icon("copy"))
                            .tooltip(|w, cx| Tooltip::new("Copy S3 URI").build(w, cx))
                            .on_click(cx.listener(move |v, _, _, cx| {
                                cx.stop_propagation();
                                cx.write_to_clipboard(ClipboardItem::new_string(uri.clone()));
                                v.status = "S3 URI copied".into();
                                cx.notify()
                            })),
                    )
                    .child(icon(if *folder {
                        "chevron-right"
                    } else {
                        "arrow-down"
                    }))
                    .tooltip(move |w, cx| {
                        Tooltip::new(if is_folder {
                            "Open folder"
                        } else {
                            "Download object"
                        })
                        .build(w, cx)
                    }),
            );
        }
        if items.is_empty() {
            list = list.child(
                div()
                    .whitespace_normal()
                    .p(px(12.))
                    .text_color(tone(MUTED))
                    .child(if self.data.feedback.is_empty() {
                        "This folder is empty".into()
                    } else {
                        self.data.feedback.clone()
                    }),
            );
        }
        if self.data.listing.next.is_some() {
            list = list.child(button(
                "more-objects",
                "Load more",
                A::Data(SourceAction::More),
                cx,
            ))
        }
        panel()
            .flex_1()
            .child(
                bar.child(spacer())
                    .child(tool(
                        "refresh",
                        "Reload objects",
                        A::Data(SourceAction::Refresh),
                        cx,
                    ))
                    .child(tool(
                        "upload",
                        "Upload object",
                        A::Data(SourceAction::Upload),
                        cx,
                    )),
            )
            .child(
                row()
                    .px(px(16.))
                    .h(px(34.))
                    .flex_none()
                    .gap(px(8.))
                    .bg(tone(RAISED))
                    .child(heading("Objects"))
                    .child(dim(items.len().to_string()))
                    .child(spacer())
                    .child(dim("Size"))
                    .child(div().w(px(64.))),
            )
            .child(list)
    }
}
