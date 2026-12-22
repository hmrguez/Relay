use super::*;
use git::pulls::Anchor;
mod summary;

fn label(a: &Anchor) -> String {
    format!(
        "{} · {}{}",
        a.path,
        if a.left { "old " } else { "" },
        a.line
    )
}

impl Ide {
    pub(super) fn review_controls(&self, cx: &Cx) -> Div {
        let p = &self.vcs.pulls;
        let count = p.draft().map_or(0, |d| d.notes(cx).len());
        let hint = if count == 0 {
            "Click a line number\nto comment".into()
        } else {
            format!("{count} pending")
        };
        strip()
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
            )
    }

    pub(in crate::app::ui) fn review_popup(&self, w: &Window, cx: &Cx) -> Option<Div> {
        let p = &self.vcs.pulls;
        let editor = p.editor.as_ref()?;
        let review = p.review.as_ref()?;
        let draft = p.draft()?;
        let field = &draft.fields[editor];
        let viewport = w.viewport_size();
        let width = px(444.).min(viewport.width - px(20.));
        let height = viewport.height - px(24.);
        let mut pos = p.anchor;
        let up = pos.y > viewport.height / 2.;
        pos.y += if up { px(-17.) } else { px(17.) };
        pos.x = (pos.x - px(26.)).clamp(px(10.), viewport.width - width - px(10.));
        let thread = match editor {
            Editor::Reply(id) => review
                .discussion
                .review_threads
                .iter()
                .find(|t| t.comments.first().and_then(|c| c.database_id) == Some(*id)),
            _ => None,
        };
        let (title, detail, submit) = match editor {
            Editor::Line(a) => ("Line comment", label(a), "Done"),
            Editor::Reply(_) => (
                "Thread",
                thread.map(comments::location).unwrap_or_default(),
                "Post reply",
            ),
            Editor::Summary => (
                "Review",
                format!("#{}  ·  {}", review.pull.number, review.pull.title),
                "Submit review",
            ),
        };
        let line = matches!(editor, Editor::Line(_));
        let enabled = !p.sending && !p.busy && (line || p.can_submit(cx));
        let popup = panel()
            .debug_selector(|| "pr-popup".into())
            .w(width)
            .max_h(height)
            .track_focus(&p.popup_focus)
            .tab_group()
            .bg(tone(MENU))
            .border_color(tone(EDGE))
            .shadow_lg()
            .child(
                row()
                    .flex_none()
                    .h(px(42.))
                    .pl(px(14.))
                    .pr(px(7.))
                    .gap(px(8.))
                    .child(icon(if matches!(editor, Editor::Summary) {
                        "pull-request"
                    } else {
                        "messages"
                    }))
                    .child(heading(title))
                    .child(
                        fitted(detail, true)
                            .text_color(tone(MUTED))
                            .text_size(px(12.)),
                    )
                    .child(tool("close", "Close and Keep Draft", pr(P::Done), cx)),
            )
            .child(
                col()
                    .id("review-form")
                    .max_h(height - px(100.))
                    .overflow_y_scroll()
                    .px(px(13.))
                    .gap(px(10.))
                    .when_some(thread, |d, thread| {
                        d.child(
                            col()
                                .id("reply-thread")
                                .debug_selector(|| "pr-thread".into())
                                .flex_none()
                                .max_h(px(180.))
                                .overflow_y_scroll()
                                .gap(px(10.))
                                .children(
                                    thread.comments.iter().enumerate().map(comments::message),
                                ),
                        )
                    })
                    .when(
                        matches!(editor, Editor::Summary) && !review.discussion.viewer_did_author,
                        |d| d.child(summary::decisions(draft.decision, cx)),
                    )
                    .child(
                        div()
                            .debug_selector(|| "pr-input".into())
                            .flex_none()
                            .h(px(98.))
                            .bg(tone(BG))
                            .border_1()
                            .border_color(tone(if field.focus_handle(cx).is_focused(w) {
                                LINK
                            } else {
                                EDGE
                            }))
                            .p(px(8.))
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
                    )
                    .when(matches!(editor, Editor::Summary), |d| {
                        d.children(summary::pending(review, draft, cx))
                    })
                    .when(!p.error.is_empty(), |d| {
                        d.child(prose(&p.error).text_color(tone(DANGER)).flex_none())
                    }),
            )
            .child(
                row()
                    .h(px(56.))
                    .flex_none()
                    .px(px(13.))
                    .gap(px(7.))
                    .when(line, |d| {
                        d.child(
                            click("discard-note", pr(P::Remove(editor.clone())), cx)
                                .debug_selector(|| "pr-discard".into())
                                .text_color(tone(MUTED))
                                .h(px(28.))
                                .px(px(6.))
                                .child("Discard"),
                        )
                    })
                    .child(spacer())
                    .when(p.sending, |d| {
                        d.child(
                            row()
                                .debug_selector(|| "pr-progress".into())
                                .child(spinner("posting", cx)),
                        )
                    })
                    .when(line, |d| {
                        d.child(
                            button(
                                "review-note",
                                "Review & submit…",
                                pr(P::Edit(Editor::Summary)),
                                cx,
                            )
                            .debug_selector(|| "pr-review-note".into()),
                        )
                    })
                    .child(
                        primary_button(
                            "submit-pr",
                            submit,
                            pr(if line { P::Done } else { P::Submit }),
                            cx,
                        )
                        .debug_selector(|| "pr-submit".into())
                        .when(line, |d| {
                            d.child(div().text_size(px(12.)).opacity(0.8).child("⌘↵"))
                        })
                        .when(!enabled, |d| d.opacity(0.45).cursor_default()),
                    ),
            )
            .on_mouse_down_out(cx.listener(|v, _, w, cx| v.act(pr(P::Done), w, cx)));
        Some(
            div().absolute().inset_0().occlude().child(
                anchored()
                    .anchor(if up {
                        Corner::BottomLeft
                    } else {
                        Corner::TopLeft
                    })
                    .position(pos)
                    .snap_to_window_with_margin(px(10.))
                    .child(popup),
            ),
        )
    }
}
