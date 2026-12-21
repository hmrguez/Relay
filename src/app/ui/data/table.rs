use super::*;

impl Ide {
    pub(super) fn table_view(&self, table: &Table, source: String, cx: &Cx) -> Div {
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
                    .child(tool(
                        "refresh",
                        "Refresh Table",
                        A::Sql(DatabaseAction::RefreshTable),
                        cx,
                    )),
            )
            .child(self.results(cx))
            .child(pager(table, cx))
    }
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
