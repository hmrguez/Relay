use super::*;
use git::pulls::{Review, Scope};
use vcs::pulls::{Action as P, Tab};
mod comments;
mod files;
pub(super) fn pr(action: P) -> A {
    A::Git(GitAction::Pull(action))
}
impl Ide {
    pub(in crate::app::ui) fn pull_panel(&self, cx: &Cx) -> Div {
        let p = &self.vcs.pulls;
        let detail = p.review.as_ref().filter(|_| !p.browsing);
        let header = strip()
            .px(px(8.))
            .gap(px(2.))
            .when(!p.browsing, |d| {
                d.child(tool("arrow-left", "All Pull Requests", pr(P::Back), cx))
            })
            .map(|d| {
                if let Some(r) = detail {
                    d.child(heading("PR"))
                        .child(dim(format!("#{}", r.pull.number)))
                        .child(spacer())
                        .child(tool("external-link", "Open on GitHub", pr(P::Web), cx))
                } else {
                    d.child(heading("Pull Requests")).child(spacer())
                }
            })
            .child(tool("refresh", "Refresh Pull Requests", pr(P::Refresh), cx))
            .child(tool(
                "panel-left-close",
                "Hide Pull Requests",
                A::Panel(Panel::Pulls),
                cx,
            ));
        let view = panel()
            .child(header)
            .when(p.busy, |d| d.child(dim("Loading…").px(px(12.)).py(px(6.))))
            .when(!p.error.is_empty(), |d| {
                d.child(
                    div()
                        .whitespace_normal()
                        .p(px(10.))
                        .text_color(tone(DANGER))
                        .child(p.error.clone()),
                )
            });
        if p.browsing {
            return view.child(self.pull_list(cx));
        }
        let Some(r) = detail else { return view };
        let title = &r.pull;
        let author = title.author.as_ref().map_or("ghost", |a| &a.login);
        let desc = format!("{} → {}", title.head_ref_name, title.base_ref_name);
        let files = format!("Files  {}", r.files.len());
        let discussions = &r.discussion;
        let comments = format!(
            "Discussion  {}",
            discussions.comments.len()
                + discussions.review_threads.len()
                + discussions
                    .reviews
                    .iter()
                    .filter(|c| !c.body.is_empty())
                    .count()
        );
        view.child(
            col()
                .px(px(12.))
                .py(px(9.))
                .gap(px(3.))
                .flex_none()
                .child(
                    div()
                        .whitespace_normal()
                        .max_h(px(54.))
                        .overflow_hidden()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title.title.clone()),
                )
                .child(
                    div()
                        .text_color(tone(MUTED))
                        .child(format!(
                            "@{author}{}",
                            if title.is_draft { "  ·  Draft" } else { "" }
                        ))
                        .text_size(px(12.))
                        .truncate()
                        .w_full(),
                )
                .child(
                    row()
                        .id("pr-branch")
                        .gap(px(5.))
                        .child(icon("branch").size(px(13.)))
                        .child(
                            fitted(desc.clone(), true)
                                .text_color(tone(MUTED))
                                .text_size(px(12.)),
                        )
                        .tooltip(move |w, cx| Tooltip::new(desc.clone()).build(w, cx)),
                ),
        )
        .child(
            strip().px(px(7.)).h(px(36.)).gap(px(2.)).children(
                [(Tab::Files, files), (Tab::Comments, comments)]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (tab, label))| {
                        click(("pr-tab", i), pr(P::Tab(tab)), cx)
                            .px(px(8.))
                            .h(px(26.))
                            .text_size(px(12.))
                            .child(label)
                            .when(tab == p.tab, |d| d.bg(tone(SELECTED)))
                    }),
            ),
        )
        .child(match p.tab {
            Tab::Files => self.pull_files(r, cx),
            Tab::Comments => self.pull_comments(r, cx),
        })
    }

    fn pull_list(&self, cx: &Cx) -> Div {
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
                                                div()
                                                    .w_full()
                                                    .truncate()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .child(pull.title.clone()),
                                            )
                                            .child(dim(label).w_full().text_size(px(12.))),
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
            .child(text_field(&p.search))
            .child(
                row().gap(px(1.)).justify_between().children(
                    [
                        (Scope::All, "All"),
                        (Scope::Mine, "Mine"),
                        (Scope::Assigned, "Assigned"),
                        (Scope::Requested, "Requested"),
                    ]
                    .into_iter()
                    .map(|(scope, label)| {
                        click(label, pr(P::Filter(scope)), cx)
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

#[cfg(test)]
mod tests;
