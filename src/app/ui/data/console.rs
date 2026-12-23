use super::*;
use gpui_component::scroll::{Scrollbar, ScrollbarShow};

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

    pub(super) fn results(&self, panel_width: f32, cx: &Cx) -> impl IntoElement + use<> {
        let prefs = cx.global::<Preferences>().behavior;
        let grid = self.console.grid();
        let widths: Vec<f32> = grid
            .columns
            .iter()
            .enumerate()
            .map(|(i, column)| {
                let longest = grid
                    .rows
                    .iter()
                    .filter_map(|row| row.get(i))
                    .take(80)
                    .map(|s| s.chars().take(40).count())
                    .max()
                    .unwrap_or_default();
                let content = (longest as f32 * 7.8).max(cells::Header::width(column));
                (content + 28.).clamp(54., 320.)
            })
            .collect();
        let width = widths.iter().sum::<f32>();
        let count = grid.columns.len();
        let mut table = col().id("results").flex_1().map(dominant_axis);
        if width > 0. {
            table = table.child(
                row()
                    .h(px(32.))
                    .w(px(width))
                    .min_w_full()
                    .bg(tone(RAISED))
                    .flex_none()
                    .font_weight(FontWeight::MEDIUM)
                    .children((0..count).map(|i| cells::Header {
                        index: i,
                        column: grid.columns[i].clone(),
                        width: widths[i],
                    })),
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
            let message = match &self.console.view {
                DataView::Table(t) if !t.request.filter.is_empty() => "No matching rows",
                _ => "No rows",
            };
            table = table.child(dim(message).p(px(12.)));
        } else if width > 0. {
            table = table.child(
                uniform_list(
                    "result-rows",
                    grid.rows.len(),
                    cx.processor(move |v, r: std::ops::Range<usize>, w, cx| {
                        let hover = w.use_state(cx, |_, _| cells::Hover::default());
                        r.map(|i| {
                            let values = &v.console.grid().rows[i];
                            cells::result_row(i, hover.clone(), cx)
                                .h(px(prefs.result_height.into()))
                                .when(prefs.striped_rows && i % 2 == 1, |d| d.bg(tone(RAISED)))
                                .flex_none()
                                .w(px(width))
                                .min_w_full()
                                .border_b_1()
                                .border_color(tone(LINE))
                                .hover(|d| d.bg(tone(HOVER)))
                                .children((0..count).map(|j| {
                                    let value = values.get(j).cloned().unwrap_or_default();
                                    cells::result_cell(widths[j], (i, j), value, &hover, w, cx)
                                }))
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
        ResultGrid {
            table,
            id: match self.console.view {
                DataView::Table(_) => ("table-results", self.console.table_id as usize),
                _ => ("query-results", self.console.query_id as usize),
            },
            overflowing: width > panel_width - 2., // Exclude the panel borders.
        }
    }
}

#[derive(IntoElement)]
struct ResultGrid {
    table: Stateful<Div>,
    id: (&'static str, usize),
    overflowing: bool,
}

impl RenderOnce for ResultGrid {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let scroll = w.use_keyed_state(self.id, cx, |_, _| ScrollHandle::new());
        let handle = scroll.read(cx);
        let table = self.table.debug_selector(|| "results-viewport".into());
        col()
            .id(self.id)
            .flex_1()
            .child(table.track_scroll(handle))
            .when(self.overflowing, |d| {
                d.child(
                    div()
                        .relative()
                        .w_full()
                        .h(px(16.))
                        .flex_none()
                        .debug_selector(|| "results-horizontal-scrollbar".into())
                        .child(Scrollbar::horizontal(handle).scrollbar_show(ScrollbarShow::Always)),
                )
            })
    }
}
