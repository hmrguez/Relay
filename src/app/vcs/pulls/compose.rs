use super::*;
use api::{Anchor, Decision, Submission};

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Editor {
    Summary,
    Line(Anchor),
    Reply(u64),
}

#[derive(Default)]
pub struct Draft {
    pub decision: Decision,
    pub fields: HashMap<Editor, Field>,
    head: String,
    base: String,
    base_name: String,
    merge_base: String,
}

impl Draft {
    pub fn matches(&self, r: &Review) -> bool {
        self.head == r.pull.head_ref_oid
            && self.base == r.pull.base_ref_oid
            && self.base_name == r.pull.base_ref_name
            && self.merge_base == r.base
    }
    pub(super) fn reconcile(&mut self, r: &Review, cx: &App) {
        if !self.matches(r) {
            self.decision = Decision::Comment;
            // Keep old notes attached to their original comparison until removed.
            if self.notes(cx).is_empty() {
                self.head.clone_from(&r.pull.head_ref_oid);
                self.base.clone_from(&r.pull.base_ref_oid);
                self.base_name.clone_from(&r.pull.base_ref_name);
                self.merge_base.clone_from(&r.base);
            }
        }
    }
    pub fn notes(&self, cx: &App) -> Vec<(Anchor, String)> {
        let mut notes = self
            .fields
            .iter()
            .filter_map(|(key, f)| {
                let Editor::Line(anchor) = key else {
                    return None;
                };
                let text = f.read(cx).value();
                (!text.trim().is_empty()).then(|| (anchor.clone(), text.to_string()))
            })
            .collect::<Vec<_>>();
        notes.sort_by(|(a, _), (b, _)| a.path.cmp(&b.path).then(a.line.cmp(&b.line)));
        notes
    }
}

impl Pulls {
    pub fn draft(&self) -> Option<&Draft> {
        self.drafts.get(&self.review.as_ref()?.pull.url)
    }
    pub fn can_submit(&self, cx: &App) -> bool {
        let (Some(editor), Some(draft), Some(r)) = (&self.editor, self.draft(), &self.review)
        else {
            return false;
        };
        let empty = draft.fields[editor].read(cx).value().trim().is_empty();
        match editor {
            Editor::Reply(_) => !empty,
            Editor::Summary => {
                let notes = !draft.notes(cx).is_empty();
                if !draft.matches(r)
                    || (r.discussion.viewer_did_author && draft.decision != Decision::Comment)
                {
                    return false;
                }
                match draft.decision {
                    Decision::Approve => true,
                    Decision::Changes => !empty,
                    Decision::Comment => !empty || notes,
                }
            }
            Editor::Line(_) => false,
        }
    }
    fn edit(&mut self, mut editor: Editor, w: &mut Window, cx: &mut Cx) {
        let Some(r) = &self.review else { return };
        let draft = self.drafts.entry(r.pull.url.clone()).or_default();
        draft.reconcile(r, cx);
        if !draft.matches(r) && matches!(editor, Editor::Line(_)) {
            // Surface stale notes in the popup even with the sidebar hidden.
            editor = Editor::Summary;
        }
        let field = draft.fields.entry(editor.clone()).or_insert_with(|| {
            let placeholder = match editor {
                Editor::Summary => "Review summary",
                Editor::Line(_) => "Leave a line comment",
                Editor::Reply(_) => "Reply to this thread",
            };
            let f = cx.new(|cx| {
                InputState::new(w, cx)
                    .multi_line(true)
                    .placeholder(placeholder)
            });
            cx.subscribe(&f, |_, _, _: &InputEvent, cx| cx.notify())
                .detach();
            f
        });
        if self.editor.is_none() {
            self.anchor = w.mouse_position();
        }
        self.editor = Some(editor);
        self.error.clear();
        w.focus(&field.focus_handle(cx));
    }
}

impl Ide {
    pub(super) fn compose(&mut self, editor: Editor, w: &mut Window, cx: &mut Cx) {
        self.vcs.pulls.edit(editor, w, cx)
    }
    pub(super) fn submit_review(&mut self, w: &mut Window, cx: &mut Cx) {
        let p = &mut self.vcs.pulls;
        if p.busy || !p.can_submit(cx) {
            return;
        }
        let (Some(review), Some(editor), Some(draft)) = (&p.review, p.editor.clone(), p.draft())
        else {
            return;
        };
        let pull = review.pull.clone();
        let body = draft.fields[&editor].read(cx).value().to_string();
        let submission = match editor {
            Editor::Reply(id) => Submission::Reply(id, body),
            Editor::Summary => {
                let notes = draft.notes(cx);
                Submission::Review {
                    decision: draft.decision,
                    body,
                    notes,
                }
            }
            Editor::Line(_) => return,
        };
        let root = self.root.clone();
        let id = self.load_id;
        p.sending = true;
        p.error.clear();
        self.focus_page(w, cx);
        let task = cx.background_executor().spawn(async move {
            submission.send(&root, &pull)?;
            Ok::<_, anyhow::Error>(api::discussion(&root, &pull))
        });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                if v.load_id != id {
                    return;
                }
                let p = &mut v.vcs.pulls;
                p.sending = false;
                match result {
                    Err(e) => p.error = e.to_string(),
                    Ok(updated) => {
                        let Some(r) = &mut p.review else { return };
                        let draft = p.drafts.get_mut(&r.pull.url).unwrap();
                        let reply = matches!(editor, Editor::Reply(_));
                        if reply {
                            draft.fields.remove(&editor);
                        } else {
                            draft
                                .fields
                                .retain(|key, _| matches!(key, Editor::Reply(_)));
                            draft.decision = Decision::Comment;
                        }
                        p.editor = None;
                        v.status = if reply {
                            "Reply posted"
                        } else {
                            "Review submitted"
                        }
                        .into();
                        match updated {
                            Ok(d)
                                if d.head_ref_oid == r.pull.head_ref_oid
                                    && d.base_ref_oid == r.pull.base_ref_oid =>
                            {
                                if p.thread.is_some()
                                    && let Editor::Reply(id) = editor
                                {
                                    p.thread = d.review_threads.iter().position(|t| {
                                        t.comments.first().and_then(|c| c.database_id) == Some(id)
                                    })
                                }
                                r.discussion = d;
                            }
                            _ => {
                                p.error =
                                    "Posted successfully. Refresh to see the latest discussion."
                                        .into()
                            }
                        }
                    }
                }
                cx.notify()
            });
        })
        .detach()
    }
}

impl Ide {
    pub(in crate::app) fn review_popup_key(
        &mut self,
        key: &Keystroke,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        let p = &self.vcs.pulls;
        let Some(editor) = &p.editor else { return };
        match key.key.as_str() {
            "tab" => {
                if key.modifiers.shift {
                    w.focus_prev()
                } else {
                    w.focus_next()
                }
                if !p.popup_focus.contains_focused(w, cx)
                    && let Some(draft) = p.draft()
                {
                    w.focus(&draft.fields[editor].focus_handle(cx));
                }
            }
            "escape" => Action::Done.perform(self, w, cx),
            "w" if key.modifiers.platform => Action::Done.perform(self, w, cx),
            "enter" if key.modifiers.platform && matches!(editor, Editor::Line(_)) => {
                Action::Done.perform(self, w, cx)
            }
            _ => return,
        }
        cx.stop_propagation();
        w.prevent_default();
        cx.notify();
    }
}
