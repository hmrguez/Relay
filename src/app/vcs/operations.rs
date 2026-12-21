use super::*;
impl Ide {
    pub(super) fn execute_git(&mut self, op: Op, w: &mut Window, cx: &mut Cx) {
        if self.vcs.busy {
            return;
        }
        if self.editor.buffers.values().any(|b| b.dirty()) && !matches!(op, Op::Fetch | Op::Push) {
            self.status = "Save editor changes before modifying Git".into();
            return;
        }
        let root = self.root.clone();
        let id = self.load_id;
        self.vcs.busy = true;
        let title = op.label();
        self.status = format!("{title}…");
        let commit = matches!(op, Op::Commit { .. });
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
                let ok = result.is_ok();
                let output = result.unwrap_or_else(|e| e.to_string());
                if !ok || output.contains("Push failed:") {
                    v.zoom = None;
                    g.visible = true;
                    g.console = true;
                    v.shells.visible = false
                }
                if ok && commit {
                    g.amend = false;
                    g.message.update(cx, |s, cx| s.set_value("", w, cx));
                    g.indexes.changes.take();
                    g.checked.clear()
                }
                g.indexes.console.take();
                g.output = format!("> {title}\n{}\n\n{}", output.trim(), g.output)
                    .chars()
                    .take(50000)
                    .collect();
                v.status = if ok {
                    format!("{title} · Done")
                } else {
                    output
                };
                v.reload_clean(w, cx);
                v.refresh(cx);
                v.git_refresh(
                    commit && ok && v.page == Page::Review && v.vcs.revision.is_none(),
                    cx,
                );
                cx.notify()
            });
        })
        .detach()
    }
}
