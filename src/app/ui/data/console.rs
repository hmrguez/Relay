use super::*;

// GPUI picks the dominant wheel delta only when it sees both axes. The list
// spans the full grid width, so only the parent can pan and only the rows can scroll.
fn dominant_axis<T: Styled>(mut view: T) -> T {
    view.style().overflow.x = Some(Overflow::Scroll);
    view.style().overflow.y = Some(Overflow::Scroll);
    view
}
impl Ide {
    pub(in crate::app::ui) fn console(&self, top: f32, width: f32, cx: &Cx) -> Div {
        let fraction = f32::from(cx.global::<Preferences>().behavior.query_percent) / 100.;
        let h = extent(self.settings.query_height, top * fraction, 72., top - 168.);
        let source = self
            .source()
            .map(|s| s.name.clone())
            .or_else(|| self.console.db.as_deref().map(name))
            .unwrap_or_default();
        match &self.console.view {
            DataView::Overview => {
                let empty = self.console.tables.is_empty() && self.data.schema.is_empty();
                return panel()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(px(9.))
                    .child(icon("db").size(px(26.)))
                    .child(
                        div()
                            .max_w(relative(0.9))
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(source),
                    )
                    .child(dim(if empty {
                        "No tables or views"
                    } else {
                        "Select a table in Data to browse rows."
                    }))
                    .child(
                        button(
                            "open-console",
                            "Open Query Console",
                            A::Data(SourceAction::Console),
                            cx,
                        )
                        .mt(px(6.)),
                    );
            }
            DataView::Table(table) => return self.table_view(table, source, width, cx),
            DataView::Console => {}
        }
        panel()
            .flex_1()
            .child(
                row()
                    .px(px(12.))
                    .gap(px(8.))
                    .h(px(42.))
                    .flex_none()
                    .border_b_1()
                    .border_color(tone(LINE))
                    .child(icon("db"))
                    .child(div().truncate().flex_1().child(source))
                    .child(
                        button(
                            "writes",
                            if self.console.writes {
                                "Writes enabled"
                            } else {
                                "Read-only"
                            },
                            A::Sql(DatabaseAction::ToggleWrites),
                            cx,
                        )
                        .when(self.console.writes, |d| d.text_color(tone(WARNING))),
                    )
                    .child(
                        primary_button("query", "Run", A::Sql(DatabaseAction::Query), cx)
                            .child(hint(&A::Sql(DatabaseAction::Query), cx)),
                    ),
            )
            .child(
                div()
                    .h(px(h))
                    .map(editor_inset)
                    .flex_none()
                    .bg(tone(EDITOR))
                    .child(code(&self.console.sql, cx)),
            )
            .child(divider(Pane::Query, h, cx))
            .child(
                row()
                    .h(px(30.))
                    .border_y_1()
                    .border_color(tone(LINE))
                    .px(px(12.))
                    .gap(px(12.))
                    .child(heading("Results"))
                    .when(!self.console.grid.columns.is_empty(), |d| {
                        d.child(dim(self.console.grid.message.clone()))
                    }),
            )
            .child(self.results(width, cx))
    }

    pub(super) fn results(&self, viewport: f32, cx: &Cx) -> Stateful<Div> {
        let prefs = cx.global::<Preferences>().behavior;
        let grid = self.console.grid();
        let columns = self.console.columns();
        let offset = self.row_offset(cx);
        let gutter = offset.map_or(0., |start| {
            ((start + grid.rows.len()).to_string().len() as f32 * 8. + 20.).max(42.)
        });
        let edges = columns.edges(grid);
        let width = edges[grid.columns.len()] + gutter;
        let visible = columns.visible(&edges, gutter, viewport);
        let skip = edges[visible.start];
        let number = move |label: String| {
            div()
                .w(px(gutter))
                .flex_none()
                .text_right()
                .pr(px(10.))
                .text_size(px(11.))
                .text_color(tone(MUTED))
                .border_r_1()
                .border_color(tone(LINE))
                .child(label)
        };
        let cells = move |values: &[String], header: bool| {
            visible
                .clone()
                .map(|i| {
                    div()
                        .when(header, |d| d.debug_selector(|| format!("column-{i}")))
                        .w(px(edges[i + 1] - edges[i]))
                        .flex_none()
                        .truncate()
                        .px(px(12.))
                        .border_r_1()
                        .border_color(tone(LINE))
                        .child(values.get(i).cloned().unwrap_or_default())
                })
                .collect::<Vec<_>>()
        };
        let mut table = col()
            .id(("results", self.console.table_id as usize))
            .flex_1()
            .track_scroll(&columns.scroll)
            .map(dominant_axis);
        if width > 0. {
            table = table.child(
                row()
                    .h(px(32.))
                    .w(px(width))
                    .min_w_full()
                    .bg(tone(RAISED))
                    .flex_none()
                    .font_weight(FontWeight::MEDIUM)
                    .when(offset.is_some(), |d| d.child(number("#".into())))
                    .child(div().w(px(skip)).flex_none())
                    .children(cells(&grid.columns, true)),
            );
        } else if grid.message.is_empty() {
            table = table.child(
                row()
                    .p(px(12.))
                    .items_start()
                    .w_full()
                    .gap(px(7.))
                    .child(icon("frame"))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .whitespace_normal()
                            .text_color(tone(MUTED))
                            .child("Run a query to see results here."),
                    ),
            );
        } else {
            table = table.child(
                div()
                    .whitespace_normal()
                    .p(px(12.))
                    .text_color(tone(MUTED))
                    .child(grid.message.clone()),
            );
        }
        if width > 0. && grid.rows.is_empty() {
            let filtered =
                matches!(&self.console.view, DataView::Table(t) if !t.request.filter.is_empty());
            return table.child(
                dim(if filtered {
                    "No matching rows"
                } else {
                    "No rows"
                })
                .p(px(12.)),
            );
        }
        if width > 0. {
            table = table.child(
                uniform_list(
                    "result-rows",
                    grid.rows.len(),
                    cx.processor(move |v, r: std::ops::Range<usize>, _, cx| {
                        r.map(|i| {
                            let values = &v.console.grid().rows[i];
                            row()
                                .id(("result", i))
                                .debug_selector(|| format!("result-{i}"))
                                .h(px(prefs.result_height.into()))
                                .when(prefs.striped_rows && i % 2 == 1, |d| d.bg(tone(RAISED)))
                                .font_family(Theme::global(cx).mono_font_family.clone())
                                .text_size(px(12.))
                                .flex_none()
                                .w(px(width))
                                .min_w_full()
                                .border_b_1()
                                .border_color(tone(LINE))
                                .hover(|d| d.bg(tone(HOVER)))
                                .when_some(offset, |d, start| {
                                    d.child(number((start + i + 1).to_string()))
                                })
                                .child(div().w(px(skip)).flex_none())
                                .children(cells(values, false))
                                .on_click(cx.listener(move |v, _, _, cx| {
                                    if let Some(row) = v.console.grid().rows.get(i) {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            row.join("\t"),
                                        ))
                                    }
                                }))
                                .tooltip(|w, cx| Tooltip::new("Copy row").build(w, cx))
                        })
                        .collect::<Vec<_>>()
                    }),
                )
                .flex_1()
                .w(px(width))
                .map(dominant_axis)
                .min_w_full(),
            );
        }
        table
    }
}
