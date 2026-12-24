use super::*;
impl Ide {
    pub(super) fn execute_git(&mut self, op: Op, w: &mut Window, cx: &mut Cx) {
        if self.vcs.busy {
            return;
        }
        if self.editor.buffers.values().any(|b| b.dirty())
            && !matches!(op, Op::Fetch | Op::Push | Op::RetryPush(_))
        {
            self.status = "Save editor changes before modifying Git".into();
            return;
        }
        let root = self.root.clone();
        let id = self.load_id;
        self.vcs.busy = true;
        let preserve_retry = matches!(op, Op::Fetch | Op::Stage(_) | Op::Unstage(_));
        let title = op.label();
        self.status = format!("{title}…");
        let submitted = if let Op::Commit {
            paths, msg, amend, ..
        } = &op
        {
            let checks = paths
                .iter()
                .filter_map(|file| {
                    let slot = self.vcs.checked.get(&file.path)?;
                    Some((file.path.clone(), slot.clone()))
                })
                .collect::<Vec<_>>();
            Some((self.vcs.draft_revision, msg.clone(), *amend, checks))
        } else {
            None
        };
        let commit = submitted.is_some();
        let task = cx
            .background_executor()
            .spawn(async move { git::run(&root, &op) });
        cx.spawn_in(w, async move |weak, cx| {
            let result = task.await;
            let _ = weak.update_in(cx, |v, w, cx| {
                if id != v.load_id {
                    return;
                }
                let g = &mut v.vcs;
                g.busy = false;
                let committed = commit && result.is_ok();
                if !matches!(result, Ok(git::Outcome::Complete(_))) {
                    v.zoom = None;
                    g.visible = true;
                    g.console = true;
                    v.shells.visible = false
                }
                let output = match result {
                    Ok(git::Outcome::Complete(output)) => {
                        if !preserve_retry {
                            g.retry_push = None;
                        }
                        v.status = format!("{title} · Done");
                        output
                    }
                    Ok(git::Outcome::PushFailed {
                        commit,
                        error,
                        retry,
                    }) => {
                        g.retry_push = retry;
                        v.status = "Committed locally. Push failed.".into();
                        format!("{}\n{}\n{error}", commit.trim_end(), v.status)
                    }
                    Err(error) => {
                        v.status = error.to_string();
                        v.status.clone()
                    }
                };
                if committed && let Some((revision, message, amend, checks)) = submitted {
                    // A hook or push can finish after the next draft is underway.
                    if g.draft_revision == revision
                        && g.amend == amend
                        && g.message.read(cx).value().as_str() == message
                    {
                        g.amend = false;
                        g.message.update(cx, |s, cx| s.set_value("", w, cx));
                    }
                    for (path, slot) in checks {
                        if g.checked
                            .get(&path)
                            .is_some_and(|active| Arc::ptr_eq(active, &slot))
                        {
                            g.checked.remove(&path);
                        }
                    }
                }
                g.output = format!("> {title}\n{}\n\n{}", output.trim(), g.output)
                    .chars()
                    .take(50000)
                    .collect();
                v.reload_clean(w, cx);
                v.refresh(cx);
                v.git_refresh(
                    committed && v.page == Page::Review && v.vcs.revision.is_none(),
                    cx,
                );
                cx.notify()
            });
        })
        .detach()
    }
}
