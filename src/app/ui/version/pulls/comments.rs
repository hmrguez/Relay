use super::*;
use crate::app::ui::markdown::reading::Discussion;
impl Ide {
    pub(super) fn pull_comments(&self, r: &Review, cx: &Cx) -> Div {
        let discussion = &r.discussion;
        let selected = self.vcs.pulls.thread;
        let mut body = col()
            .id(("pr-comments", selected.map_or(0, |i| i + 1)))
            .overflow_y_scroll()
            .flex_1()
            .px(px(11.))
            .py(px(8.))
            .gap(px(10.));
        if selected.is_some() {
            body = body.child(
                click("all-comments", pr(P::Tab(Tab::Comments)), cx)
                    .gap(px(5.))
                    .text_color(tone(LINK))
                    .child(icon("arrow-left"))
                    .child("All discussion"),
            )
        } else {
            if !discussion.body.is_empty() {
                body = body.child(
                    col()
                        .id("pr-description")
                        .gap(px(5.))
                        .flex_none()
                        .child(heading("Description"))
                        .child(Discussion(discussion.body.clone())),
                )
            }
            let mut messages = discussion
                .comments
                .iter()
                .chain(&discussion.reviews)
                .collect::<Vec<_>>();
            messages.sort_by_key(|c| &c.created_at);
            if messages.is_empty() && discussion.review_threads.is_empty() {
                body = body.child(div().text_color(tone(MUTED)).child("No comments yet"))
            }
            for (i, c) in messages.into_iter().enumerate() {
                if c.body.is_empty() && c.state.as_deref() == Some("COMMENTED") {
                    continue;
                }
                body = body.child(message((i, c)))
            }
        }
        for (i, t) in discussion.review_threads.iter().enumerate() {
            if selected.is_some_and(|s| s != i) {
                continue;
            }
            let location = location(t);
            body = body.child(
                col()
                    .id(("pr-thread", i))
                    .flex_none()
                    .gap(px(7.))
                    .pt(px(8.))
                    .border_t_1()
                    .border_color(tone(LINE))
                    .child(
                        click(("thread", i), pr(P::Thread(i)), cx)
                            .w_full()
                            .gap(px(5.))
                            .text_color(tone(LINK))
                            .child(icon("messages"))
                            .child(fitted(location, true)),
                    )
                    .when(t.is_resolved || t.is_outdated, |d| {
                        d.child(
                            div()
                                .text_color(tone(MUTED))
                                .child(if t.is_outdated {
                                    "Outdated"
                                } else {
                                    "Resolved"
                                })
                                .text_size(px(12.)),
                        )
                    })
                    .children(t.comments.iter().enumerate().map(message))
                    .when_some(t.comments.first().and_then(|c| c.database_id), |d, id| {
                        d.child(
                            click(("reply", i), pr(P::Edit(Editor::Reply(id))), cx)
                                .h(px(26.))
                                .text_color(tone(LINK))
                                .child("Reply…"),
                        )
                    }),
            )
        }
        col().flex_1().child(body)
    }
}
pub(super) fn location(t: &git::pulls::Thread) -> String {
    let side = if t.diff_side == "LEFT" { "old " } else { "" };
    match t.line.or(t.original_line) {
        Some(line) => format!("{} · {side}{}", t.path, line),
        None => t.path.clone(),
    }
}
pub(super) fn prose(text: &str) -> Div {
    div()
        .whitespace_normal()
        .line_height(px(19.))
        .child(text.to_owned())
}
pub(super) fn message((i, c): (usize, &git::pulls::Comment)) -> Stateful<Div> {
    let author = c.author.as_ref().map_or("ghost", |a| &a.login);
    col()
        .id(("pr-message", i))
        .debug_selector(|| match c.database_id {
            Some(id) => format!("pr-thread-message-{id}"),
            None => format!("pr-message-{i}"),
        })
        .flex_none()
        .gap(px(3.))
        .child(
            row()
                .gap(px(5.))
                .child(fitted(format!("@{author}"), false).font_weight(FontWeight::SEMIBOLD))
                .child(dim(c.created_at.chars().take(10).collect::<String>()).text_size(px(11.))),
        )
        .when_some(
            c.state.as_ref().filter(|s| *s != "COMMENTED"),
            |d, state| {
                d.child(
                    div()
                        .child(state.replace('_', " ").to_lowercase())
                        .text_color(tone(if state == "APPROVED" {
                            SUCCESS
                        } else {
                            WARNING
                        })),
                )
            },
        )
        .when(!c.body.is_empty(), |d| d.child(Discussion(c.body.clone())))
}
