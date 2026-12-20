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
        let mut fields = col().gap(px(8.)).p(px(16.)).flex_1();
        for (i, label) in labels.iter().enumerate() {
            fields = fields.child(
                row()
                    .gap(px(10.))
                    .child(div().w(px(100.)).child(*label))
                    .child(
                        div()
                            .flex_1()
                            .child(Input::new(&f.fields[i]).text_size(px(13.))),
                    ),
            )
        }
        let dialog = panel()
            .w(px(625.))
            .bg(rgb(LINE))
            .border_1()
            .border_color(rgb(0x505257))
            .shadow_lg()
            .child(
                row()
                    .h(px(36.))
                    .justify_center()
                    .child(heading("Data Sources and Drivers")),
            )
            .child(
                row()
                    .items_start()
                    .bg(rgb(BG))
                    .child(
                        col().w(px(144.)).p(px(8.)).child(
                            row()
                                .p(px(6.))
                                .gap(px(6.))
                                .rounded(px(4.))
                                .bg(rgb(BLUE))
                                .child(icon(if pg { "db" } else { "inbox" }))
                                .child(if pg { "PostgreSQL" } else { "Amazon S3" }),
                        ),
                    )
                    .child(
                        fields
                            .border_l_1()
                            .border_color(rgb(LINE))
                            .child(
                                dim(if pg {
                                    "Password stays in memory. Leave blank for .pgpass."
                                } else {
                                    "Leave endpoint blank for AWS. Uses AWS CLI credentials."
                                })
                                .text_size(px(12.)),
                            )
                            .child(
                                row()
                                    .gap(px(9.))
                                    .child(button(
                                        "test-conn",
                                        "Test Connection",
                                        A::Data(D::Save(true)),
                                        cx,
                                    ))
                                    .child(
                                        dim(f.feedback.clone())
                                            .whitespace_normal()
                                            .max_h(px(65.))
                                            .flex_1(),
                                    ),
                            ),
                    ),
            )
            .child(
                row()
                    .h(px(44.))
                    .gap(px(7.))
                    .px(px(14.))
                    .justify_end()
                    .child(button("cancel-conn", "Cancel", A::Data(D::Cancel), cx))
                    .child(
                        button("save-conn", "OK", A::Data(D::Save(false)), cx)
                            .px(px(24.))
                            .bg(rgb(0x3574d9)),
                    ),
            );
        div()
            .absolute()
            .inset_0()
            .flex()
            .justify_center()
            .items_center()
            .occlude()
            .bg(rgba(0x00000055))
            .child(dialog)
    }
    pub(super) fn db_panel(&self, w: &Window, cx: &Cx) -> Div {
        let add = A::Pick(Picker::Sources);
        let width = (f32::from(w.viewport_size().width)
            - if self.panel == Panel::Hidden {
                460.
            } else {
                770.
            })
        .clamp(245., 458.);
        let bucket = self.source().is_some_and(|s| s.kind == Kind::S3);
        let mut tools = row()
            .flex_none()
            .h(px(30.))
            .gap(px(2.))
            .px(px(6.))
            .child(tool("plus", "New Data Source", add.clone(), cx))
            .child(tool("folder-open", "Connect SQLite", A::Connect, cx))
            .child(tool(
                "refresh",
                "Refresh Data Source",
                A::Data(D::Refresh),
                cx,
            ));
        if bucket {
            tools = tools.child(tool("arrow-up", "Upload File…", A::Data(D::Upload), cx))
        } else if self.db.is_some() || self.source().is_some() {
            tools = tools.child(tool(
                "square-terminal",
                "Query Console",
                A::Data(D::Console),
                cx,
            ))
        }
        let mut panel = panel()
            .w(px(width))
            .flex_none()
            .h_full()
            .ml(px(3.))
            .child(
                row()
                    .h(px(32.))
                    .gap(px(3.))
                    .px(px(12.))
                    .flex_none()
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .child(heading("Database"))
                    .child(spacer())
                    .child(tool("target", "Refresh Schema", A::Data(D::Refresh), cx))
                    .child(tool("ellipsis-vertical", "Data Sources", add.clone(), cx))
                    .child(tool("minus", "Hide Database", A::Db, cx)),
            )
            .child(tools);
        if self.settings.databases.is_empty() && self.settings.sources.is_empty() {
            return panel.child(col().h(relative(0.29))).child(
                col()
                    .gap(px(4.))
                    .items_center()
                    .child(div().text_color(rgb(MUTED)).child("No data sources"))
                    .child(
                        click("add-data", add, cx)
                            .text_color(rgb(0x76a6ed))
                            .child("Create data source…")
                            .child(dim("  (⌃↵)")),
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
                    .text_color(rgb(0xd0a47c))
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
                click(("source", i), A::Data(D::Open(i)), cx)
                    .group("source")
                    .h(px(23.))
                    .flex_none()
                    .gap(px(5.))
                    .when(active, |d| d.bg(rgb(HOVER)))
                    .child(
                        icon(if active {
                            "chevron-down"
                        } else {
                            "chevron-right"
                        })
                        .size(px(13.)),
                    )
                    .child(icon(if pg { "db" } else { "inbox" }).text_color(rgb(if pg {
                        0x69a3d8
                    } else {
                        0xd89049
                    })))
                    .child(div().truncate().child(s.name.clone()))
                    .child(dim(s.database.clone()).flex_1())
                    .child(
                        click(("edit-source", i), A::Data(D::Form(s.kind, Some(i))), cx)
                            .child(icon("settings"))
                            .tooltip(|w, cx| Tooltip::new("Data Source Properties").build(w, cx)),
                    )
                    .child(
                        click(("forget-source", i), A::Data(D::Forget(i)), cx)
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
                            click(("schema", j), A::Data(D::Schema(schema.clone())), cx)
                                .pl(px(19.))
                                .gap(px(5.))
                                .h(px(23.))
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
                        click(("relation", j), A::Data(D::Preview(sql)), cx)
                            .pl(px(56.))
                            .gap(px(5.))
                            .h(px(23.))
                            .flex_none()
                            .child(
                                icon(if t[2] == "VIEW" { "eye" } else { "frame" })
                                    .text_color(rgb(0x6daee0)),
                            )
                            .child(div().truncate().flex_1().child(t[1].clone()))
                            .child(
                                click(("columns", j), A::Data(D::Preview(columns)), cx)
                                    .child(dim("Columns")),
                            ),
                    );
                }
            } else {
                let pre = &self.data.prefix;
                if pre != &s.mode {
                    let up = pre
                        .trim_end_matches('/')
                        .rsplit_once('/')
                        .map_or(String::new(), |(a, _)| format!("{a}/"));
                    list = list.child(
                        click(
                            "s3-up",
                            A::Data(D::Folder(if up.starts_with(&s.mode) {
                                up
                            } else {
                                s.mode.clone()
                            })),
                            cx,
                        )
                        .pl(px(22.))
                        .gap(px(6.))
                        .h(px(24.))
                        .flex_none()
                        .child(icon("arrow-up"))
                        .child(dim(pre.clone())),
                    )
                }
                for (j, (key, size, dir)) in self.data.listing.items.iter().enumerate() {
                    let a = if *dir {
                        D::Folder(key.clone())
                    } else {
                        D::Download(key.clone())
                    };
                    list = list.child(
                        click(("obj", j), A::Data(a), cx)
                            .pl(px(32.))
                            .gap(px(6.))
                            .h(px(23.))
                            .flex_none()
                            .child(icon(if *dir { "folder" } else { "file" }))
                            .child(
                                div()
                                    .truncate()
                                    .flex_1()
                                    .child(key.strip_prefix(pre).unwrap_or(key).to_owned()),
                            )
                            .child(dim(size.clone()))
                            .when(!*dir, |d| d.child(icon("arrow-down"))),
                    );
                }
                if self.data.listing.next.is_some() {
                    list = list.child(button("s3-next", "Load More…", A::Data(D::More), cx))
                }
            }
        }
        for (i, p) in self.settings.databases.iter().enumerate() {
            let active = self.db.as_ref() == Some(p);
            list = list.child(
                click(("db", i), A::Database(p.clone()), cx)
                    .h(px(23.))
                    .flex_none()
                    .gap(px(5.))
                    .child(icon(if active {
                        "chevron-down"
                    } else {
                        "chevron-right"
                    }))
                    .child(icon("db"))
                    .child(div().truncate().flex_1().child(name(p)))
                    .child(
                        click(("forget-db", i), A::ForgetDatabase(p.clone()), cx)
                            .child(icon("close")),
                    ),
            );
            if active {
                for (j, t) in self.tables.iter().enumerate() {
                    list = list.child(
                        click(("table", j), A::Table(t.clone()), cx)
                            .h(px(23.))
                            .pl(px(37.))
                            .gap(px(6.))
                            .flex_none()
                            .child(icon("frame").text_color(rgb(0x71a1dc)))
                            .child(t.clone()),
                    )
                }
            }
        }
        panel.child(list)
    }
}
