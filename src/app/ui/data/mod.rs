use super::*;
use sources::Kind;
mod console;
mod form;
mod objects;
mod schema;
mod table;
#[cfg(test)]
mod tests;

impl Ide {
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
                "Open Query Console",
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
                .child(tool(
                    "panel-right-close",
                    "Hide Database",
                    A::Sql(DatabaseAction::Toggle),
                    cx,
                )),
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
                    .when(pg, |d| source_menu(d, DatabaseTarget::Postgres(i), cx))
                    .group("source")
                    .h(px(29.))
                    .flex_none()
                    .gap(px(7.))
                    .when(active, |d| d.font_weight(FontWeight::MEDIUM))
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
                    .child(remove_connection(
                        ("forget-source", i),
                        A::Data(SourceAction::Forget(i)),
                        cx,
                    )),
            );
            if !active {
                continue;
            }
            if pg {
                list = self.schema_rows(list, cx);
            } else {
                list = self.bucket_rows(list, s, cx);
            }
        }
        for (i, p) in self.settings.databases.iter().enumerate() {
            let active = self.console.db.as_ref() == Some(p);
            list = list.child(
                click(("db", i), A::Sql(DatabaseAction::Open(p.clone())), cx)
                    .map(|d| source_menu(d, DatabaseTarget::Sqlite(p.clone()), cx))
                    .debug_selector(move || format!("database-{i}"))
                    .group("source")
                    .h(px(29.))
                    .flex_none()
                    .gap(px(7.))
                    .child(icon(if active {
                        "chevron-down"
                    } else {
                        "chevron-right"
                    }))
                    .child(icon("db"))
                    .child(fitted(name(p), true))
                    .child(remove_connection(
                        ("forget-db", i),
                        A::Sql(DatabaseAction::Forget(p.clone())),
                        cx,
                    )),
            );
            if active {
                for (j, t) in self.console.tables.iter().enumerate() {
                    list = list.child(
                        click(
                            ("table", j),
                            A::Sql(DatabaseAction::Preview(Relation {
                                name: t.clone(),
                                schema: None,
                                kind: RelationKind::Table,
                            })),
                            cx,
                        )
                        .h(px(29.))
                        .debug_selector(move || format!("table-{j}"))
                        .when(self.console.selected(None, t), |d| d.bg(tone(SELECTED)))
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
}

fn source_menu(d: Stateful<Div>, target: DatabaseTarget, cx: &Cx) -> Stateful<Div> {
    d.on_mouse_down(
        MouseButton::Right,
        cx.listener(move |v, _, w, cx| {
            v.pointer_action(A::Pick(Picker::Database(target.clone())), w, cx)
        }),
    )
}

fn remove_connection(id: (&'static str, usize), a: A, cx: &Cx) -> Stateful<Div> {
    click(id, a, cx)
        .size(px(22.))
        .flex_none()
        .justify_center()
        .child(icon("close").size(px(13.)))
        .invisible()
        .group_hover("source", |d| d.visible())
        .tooltip(|w, cx| Tooltip::new("Remove connection from Relay").build(w, cx))
}
