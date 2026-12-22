use super::*;
impl Ide {
    pub(super) fn pull_list(&self, cx: &Cx) -> Div {
        let p = &self.vcs.pulls;
        let indices = p.matching(cx);
        let count = indices.len();
        let list = uniform_list(
            "pulls",
            count,
            cx.processor(move |v, range: std::ops::Range<usize>, _, cx| {
                let p = &v.vcs.pulls;
                range
                    .filter_map(|row_index| {
                        let index = *indices.get(row_index)?;
                        let pull = p.rows.get(index)?;
                        let author = pull.author.as_ref().map_or("ghost", |a| &a.login);
                        let label = format!(
                            "#{}  ·  @{}{}",
                            pull.number,
                            author,
                            if pull.is_draft { "  ·  Draft" } else { "" }
                        );
                        Some(
                            v.full_label(
                                list_item(("pull", index), pr(P::Open(index)), cx)
                                    .debug_selector(move || format!("pull-{index}"))
                                    .h(px(53.))
                                    .w_full()
                                    .px(px(7.))
                                    .gap(px(7.))
                                    .when(row_index == p.cursor, |d| d.bg(tone(SELECTED)))
                                    .child(icon("pull-request").text_color(tone(
                                        if pull.is_draft { MUTED } else { SUCCESS },
                                    )))
                                    .child(
                                        col()
                                            .flex_1()
                                            .gap(px(2.))
                                            .child(
                                                row().child(
                                                    fitted(pull.title.clone(), false)
                                                        .font_weight(FontWeight::MEDIUM),
                                                ),
                                            )
                                            .child(
                                                row()
                                                    .gap(px(5.))
                                                    .child(
                                                        fitted(label, false)
                                                            .text_color(tone(MUTED))
                                                            .text_size(px(12.)),
                                                    )
                                                    .when_some(pull.stack.as_ref(), |d, stack| {
                                                        d.child(stack::chip(stack).debug_selector(
                                                            move || format!("pull-stack-{index}"),
                                                        ))
                                                    }),
                                            ),
                                    ),
                                pull.title.clone(),
                            ),
                        )
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(p.scroll.clone())
        .w_full()
        .flex_1();
        col()
            .flex_1()
            .p(px(7.))
            .gap(px(8.))
            .child(text_field(&p.search).debug_selector(|| "pr-search".into()))
            .child(
                row().gap(px(1.)).children(
                    [
                        (Scope::All, "All"),
                        (Scope::Mine, "Mine"),
                        (Scope::Assigned, "Assigned"),
                        (Scope::Requested, "Requested"),
                    ]
                    .into_iter()
                    .map(|(scope, label)| {
                        click(label, pr(P::Filter(scope)), cx)
                            .debug_selector(move || format!("pr-filter-{label}"))
                            .flex_auto()
                            .justify_center()
                            .h(px(26.))
                            .px(px(4.))
                            .text_size(px(12.))
                            .child(label)
                            .text_color(tone(if p.scope == scope { INK } else { MUTED }))
                            .when(p.scope == scope, |d| d.bg(tone(SELECTED)))
                    }),
                ),
            )
            .when(!p.busy && p.error.is_empty() && count == 0, |d| {
                d.child(
                    div()
                        .text_color(tone(MUTED))
                        .child(if p.rows.is_empty() {
                            "No open pull requests"
                        } else {
                            "No matches"
                        })
                        .p(px(8.)),
                )
            })
            .child(list)
            .when(p.rows.len() >= p.limit, |d| {
                d.child(button("more-pr", "Load more", pr(P::More), cx))
            })
    }
}
