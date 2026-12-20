use super::*;
impl Ide {
    pub(in crate::app::ui) fn console(&self, top: f32, cx: &Cx) -> Div {
        let h = extent(self.settings.query_height, top * 0.35, 72., top - 168.);
        let widths: Vec<f32> = self
            .console
            .grid
            .columns
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let longest = self
                    .console
                    .grid
                    .rows
                    .iter()
                    .filter_map(|row| row.get(i))
                    .take(80)
                    .map(|s| s.chars().take(40).count())
                    .max()
                    .unwrap_or_default();
                (longest.max(name.chars().count()) as f32 * 7.8 + 28.).clamp(54., 320.)
            })
            .collect();
        let width = widths.iter().sum::<f32>();
        let cell = move |(i, text): (usize, String)| {
            div()
                .w(px(widths.get(i).copied().unwrap_or(100.)))
                .flex_none()
                .truncate()
                .px(px(12.))
                .border_r_1()
                .border_color(tone(LINE))
                .child(text)
        };
        let mut table = col()
            .id("results")
            .flex_1()
            .overflow_x_scroll()
            .when(width == 0., |d| d.overflow_y_scroll());
        if width > 0. {
            table = table.child(
                row()
                    .h(px(32.))
                    .w(px(width))
                    .min_w_full()
                    .bg(tone(RAISED))
                    .flex_none()
                    .font_weight(FontWeight::MEDIUM)
                    .children(
                        self.console
                            .grid
                            .columns
                            .iter()
                            .cloned()
                            .enumerate()
                            .map(&cell),
                    ),
            );
        } else if self.console.grid.message.is_empty() {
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
                            .child("Run a query or select a table to preview rows."),
                    ),
            );
        } else {
            table = table.child(
                div()
                    .whitespace_normal()
                    .p(px(12.))
                    .text_color(tone(MUTED))
                    .child(self.console.grid.message.clone()),
            );
        }
        if width > 0. {
            table = table.child(
                uniform_list(
                    "result-rows",
                    self.console.grid.rows.len(),
                    cx.processor(move |v, r: std::ops::Range<usize>, _, cx| {
                        r.map(|i| {
                            let values = &v.console.grid.rows[i];
                            row()
                                .id(("result", i))
                                .debug_selector(|| format!("result-{i}"))
                                .h(px(29.))
                                .font_family(Theme::global(cx).mono_font_family.clone())
                                .text_size(px(12.))
                                .flex_none()
                                .w(px(width))
                                .min_w_full()
                                .when(i % 2 == 1, |d| d.bg(tone(RAISED)))
                                .hover(|d| d.bg(tone(SELECTED)))
                                .children(values.iter().cloned().enumerate().map(&cell))
                                .on_click(cx.listener(move |v, _, _, cx| {
                                    if let Some(row) = v.console.grid.rows.get(i) {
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
                .min_w_full(),
            );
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
                    .child(
                        div().truncate().flex_1().child(
                            self.source()
                                .map(|s| s.name.clone())
                                .or_else(|| self.console.db.as_deref().map(name))
                                .unwrap_or_default(),
                        ),
                    )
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
                    .when(width > 0., |d| {
                        d.child(dim(self.console.grid.message.clone()))
                    }),
            )
            .child(table)
    }
}
