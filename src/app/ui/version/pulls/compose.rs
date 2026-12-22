use super::*;
use git::pulls::{Anchor, Decision};

fn label(a: &Anchor) -> String {
    format!(
        "{} · {}{}",
        a.path,
        if a.left { "old " } else { "" },
        a.line
    )
}

impl Ide {
    pub(super) fn review_controls(&self, r: &Review, cx: &Cx) -> Div {
        let p = &self.vcs.pulls;
        let notes = p.draft().map(|d| d.notes(cx)).unwrap_or_default();
        let Some(editor) = &p.editor else {
            let count = notes.len();
            let hint = if count == 0 {
                "Click a line number\nto comment".into()
            } else {
                format!("{count} pending")
            };
            return strip()
                .border_0()
                .border_t_1()
                .h(px(52.))
                .px(px(10.))
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(15.))
                        .text_color(tone(MUTED))
                        .child(hint),
                )
                .child(spacer())
                .child(
                    primary_button("review-pr", "Review…", pr(P::Edit(Editor::Summary)), cx)
                        .debug_selector(|| "pr-review".into()),
                );
        };
        let draft = p.draft().unwrap();
        let field = &draft.fields[editor];
        let empty = field.read(cx).value().trim().is_empty();
        let stale = !notes.is_empty() && draft.head != r.pull.head_ref_oid;
        let (heading_text, action, submit, enabled) = match editor {
            Editor::Summary => {
                let enabled = match draft.decision {
                    Decision::Approve => true,
                    Decision::Changes => !empty,
                    Decision::Comment => !empty || !notes.is_empty(),
                };
                (
                    "Submit review",
                    P::Submit,
                    "Submit review",
                    enabled && !stale,
                )
            }
            Editor::Reply(_) => ("Reply to thread", P::Submit, "Post reply", !empty),
            Editor::Line(_) => ("Line comment", P::Done, "Done", true),
        };
        let mut content = col()
            .id("review-form")
            .overflow_y_scroll()
            .flex_1()
            .p(px(10.))
            .gap(px(9.))
            .child(
                row()
                    .flex_none()
                    .child(heading(heading_text))
                    .child(spacer())
                    .child(tool("close", "Close and Keep Draft", pr(P::Done), cx)),
            );
        match editor {
            Editor::Line(a) => content = content.child(prose(&label(a)).text_color(tone(LINK))),
            Editor::Reply(id) => {
                if let Some(first) = r
                    .discussion
                    .review_threads
                    .iter()
                    .filter_map(|t| t.comments.first())
                    .find(|c| c.database_id == Some(*id))
                {
                    content = content.child(prose(&first.body).text_color(tone(MUTED)))
                }
            }
            Editor::Summary => {
                if !r.discussion.viewer_did_author {
                    for (i, (decision, name)) in [
                        (Decision::Comment, "Comment"),
                        (Decision::Approve, "Approve"),
                        (Decision::Changes, "Request changes"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let on = decision == draft.decision;
                        content = content.child(
                            click(("decision", i), pr(P::Decide(decision)), cx)
                                .gap(px(7.))
                                .h(px(28.))
                                .flex_none()
                                .px(px(6.))
                                .when(on, |d| d.bg(tone(SELECTED)))
                                .child(icon("check").when(!on, |d| d.invisible()))
                                .child(name),
                        )
                    }
                }
            }
        }
        content = content.child(
            div()
                .flex_none()
                .h(px(130.))
                .border_1()
                .border_color(tone(EDGE))
                .p(px(7.))
                .rounded(px(7.))
                .child(
                    Input::new(field)
                        .disabled(p.sending)
                        .appearance(false)
                        .bordered(false)
                        .focus_bordered(false)
                        .p_0()
                        .h_full()
                        .text_size(px(13.)),
                ),
        );
        if matches!(editor, Editor::Line(_)) {
            content = content.child(
                prose("Kept locally until you submit the review.")
                    .text_color(tone(MUTED))
                    .text_size(px(12.)),
            )
        } else if matches!(editor, Editor::Summary) {
            if stale {
                content=content.child(prose("The head changed. Remove notes on the previous revision and check the new diff.").text_color(tone(WARNING)))
            }
            if !notes.is_empty() {
                content = content.child(heading("Pending comments"))
            }
            for (i, (a, body)) in notes.into_iter().enumerate() {
                content = content.child(
                    col()
                        .flex_none()
                        .gap(px(4.))
                        .border_t_1()
                        .border_color(tone(LINE))
                        .child(
                            row()
                                .child(
                                    click(
                                        ("edit-note", i),
                                        pr(P::Edit(Editor::Line(a.clone()))),
                                        cx,
                                    )
                                    .flex_1()
                                    .h(px(28.))
                                    .child(fitted(label(&a), true).text_color(tone(LINK))),
                                )
                                .child(
                                    click(("remove-note", i), pr(P::Remove(Editor::Line(a))), cx)
                                        .size(px(26.))
                                        .justify_center()
                                        .child(icon("delete"))
                                        .tooltip(|w, cx| {
                                            Tooltip::new("Remove comment").build(w, cx)
                                        }),
                                ),
                        )
                        .child(prose(&body)),
                )
            }
        }
        col().flex_1().child(content).child(
            strip()
                .border_0()
                .border_t_1()
                .h(px(48.))
                .px(px(10.))
                .when(matches!(editor, Editor::Line(_)), |d| {
                    d.child(button(
                        "discard-note",
                        "Discard",
                        pr(P::Remove(editor.clone())),
                        cx,
                    ))
                })
                .child(spacer())
                .child(
                    primary_button("submit-pr", submit, pr(action), cx)
                        .debug_selector(|| "pr-submit".into())
                        .when(!enabled || p.sending || p.busy, |d| d.opacity(0.45)),
                ),
        )
    }
}
