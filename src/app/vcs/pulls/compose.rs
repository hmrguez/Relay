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
    pub head: String,
}

impl Draft {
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
    fn edit(&mut self, editor: Editor, w: &mut Window, cx: &mut Cx) {
        let Some(r) = &self.review else { return };
        let draft = self.drafts.entry(r.pull.url.clone()).or_default();
        if draft.notes(cx).is_empty() {
            draft.head.clone_from(&r.pull.head_ref_oid)
        } else if draft.head != r.pull.head_ref_oid && matches!(editor, Editor::Line(_)) {
            self.error =
                "Remove the previous revision’s notes in Review before adding new ones.".into();
            return;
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
        self.browsing = false;
        self.editor = Some(editor);
        self.error.clear();
        w.focus(&field.focus_handle(cx));
    }
}

impl Ide {
    pub(super) fn compose(&mut self, editor: Editor, w: &mut Window, cx: &mut Cx) {
        self.panel = Panel::Pulls;
        self.vcs.pulls.edit(editor, w, cx)
    }
    pub(super) fn submit_review(&mut self, w: &mut Window, cx: &mut Cx) {
        let p = &mut self.vcs.pulls;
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
                if (!notes.is_empty() && draft.head != pull.head_ref_oid)
                    || (review.discussion.viewer_did_author && draft.decision != Decision::Comment)
                {
                    return;
                }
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
        w.focus(&self.sidebar_focus);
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
                        p.tab = Tab::Comments;
                        p.thread = None;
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
                                if let Editor::Reply(id) = editor {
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
