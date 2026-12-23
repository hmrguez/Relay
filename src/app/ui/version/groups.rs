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
        if i == 0 && self.editor.buffers.values().any(|b| b.dirty()) {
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
                .child(fitted(title, !overview).font_weight(FontWeight::SEMIBOLD)),
        );
        if let Some((new, lost)) = q.changed
            && new + lost > 0
        {
            view =
                view.child(dim(format!("{new} changed · {lost} checks reset")).text_size(px(11.)));
        }
        let ids = q.ids();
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
                    .when_some(edit.links.first(), |d, (id, why)| {
                        let reason = why.clone();
                        d.child(
                            click("group-related", guided(G::Related(*id)), cx)
                                .flex_1()
                                .text_color(tone(LINK))
                                .child(fitted(reason.clone(), false))
                                .tooltip(move |w, cx| Tooltip::new(reason.clone()).build(w, cx)),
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
fn group_row(q: &Queue, id: usize, cx: &Cx) -> Option<Stateful<Div>> {
    let out = &q.outline;
    let e = out.edits.get(id)?;
    let group = &out.groups[out.owners[id]];
    let overview = q.level == Level::Overview;
    let selected = q.selected() == Some(id);
    let path = &out.files[e.file].path;
    let position = e.target().map_or_else(String::new, |(left, n)| {
        format!("{}L{n}", if left { "−" } else { "" })
    });
    let title = if overview || e.symbol.is_empty() {
        group.title.clone()
    } else {
        e.symbol.clone()
    };
    let tip = format!("{title}\n{path} {position}\n{}", e.reason);
    let done = group
        .members
        .iter()
        .filter(|m| q.checked.contains(m))
        .count();
    let ink = if e.rank == 0 { WARNING } else { MUTED };
    Some(
        list_item(("group-edit", id), guided(G::Select(id)), cx)
            .debug_selector(move || format!("group-edit-{id}"))
            .w_full()
            .h(px(62.))
            .px(px(5.))
            .gap(px(4.))
            .when(selected, |d| d.bg(tone(SELECTED)))
            .map(|d| {
                if overview {
                    d.child(icon("chevron-right").size(px(13.)))
                } else {
                    d.child(
                        click(("check-edit", id), guided(G::Check(id)), cx)
                            .debug_selector(move || format!("check-edit-{id}"))
                            .child(commit::check(q.checked.contains(&id)))
                            .tooltip(|w, cx| Tooltip::new("Check this edit locally").build(w, cx)),
                    )
                }
            })
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row()
                            .gap(px(4.))
                            .child(fitted(title, false).font_weight(FontWeight::SEMIBOLD))
                            .when(overview, |d| {
                                d.child(
                                    dim(format!("{done}/{}", group.members.len()))
                                        .text_size(px(11.)),
                                )
                            }),
                    )
                    .child(row().child(fitted(e.reason.clone(), false).text_color(tone(ink))))
                    .child(
                        row()
                            .gap(px(3.))
                            .text_color(tone(MUTED))
                            .text_size(px(11.))
                            .child(fitted(path.clone(), true))
                            .child(position),
                    ),
            )
            .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx)),
    )
}
