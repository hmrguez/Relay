use super::*;
impl Vcs {
    pub(in crate::app) fn apply_defaults(
        &mut self,
        old: preferences::Behavior,
        new: preferences::Behavior,
    ) {
        if old.log_branches != new.log_branches {
            self.branches = new.log_branches;
        }
        if old.unified_width != new.unified_width {
            self.manual_layout = false;
        }
        if old.expand_diff != new.expand_diff {
            self.expanded = new.expand_diff;
            self.scroll_hunk();
        }
    }
}

impl IdeAction for GitAction {
    fn perform(self, ide: &mut Ide, w: &mut Window, cx: &mut Cx) {
        use GitAction::*;
        let g = &mut ide.vcs;
        match self {
            ReviewRange(range) => ide.review_range(range, w, cx),
            Guided(action) => ide.group_action(action, w, cx),
            Pull(action) => action.perform(ide, w, cx),
            Toggle => {
                g.visible = !g.visible;
                g.console = false;
                ide.shells.visible = false;
                if g.visible {
                    w.focus(&g.log_focus);
                    ide.git_refresh(false, cx)
                } else {
                    ide.focus_page(w, cx)
                }
            }
            Refresh if ide.panel == Panel::Commit && (g.queues[0].active || g.queues[2].active) => {
                ide.group_action(groups::Action::Refresh, w, cx)
            }
            Refresh => ide.git_refresh(false, cx),
            Console(on) => {
                g.console = on;
                if !on {
                    w.focus(&g.log_focus)
                }
            }
            Branches => g.branches = !g.branches,
            More => {
                g.filter.limit = g.log.len() + 500;
                ide.git_refresh(false, cx)
            }
            Filter(f) => {
                g.visible = true;
                g.console = false;
                ide.shells.visible = false;
                g.filter = f;
                g.selected = None;
                g.files.clear();
                g.log_scroll = UniformListScrollHandle::new();
                w.focus(&g.log_focus);
                ide.git_refresh(false, cx)
            }
            Select(i) => {
                w.focus(&g.log_focus);
                ide.select_commit(i, cx)
            }
            CompareFile(path, base) => {
                g.queues[0].active = false;
                ide.visit(Page::Review, cx);
                ide.load_diff(path, Some(git::Revision::Against(base)), false, cx);
                ide.focus_page(w, cx)
            }
            Diff(p, h) => {
                ide.show_diff(p, h, cx);
                ide.focus_page(w, cx)
            }
            Expand => {
                g.expanded = !g.expanded;
                g.scroll_hunk()
            }
            ToggleDiff(on) => {
                g.manual_layout = true;
                g.unified = on;
                g.horizontal.reset();
                g.scroll_hunk()
            }
            CommitFile => {
                if let Some(p) = ide.git_file()
                    && ide.save_all(w, cx)
                {
                    ide.panel = Panel::Commit;
                    ide.vcs.checked.clear();
                    ide.check_files(vec![p], cx);
                    ide.git_refresh(false, cx);
                    w.focus(&ide.vcs.message.focus_handle(cx));
                }
            }
            Next(next) => ide.next_difference(next, w, cx),
            Check(p) => {
                if g.checked.remove(&p).is_none() {
                    ide.check_files(vec![p], cx);
                }
            }
            Fold(new) => g.folded[new as usize] ^= true,
            Group(new) => {
                let paths = g
                    .repo
                    .changes
                    .iter()
                    .filter(|c| (c.code == "??") == new)
                    .map(|c| c.path.clone())
                    .collect::<Vec<_>>();
                if paths.iter().all(|p| g.checked.contains_key(p)) {
                    for p in paths {
                        g.checked.remove(&p);
                    }
                } else {
                    ide.check_files(paths, cx)
                }
            }
            Amend => {
                g.amend = !g.amend;
                g.draft_revision += 1;
                let message = if g.amend {
                    g.draft = g.message.read(cx).value().into();
                    g.repo.last.clone()
                } else {
                    g.draft.clone()
                };
                Message(message).perform(ide, w, cx)
            }
            Message(s) => g.message.update(cx, |m, cx| {
                m.set_value(s, w, cx);
                m.focus(w, cx)
            }),
            Commit(push) => {
                if g.busy {
                    return;
                }
                if g.checked.is_empty() && !g.amend {
                    ide.status = "Select files to commit".into();
                    return;
                }
                if g.message.read(cx).value().trim().is_empty() {
                    w.focus(&g.message.focus_handle(cx));
                    ide.status = "Enter a commit message".into();
                    return;
                }
                let Some(paths) = g.selected_files() else {
                    ide.status = "Wait for file verification".into();
                    return;
                };
                let op = Op::Commit {
                    paths,
                    msg: g.message.read(cx).value().to_string(),
                    amend: g.amend,
                    push,
                };
                if push || g.amend {
                    Run(op).perform(ide, w, cx)
                } else {
                    ide.execute_git(op, w, cx)
                }
            }
            Run(op) => ide.show_dialog(ui::dialogs::Body::Git(op), w, cx),
            Execute(op) => ide.execute_git(op, w, cx),
            CloseMenu => g.menu = None,
            Menu(anchor) => {
                let Page::File(p) = &ide.page else { return };
                let Some(buffer) = ide.editor.raw_buffer(p) else {
                    return;
                };
                let field = &buffer.input;
                let (range, pos) = field.update(cx, |s, cx| {
                    let r = s.selected_text_range(false, w, cx).unwrap().range;
                    let t = s.text();
                    let a = t.offset_to_position(t.offset_utf16_to_offset(r.start));
                    let b = t.offset_to_position(t.offset_utf16_to_offset(r.end));
                    let end = if b.character == 0 && b.line > a.line {
                        b.line
                    } else {
                        b.line + 1
                    };
                    let bounds = s.bounds_for_range(
                        r,
                        Bounds::new(ide.editor.origin, Default::default()),
                        w,
                        cx,
                    );
                    (
                        (a.line as usize + 1, end as usize),
                        bounds.map(|b| b.bottom_left()),
                    )
                });
                g.range = range;
                g.menu_index = 0;
                g.menu = Some(anchor.or(pos).unwrap_or(w.mouse_position()))
            }
            History(lines) => {
                if let Some(p) = ide.git_file() {
                    let filter = git::Filter {
                        file: Some(p),
                        lines: lines.then_some(ide.vcs.range),
                        ..Default::default()
                    };
                    Filter(filter).perform(ide, w, cx)
                }
            }
            Blame => {
                let Some(p) = ide.git_file() else { return };
                let root = ide.root.clone();
                let id = ide.load_id;
                let range = ide.vcs.range;
                ide.vcs.visible = true;
                ide.shells.visible = false;
                ide.vcs.console = true;
                let task = cx
                    .background_executor()
                    .spawn(async move { git::blame(&root, &p, range) });
                cx.spawn(async move |weak, cx| {
                    let text = task.await.unwrap_or_else(|e| e.to_string());
                    let _ = weak.update(cx, |v, cx| {
                        if id == v.load_id {
                            v.vcs.output = format!(
                                "Git Blame · lines {}–{}\n{text}\n{}",
                                range.0, range.1, v.vcs.output
                            );
                            cx.notify()
                        }
                    });
                })
                .detach()
            }
            FileDiff => {
                if let Some(p) = ide.git_file() {
                    ide.show_diff(p, None, cx)
                }
            }
            Copy(s) => cx.write_to_clipboard(ClipboardItem::new_string(s)),
        }
    }
}
