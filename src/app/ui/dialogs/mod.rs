mod presets;
mod run;
mod view;
use super::*;
use git::Operation as Op;
use options::control;

pub(crate) enum Body {
    Run(Box<crate::app::runs::RunForm>),
    Git(Op),
    Discard(PathBuf),
    RetrySession(SessionAction, String),
    Upload(Box<connections::Transfer>),
}

pub(crate) struct Dialog {
    body: Body,
    focus: FocusHandle,
    cancel: FocusHandle,
    accept: FocusHandle,
    previous: Option<FocusHandle>,
}

struct ConfirmationText {
    title: &'static str,
    description: String,
    accept: &'static str,
    caution: bool,
}

impl Body {
    fn copy(&self) -> ConfirmationText {
        let op = match self {
            Self::Run(_) => unreachable!("Run forms have their own view"),
            Self::Git(op) => op,
            Self::RetrySession(_, message) => {
                return ConfirmationText {
                    title: "Couldn’t start session",
                    description: message.clone(),
                    accept: "Retry",
                    caution: false,
                };
            }
            Self::Discard(path) => {
                return ConfirmationText {
                    title: "Discard unsaved draft?",
                    description: format!(
                        "Close {} and permanently discard its unsaved text? Files on disk will be left alone.",
                        path.display()
                    ),
                    accept: "Discard draft",
                    caution: true,
                };
            }
            Self::Upload(t) => {
                return ConfirmationText {
                    title: "Upload file?",
                    description: format!(
                        "{}\n→ s3://{}/{}\n\nThis replaces any object with the same key.",
                        t.path.display(),
                        t.source.database,
                        t.key
                    ),
                    accept: "Upload",
                    caution: true,
                };
            }
        };
        use Op::*;
        let (title, accept, caution) = match op {
            Switch(_, true) | CreateFrom(..) => ("Create branch?", "Create and switch", false),
            Switch(_, false) | Track(_) | Detach(_) => ("Check out revision?", "Check out", false),
            Rename(..) => ("Rename branch?", "Rename", false),
            Delete(_) => ("Delete local branch?", "Delete branch", true),
            Worktree(..) => ("Create worktree?", "Create worktree", false),
            Merge(_) => ("Merge branches?", "Merge", false),
            Rebase(_) | SwitchRebase(..) => ("Rebase branch?", "Rebase", true),
            SwitchUpdate(_) => ("Switch and update?", "Switch and update", false),
            Push | PushBranch(_) | RetryPush(_) => ("Push commits?", "Push", true),
            Pull => ("Update project?", "Pull", false),
            Stash => ("Stash changes?", "Stash", false),
            Apply => ("Apply latest stash?", "Apply stash", false),
            CherryPick(_) => ("Cherry-pick commit?", "Cherry-pick", false),
            Revert(_) => ("Revert commit?", "Revert", false),
            Restore(_) => ("Discard changes?", "Discard changes", true),
            Commit { push: true, .. } => ("Commit and push?", "Commit and push", true),
            Commit { amend: true, .. } => ("Amend commit?", "Amend", true),
            Commit { .. } => ("Commit changes?", "Commit", false),
            Fetch => ("Fetch changes?", "Fetch", false),
            Stage(_) => ("Stage changes?", "Stage", false),
            Unstage(_) => ("Unstage changes?", "Unstage", false),
        };
        let description = match op {
            Switch(b, true) => format!("Create {b} from the current branch and switch to it."),
            CreateFrom(base, b) => format!("Create {b} from {base} and switch to it."),
            Delete(b) => {
                format!("Delete {b} locally if it has been merged. The remote branch will be kept.")
            }
            Restore(p) => {
                format!(
                    "Discard staged and unstaged changes to {}? The Git console will show the local backup location.",
                    p.path
                )
            }
            Rebase(_) | SwitchRebase(..) => {
                format!("{}. This rewrites local commit history.", op.label())
            }
            _ => format!("{}.", op.label()),
        };
        ConfirmationText {
            title,
            description,
            accept,
            caution,
        }
    }
}
impl Ide {
    pub(crate) fn show_dialog(&mut self, body: Body, w: &mut Window, cx: &mut Cx) {
        self.editor.docs.dismiss(cx);
        self.drag = None;
        let dialog = Dialog {
            body,
            focus: cx.focus_handle(),
            cancel: cx.focus_handle().tab_stop(true),
            accept: cx.focus_handle().tab_stop(true),
            previous: w.focused(cx),
        };
        // Start on the container. The key-up that opened the dialog must
        // never activate a newly mounted button.
        w.focus(&dialog.focus);
        self.dialog = Some(dialog);
        cx.notify();
    }
    pub(crate) fn close_dialog(&mut self, accept: bool, w: &mut Window, cx: &mut Cx) {
        let Some(dialog) = self.dialog.take() else {
            return;
        };
        if let Some(previous) = dialog.previous {
            w.focus(&previous)
        } else {
            self.focus_page(w, cx)
        }
        if accept {
            match dialog.body {
                Body::Run(_) => (),
                Body::RetrySession(action, _) => self.act(A::Sessions(action), w, cx),
                Body::Discard(path) => self.discard_draft(path, w, cx),
                Body::Git(op) => self.act(A::Git(GitAction::Execute(op)), w, cx),
                Body::Upload(t) => self.start_transfer(*t, true, w, cx),
            }
        }
        cx.notify();
    }
    pub(crate) fn dialog_key(&mut self, key: &Keystroke, w: &mut Window, cx: &mut Cx) {
        let Some(d) = &self.dialog else { return };
        let m = key.modifiers;
        let form = match &d.body {
            Body::Run(f) => Some(f),
            _ => None,
        };
        match key.key.as_str() {
            "escape" if form.is_some_and(|f| f.deleting) => self.toggle_delete(w, cx),
            "escape" => self.close_dialog(false, w, cx),
            "w" if m.platform => self.close_dialog(false, w, cx),
            "tab" => {
                if m.shift {
                    w.focus_prev()
                } else {
                    w.focus_next()
                }
                if !d.focus.contains_focused(w, cx) {
                    w.focus(if m.shift { &d.accept } else { &d.cancel });
                }
            }
            "enter"
                if form.is_some_and(|f| {
                    !f.deleting
                        && (m.platform
                            || f.fields
                                .iter()
                                .any(|field| field.focus_handle(cx).is_focused(w)))
                }) =>
            {
                self.save_run(m.platform, w, cx)
            }
            _ if form.is_some() => return,
            "enter" if m.platform => self.close_dialog(true, w, cx),
            "enter" if d.focus.is_focused(w) => {
                if d.body.copy().caution {
                    w.focus(&d.cancel)
                } else {
                    self.close_dialog(true, w, cx)
                }
            }
            "right" | "left" => w.focus(if key.key == "right" {
                &d.accept
            } else {
                &d.cancel
            }),
            _ => return,
        }
        cx.stop_propagation();
        w.prevent_default();
        cx.notify()
    }
}
#[cfg(test)]
mod tests {
    use super::{Body, Op};

    #[test]
    fn confirmations_identify_targets_and_guard_destructive_actions() {
        let create = Body::Git(Op::CreateFrom("main".into(), "topic".into())).copy();
        assert!(create.description.contains("topic from main"));
        assert!(!create.caution);
        for op in [
            Op::Restore(Default::default()),
            Op::Delete("topic".into()),
            Op::Rebase("main".into()),
            Op::Push,
        ] {
            assert!(Body::Git(op).copy().caution);
        }
    }
}
