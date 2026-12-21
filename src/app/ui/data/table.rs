use super::*;

impl Ide {
    pub(super) fn row_offset(&self, cx: &Cx) -> Option<usize> {
        match &self.console.view {
            DataView::Table(t)
                if cx.global::<Preferences>().behavior.row_numbers
                    && !t.grid.columns.is_empty() =>
            {
                Some(t.request.offset)
            }
            _ => None,
        }
    }

    pub(super) fn table_view(&self, table: &Table, source: String, width: f32, cx: &Cx) -> Div {
        let t = &table.request.relation;
        let location = t
            .schema
            .as_ref()
            .map_or_else(|| source.clone(), |schema| format!("{source}  /  {schema}"));
        panel()
            .flex_1()
            .child(
                strip()
                    .child(icon("frame").text_color(tone(LINK)))
                    .child(dim(location).max_w(relative(0.35)))
                    .child(icon("chevron-right").size(px(12.)))
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t.name.clone()),
                    )
                    .when(t.kind == RelationKind::Columns, |d| d.child(dim("Columns")))
                    .child(spacer())
                    .when(width >= 560., |d| {
                        d.child(filter_bar(table, cx).w(px(288.)).flex_none())
                    })
                    .child(tool(
                        "refresh",
                        "Refresh Table",
                        A::Sql(DatabaseAction::RefreshTable),
                        cx,
                    )),
            )
            .when(width < 560., |d| {
                d.child(strip().child(filter_bar(table, cx).flex_1()))
            })
            .child(self.results(width, cx))
            .child(pager(table, cx))
    }
}

fn filter_bar(table: &Table, cx: &Cx) -> Div {
    row()
        .h(px(29.))
        .px(px(6.))
        .gap(px(5.))
        .border_1()
        .border_color(tone(EDGE))
        .rounded(px(7.))
        .in_focus(|s| s.border_color(tone(LINK)))
        .child(icon("search").size(px(14.)))
        .child(
            div().min_w_0().flex_1().child(
                Input::new(&table.filter)
                    .appearance(false)
                    .bordered(false)
                    .focus_bordered(false)
                    .cleanable(true)
                    .p_0()
                    .text_size(px(13.)),
            ),
        )
        .child(div().h(px(15.)).w(px(1.)).bg(tone(EDGE)))
        .child(
            click("filter-column", A::Pick(Picker::FilterColumn), cx)
                .debug_selector(|| "filter-column".into())
                .max_w(relative(0.45))
                .gap(px(4.))
                .h(px(23.))
                .px(px(4.))
                .text_size(px(12.))
                .text_color(tone(if table.request.column.is_some() {
                    LINK
                } else {
                    MUTED
                }))
                .child(
                    div().truncate().child(
                        table
                            .request
                            .column
                            .clone()
                            .unwrap_or_else(|| "All columns".into()),
                    ),
                )
                .child(down()),
        )
}

fn pager(table: &Table, cx: &Cx) -> Div {
    let offset = table.request.offset;
    let limit = table.request.limit;
    let len = table.grid.rows.len();
    let range = if table.loading || table.grid.columns.is_empty() {
        String::new()
    } else if len == 0 {
        "0 rows".into()
    } else if len == 1 {
        format!("Row {}", offset + 1)
    } else {
        format!("Rows {}–{}", offset + 1, offset + len)
    };
    let nav = |glyph, title, enabled, to| {
        if enabled {
            tool(glyph, title, A::Sql(DatabaseAction::PageOffset(to)), cx)
                .debug_selector(move || title.into())
        } else {
            row()
                .id(title)
                .size(px(28.))
                .flex_none()
                .justify_center()
                .opacity(0.35)
                .child(icon(glyph))
        }
    };
    let back = !table.loading && offset > 0;
    row()
        .h(px(38.))
        .px(px(8.))
        .gap(px(3.))
        .flex_none()
        .text_size(px(12.))
        .border_t_1()
        .border_color(tone(LINE))
        .child(
            click("page-size", A::Pick(Picker::PageSize), cx)
                .debug_selector(|| "page-size".into())
                .h(px(27.))
                .px(px(6.))
                .gap(px(4.))
                .flex_none()
                .child(format!("{limit} / page"))
                .child(down()),
        )
        .child(spacer())
        .child(dim(range).mr(px(4.)))
        .child(nav("first-page", "First Page", back, 0))
        .child(nav(
            "chevron-left",
            "Previous Page",
            back,
            offset.saturating_sub(limit),
        ))
        .child(nav(
            "chevron-right",
            "Next Page",
            table.more,
            offset + limit,
        ))
}
