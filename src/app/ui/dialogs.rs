use super::*;
use git::Operation as Op;
use options::control;

pub(crate) enum Body {
    Git(Op),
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
            Self::Git(op) => op,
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
            Push | PushBranch(_) => ("Push commits?", "Push", true),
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
                format!("Discard all staged and unstaged changes to {p}. This cannot be undone.")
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
                Body::Git(op) => self.act(A::Git(GitAction::Execute(op)), w, cx),
                Body::Upload(t) => self.start_transfer(*t, true, w, cx),
            }
        }
        cx.notify();
    }
    pub(crate) fn dialog_key(&mut self, key: &Keystroke, w: &mut Window, cx: &mut Cx) {
        let Some(d) = &self.dialog else { return };
        let m = key.modifiers;
        match key.key.as_str() {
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
    pub(super) fn dialog_view(&self, d: &Dialog, cx: &Cx) -> Div {
        let info = d.body.copy();
        let upload = matches!(d.body, Body::Upload(_));
        let content = panel()
            .w(px(440.))
            .bg(tone(RAISED))
            .border_color(tone(EDGE))
            .shadow_lg()
            .track_focus(&d.focus)
            .tab_group()
            .child(
                row()
                    .px(px(18.))
                    .pt(px(16.))
                    .gap(px(8.))
                    .child(icon(if upload { "upload" } else { "branch" }).size(px(16.)))
                    .child(heading(info.title).text_size(px(17.)).line_height(px(23.)))
                    .child(spacer())
                    .child(
                        control("dismiss-dialog", cx, |v, w, cx| {
                            v.close_dialog(false, w, cx)
                        })
                        .tab_stop(false)
                        .size(px(26.))
                        .justify_center()
                        .child(icon("close")),
                    ),
            )
            .child(
                col()
                    .id("dialog-info")
                    .overflow_y_scroll()
                    .max_h(px(240.))
                    .px(px(20.))
                    .pt(px(10.))
                    .pb(px(18.))
                    .gap(px(12.))
                    .child(
                        div()
                            .whitespace_normal()
                            .line_height(px(20.))
                            .text_color(tone(INK))
                            .child(info.description),
                    )
                    .when(!upload, |d| {
                        d.child(
                            row()
                                .gap(px(6.))
                                .text_size(px(12.))
                                .text_color(tone(MUTED))
                                .child(icon("folder").size(px(13.)))
                                .child(dim(name(&self.root)))
                                .child(icon("chevron-right").size(px(12.)))
                                .child(dim(self.branch.clone())),
                        )
                    }),
            )
            .child(d.actions(info.accept, info.caution, cx));
        backdrop().child(appear(cx, "confirm", content))
    }
}
impl Dialog {
    fn actions(&self, label: &'static str, caution: bool, cx: &Cx) -> Div {
        row()
            .flex_none()
            .px(px(16.))
            .py(px(12.))
            .gap(px(8.))
            .border_t_1()
            .border_color(tone(EDGE))
            .child(spacer())
            .child(
                control("cancel-dialog", cx, |v, w, cx| v.close_dialog(false, w, cx))
                    .track_focus(&self.cancel)
                    .px(px(11.))
                    .h(px(30.))
                    .child("Cancel"),
            )
            .child(
                keyboard_control(row().id("accept-dialog"))
                    .cursor_pointer()
                    .rounded(px(7.))
                    .active(|d| d.opacity(0.7))
                    .on_click(cx.listener(|v, _, w, cx| {
                        cx.stop_propagation();
                        v.close_dialog(true, w, cx)
                    }))
                    .track_focus(&self.accept)
                    .h(px(30.))
                    .px(px(12.))
                    .gap(px(8.))
                    .bg(tone(ACCENT))
                    .text_color(tone(ON_ACCENT))
                    .when(caution, |d| {
                        d.bg(Hsla::from(tone(DANGER)).opacity(0.13))
                            .text_color(tone(DANGER))
                    })
                    .hover(|d| d.opacity(0.86))
                    .child(label)
                    .child(div().text_size(px(12.)).opacity(0.82).child(if caution {
                        "⌘↵"
                    } else {
                        "↵"
                    })),
            )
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
            Op::Restore("notes.txt".into()),
            Op::Delete("topic".into()),
            Op::Rebase("main".into()),
            Op::Push,
        ] {
            assert!(Body::Git(op).copy().caution);
        }
    }
}
