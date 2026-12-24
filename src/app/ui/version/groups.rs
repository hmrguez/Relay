use super::*;
use vcs::groups::{Action as G, Level, Queue};

pub(super) fn guided(action: G) -> A {
    A::Git(GitAction::Guided(action))
}
mod controls;
pub(super) fn chip(label: String, ink: Token) -> Div {
    row()
        .h(px(18.))
        .px(px(6.))
        .flex_none()
        .rounded_full()
        .bg(Hsla::from(tone(ink)).opacity(0.12))
        .text_color(tone(ink))
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .child(label)
}
impl Ide {
    pub(super) fn group_tabs(&self, cx: &Cx) -> Div {
        let q = &self.vcs.queues[0];
        row()
            .h(px(36.))
            .flex_none()
            .px(px(7.))
            .gap(px(3.))
            .child(
                compact_tab("Files", !q.active, guided(G::Show(false)), cx)
                    .px(px(8.))
                    .debug_selector(|| "review-Files".into()),
            )
            .child(
                compact_tab("Groups", q.active, guided(G::Show(true)), cx)
                    .px(px(8.))
                    .debug_selector(|| "review-Groups".into())
                    .when(q.active && q.ready && q.job.is_none(), |d| {
                        d.gap(px(5.)).child(dim(q.outline.groups.len().to_string()))
                    }),
            )
            .when(q.active, |d| {
                d.child(spacer()).when(q.level == Level::Overview, |d| {
                    d.child(controls::tools(q, cx))
                })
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
        if i != 0 || q.level != Level::Overview {
            view = view.child(controls::header(q, cx));
        }
        if let Some((new, lost)) = q.changed
            && new + lost > 0
        {
            view =
                view.child(dim(format!("{new} changed · {lost} checks reset")).text_size(px(11.)));
        }
        let threads = if i == 1
            && let Some(review) = &self.vcs.pulls.review
        {
            review
                .discussion
                .review_threads
                .iter()
                .filter(|t| !t.is_resolved)
                .count()
        } else {
            0
        };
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
        let labels = row::labels(q, current);
        let list = uniform_list(
            ("groups", i),
            ids.len(),
            cx.processor(move |v, range: std::ops::Range<usize>, _, cx| {
                let q = &v.vcs.queues[i];
                range
                    .filter_map(|row| group_row(v, q, *ids.get(row)?, &labels, cx))
                    .collect()
            }),
        )
        .track_scroll(q.scroll.clone())
        .w_full()
        .flex_1();
        view.child(list)
            .child(controls::footer(q, current, threads, cx))
    }
}
mod folds;
mod row;
use row::group_row;
