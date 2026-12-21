use super::*;
use sources::Kind;
mod cells;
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
        // Only the active connection can expand. Insert its child range between
        // the connection headers without allocating a row per table.
        let sources = self.settings.sources.len();
        let count = sources + self.settings.databases.len();
        let (start, children) = if self.data.children_collapsed {
            (count, 0)
        } else if let Some(source) = self.source() {
            let count = match source.kind {
                Kind::Postgres => self.data.schema_rows.len(),
                Kind::S3 => 1 + self.data.folders.len(),
            };
            (self.data.active.unwrap() + 1, count)
        } else if let Some(i) = self
            .settings
            .databases
            .iter()
            .position(|p| Some(p) == self.console.db.as_ref())
        {
            (sources + i + 1, self.console.tables.len())
        } else {
            (count, 0)
        };
        let list = virtual_rows("connections", count + children, cx, move |v, pos, cx| {
            if (start..start + children).contains(&pos) {
                let j = pos - start;
                return match v.source() {
                    Some(s) if s.kind == Kind::S3 => v.bucket_row(j, s, cx),
                    Some(_) => v.schema_row(j, cx),
                    None => v.table_row(j, cx),
                };
            }
            let i = if pos < start { pos } else { pos - children };
            if i < sources {
                v.source_row(i, cx)
            } else {
                v.database_row(i - sources, cx)
            }
        });
        panel.child(col().p(px(8.)).flex_1().child(list))
    }

    fn connection_chevron(&self, active: bool, cx: &Cx) -> AnyElement {
        if !active {
            return icon("chevron-right").into_any_element();
        }
        click("toggle-children", A::Data(SourceAction::ToggleChildren), cx)
            .debug_selector(|| "connection-chevron".into())
            .w(px(15.))
            .h_full()
            .flex_none()
            .child(icon(if self.data.children_collapsed {
                "chevron-right"
            } else {
                "chevron-down"
            }))
            .into_any_element()
    }

    fn source_row(&self, i: usize, cx: &Cx) -> Stateful<Div> {
        let s = &self.settings.sources[i];
        let active = self.data.active == Some(i);
        let pg = s.kind == Kind::Postgres;
        data_row(("source", i), A::Data(SourceAction::Open(i)), 0., cx)
            .when(pg, |d| source_menu(d, DatabaseTarget::Postgres(i), cx))
            .group("source")
            .when(active, |d| d.font_weight(FontWeight::MEDIUM))
            .child(self.connection_chevron(active, cx))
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
            ))
    }

    fn database_row(&self, i: usize, cx: &Cx) -> Stateful<Div> {
        let p = &self.settings.databases[i];
        let active = self.console.db.as_ref() == Some(p);
        data_row(("db", i), A::Sql(DatabaseAction::Open(p.clone())), 0., cx)
            .map(|d| source_menu(d, DatabaseTarget::Sqlite(p.clone()), cx))
            .debug_selector(move || format!("database-{i}"))
            .group("source")
            .child(self.connection_chevron(active, cx))
            .child(icon("db"))
            .child(fitted(name(p), true))
            .child(remove_connection(
                ("forget-db", i),
                A::Sql(DatabaseAction::Forget(p.clone())),
                cx,
            ))
    }

    fn table_row(&self, j: usize, cx: &Cx) -> Stateful<Div> {
        let t = &self.console.tables[j];
        data_row(
            ("table", j),
            A::Sql(DatabaseAction::Preview(Relation {
                name: t.clone(),
                schema: None,
                kind: RelationKind::Table,
            })),
            37.,
            cx,
        )
        .debug_selector(move || format!("table-{j}"))
        .when(self.console.selected(None, t), |d| d.bg(tone(SELECTED)))
        .gap(px(6.))
        .child(icon("frame").text_color(tone(LINK)))
        .child(div().truncate().child(t.clone()))
    }
}

fn data_row(id: impl Into<ElementId>, action: A, indent: f32, cx: &Cx) -> Stateful<Div> {
    click(id, action, cx)
        .w_full()
        .h(px(29.))
        .flex_none()
        .pl(px(6. + indent))
        .pr(px(6.))
        .gap(px(7.))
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
