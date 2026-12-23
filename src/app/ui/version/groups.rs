use super::*;
use vcs::groups::{Action as G, Level, Queue};

pub(super) fn guided(action: G) -> A {
    A::Git(GitAction::Guided(action))
}
impl Ide {
    pub(super) fn group_tabs(&self, cx: &Cx) -> Div {
        let q = &self.vcs.queues[0];
        row()
            .h(px(32.))
            .flex_none()
            .px(px(8.))
            .gap(px(3.))
            .children(
                ["Files", "Groups"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, label)| {
                        click(("view", i), guided(G::Show(i == 1)), cx)
                            .debug_selector(move || format!("review-{label}"))
                            .h(px(25.))
                            .px(px(10.))
                            .text_size(px(12.))
                            .when(q.active == (i == 1), |d| d.bg(tone(SELECTED)))
                            .child(label)
                    }),
            )
            .when(q.active, |d| {
                d.child(spacer())
                    .child(tool("refresh", "Refresh Groups", guided(G::Refresh), cx))
            })
    }

    pub(super) fn groups_list(&self, i: usize, cx: &Cx) -> Div {
        let q = &self.vcs.queues[i];
        let out = &q.outline;
        let mut view = col()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .px(px(7.))
            .text_size(px(12.));
        if q.job.is_some() {
            if i == 2 {
                return view.child(
                    dim(format!("Analyzing comparison · {} files", q.progress())).p(px(8.)),
                );
            }
            let count = if i == 0 {
                self.vcs.repo.changes.len()
            } else {
                self.vcs.pulls.review.as_ref().map_or(0, |r| r.files.len())
            };
            return view.child(
                row()
                    .gap(px(6.))
                    .p(px(8.))
                    .child(spinner("review-index", cx))
                    .child(dim(format!("Analyzing {} / {count} files", q.progress()))),
            );
        }
        if q.stale || !q.message.is_empty() {
            view = view.child(
                click("groups-stale", guided(G::Refresh), cx)
                    .debug_selector(|| "groups-stale".into())
                    .text_color(tone(WARNING))
                    .p(px(4.))
                    .whitespace_normal()
                    .child(if q.message.is_empty() {
                        "Changes on disk · Refresh".into()
                    } else {
                        q.message.clone()
                    }),
            );
        }
        if (i == 0 || q.local.is_some()) && self.editor.buffers.values().any(|b| b.dirty()) {
            view = view.child(dim("Unsaved edits excluded").text_color(tone(WARNING)));
        }
        if out.edits.is_empty() {
            return view.child(dim("No edits").p(px(7.)));
        }
        let current = q.current.unwrap();
        let edit = &out.edits[current];
        let overview = q.level == Level::Overview;
        let remaining = out.edits.len() - q.checked.len();
        let title = match q.level {
            Level::Overview => format!(
                "{} groups · {} edits · {} files",
                out.groups.len(),
                out.edits.len(),
                out.files.len()
            ),
            Level::Group(n) => out.groups[n].title.clone(),
            Level::Links(_) => "Related edits".into(),
            Level::Search => "Find edits".into(),
            Level::File(n) => out.files[n].path.clone(),
            Level::Unchecked => format!("{remaining} unchecked"),
        };
        view = view.child(
            row()
                .h(px(26.))
                .flex_none()
                .gap(px(4.))
                .when(!overview, |d| {
                    d.child(click("all-groups", guided(G::Overview), cx).child(icon("arrow-left")))
                })
                .child(fitted(title, !overview).font_weight(FontWeight::SEMIBOLD))
                .child(
                    click("group-search", guided(G::Search), cx)
                        .debug_selector(|| "group-search".into())
                        .p(px(4.))
                        .child(icon("search").size(px(14.))),
                ),
        );
        if let Some((new, lost)) = q.changed
            && new + lost > 0
        {
            view =
                view.child(dim(format!("{new} changed · {lost} checks reset")).text_size(px(11.)));
        }
        if i == 1
            && let Some(review) = &self.vcs.pulls.review
        {
            let open = review
                .discussion
                .review_threads
                .iter()
                .filter(|t| !t.is_resolved)
                .count();
            if open > 0 {
                view = view.child(
                    click(
                        "groups-discussion",
                        pulls::pr(vcs::pulls::Action::Tab(vcs::pulls::Tab::Comments)),
                        cx,
                    )
                    .text_color(tone(LINK))
                    .child(format!("{open} unresolved threads")),
                );
            }
        }
        if q.level == Level::Search
            && let Some(field) = &q.search
        {
            view = view.child(text_field(field).flex_none())
        }
        if let Some(origin) = out.origins.get(&current) {
            view = view.child(
                click("compare-origin", guided(G::Compare(!q.comparing)), cx)
                    .debug_selector(|| "compare-origin".into())
                    .text_color(tone(LINK))
                    .h(px(26.))
                    .flex_none()
                    .child(if q.comparing {
                        "Return to diff"
                    } else {
                        "Compare with origin"
                    })
                    .tooltip({
                        let label = origin.label.clone();
                        move |w, cx| Tooltip::new(label.clone()).build(w, cx)
                    }),
            );
        }
        if let Some(controls) = folds::controls(q, current, cx) {
            view = view.child(controls)
        }
        let ids = q.ids();
        if ids.is_empty() {
            view = view.child(
                dim(if q.level == Level::Unchecked {
                    "All edits checked"
                } else {
                    "No matches"
                })
                .p(px(8.)),
            )
        }
        let list = uniform_list(
            ("groups", i),
            ids.len(),
            cx.processor(move |v, range: std::ops::Range<usize>, _, cx| {
                let q = &v.vcs.queues[i];
                range
                    .filter_map(|row| group_row(q, *ids.get(row)?, cx))
                    .collect()
            }),
        )
        .track_scroll(q.scroll.clone())
        .w_full()
        .flex_1();
        view.child(list)
            .child(
                row()
                    .h(px(25.))
                    .flex_none()
                    .gap(px(6.))
                    .child(
                        click("group-file", guided(G::File), cx)
                            .text_color(tone(LINK))
                            .child("In this file"),
                    )
                    .when(!edit.links.is_empty(), |d| {
                        let sites = edit
                            .links
                            .iter()
                            .map(|(id, _)| id)
                            .collect::<HashSet<_>>()
                            .len();
                        d.child(spacer()).child(
                            click("group-related", guided(G::Related), cx)
                                .text_color(tone(LINK))
                                .child(format!("{sites} related")),
                        )
                    }),
            )
            .child(
                row()
                    .h(px(27.))
                    .flex_none()
                    .gap(px(4.))
                    .child(
                        click("unchecked", guided(G::Unchecked), cx)
                            .text_color(tone(LINK))
                            .child(format!("{remaining} unchecked")),
                    )
                    .child(spacer())
                    .child(
                        dim(format!("{} unopened", out.files.len() - q.visited.len()))
                            .text_size(px(11.)),
                    ),
            )
    }
}
mod folds;
mod row;
use row::group_row;
