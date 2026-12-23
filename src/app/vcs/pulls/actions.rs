use super::*;
impl IdeAction for Action {
    fn perform(self, ide: &mut Ide, w: &mut Window, cx: &mut Cx) {
        let p = &mut ide.vcs.pulls;
        if p.sending {
            return;
        }
        if p.busy && !p.browsing && !matches!(self, Self::Back | Self::Web | Self::Done) {
            return;
        }
        match self {
            Self::Edit(editor) => ide.compose(editor, w, cx),
            Self::Remove(key) => {
                if let Some(r) = &p.review
                    && let Some(draft) = p.drafts.get_mut(&r.pull.url)
                {
                    draft.fields.remove(&key);
                    draft.reconcile(r, cx);
                    if p.editor.as_ref() == Some(&key) {
                        p.editor = None;
                        ide.focus_page(w, cx)
                    }
                }
            }
            Self::Decide(decision) => {
                if let Some(r) = &p.review
                    && let Some(draft) = p.drafts.get_mut(&r.pull.url)
                {
                    if draft.matches(r) {
                        draft.decision = decision;
                    }
                }
            }
            Self::Done => {
                p.editor = None;
                p.error.clear();
                ide.focus_page(w, cx)
            }
            Self::Submit => ide.submit_review(w, cx),
            Self::Filter(scope) => {
                p.scope = scope;
                p.rows.clear();
                p.cursor = 0;
                p.limit = 100;
                p.scroll = Default::default();
                w.focus(&p.search.focus_handle(cx));
                ide.list_pulls(cx)
            }
            Self::More => {
                p.limit += 100;
                ide.list_pulls(cx)
            }
            Self::Refresh => {
                if p.busy {
                    return;
                }
                if !p.browsing
                    && let Some(r) = &p.review
                {
                    let pull = r.pull.clone();
                    ide.load_pull(pull, w, cx)
                } else {
                    ide.list_pulls(cx)
                }
            }
            Self::Open(index) => {
                let showing = ide.vcs.pull_index().is_some();
                let p = &mut ide.vcs.pulls;
                if let Some(pull) = p.rows.get(index).cloned() {
                    p.cursor = p
                        .matching(cx)
                        .iter()
                        .position(|i| *i == index)
                        .unwrap_or_default();
                    if showing
                        && p.review.as_ref().is_some_and(|r| {
                            r.pull.url == pull.url
                                && r.pull.head_ref_oid == pull.head_ref_oid
                                && r.pull.base_ref_oid == pull.base_ref_oid
                        })
                    {
                        p.browsing = false;
                        p.error.clear();
                        p.tab = Tab::Files;
                        ide.vcs.queues[1].active = false;
                        p.thread = None;
                        p.editor = None;
                        ide.visit(Page::Review, cx);
                        ide.focus_page(w, cx);
                    } else {
                        ide.load_pull(pull, w, cx)
                    }
                }
            }
            Self::Stack(next) => {
                if p.busy {
                    return;
                }
                let Some(pull) = p
                    .current()
                    .and_then(|r| r.stack.as_ref())
                    .and_then(|stack| stack.step(next))
                else {
                    return;
                };
                if let Some(cursor) = p
                    .matching(cx)
                    .iter()
                    .position(|&i| p.rows[i].url == pull.url)
                {
                    p.cursor = cursor;
                    p.scroll.scroll_to_item(cursor, ScrollStrategy::Center);
                }
                ide.load_pull(pull, w, cx)
            }
            Self::Back => {
                if p.busy && ide.vcs.diff.loading && ide.vcs.diff.path.is_empty() {
                    ide.vcs.diff = Arc::new(Diff {
                        message: "Select a pull request".into(),
                        ..Default::default()
                    });
                }
                p.editor = None;
                p.opening = None;
                p.browsing = true;
                p.generation += 1;
                p.busy = false;
                p.error.clear();
                w.focus(&p.search.focus_handle(cx));
            }
            Self::Web => {
                if let Some(pull) = p.current() {
                    cx.open_url(&pull.url)
                }
            }
            Self::Tab(tab) => {
                p.editor = None;
                if tab != Tab::Comments && cx.global::<Preferences>().behavior.groups(true) {
                    ide.panel = Panel::Pulls;
                    p.browsing = false;
                    return ide.group_action(groups::Action::Show(tab == Tab::Groups), w, cx);
                }
                if tab == Tab::Groups {
                    return;
                }
                ide.vcs.queues[1].active = false;
                p.tab = tab;
                p.thread = None;
                ide.panel = Panel::Pulls;
                p.browsing = false;
                w.focus(&ide.sidebar_focus)
            }
            Self::Viewed(i) => {
                if !p.viewed.remove(&i) {
                    p.viewed.insert(i);
                }
            }
            Self::File(i) => {
                p.thread = None;
                ide.visit(Page::Review, cx);
                ide.pull_file(i, None, cx);
                ide.focus_page(w, cx);
            }
            Self::Step(next) => {
                ide.step_pull_file(next, false, w, cx);
            }
            Self::Thread(index) => {
                let Some(review) = &p.review else { return };
                let Some(thread) = review.discussion.review_threads.get(index) else {
                    return;
                };
                p.browsing = false;
                ide.panel = Panel::Pulls;
                p.editor = None;
                ide.vcs.queues[1].active = false;
                p.tab = Tab::Comments;
                p.thread = Some(index);
                if !thread.is_outdated
                    && let Some(i) = review.files.iter().position(|f| f.filename == thread.path)
                {
                    let target = thread
                        .line
                        .map(|line| Target::Line(thread.diff_side == "LEFT", line));
                    ide.visit(Page::Review, cx);
                    ide.pull_file(i, target, cx);
                    ide.focus_page(w, cx)
                }
            }
        }
    }
}
impl Ide {
    pub(in crate::app) fn pull_key(
        &mut self,
        key: &Keystroke,
        w: &mut Window,
        cx: &mut Cx,
    ) -> bool {
        if key.modifiers.modified() {
            return false;
        }
        let p = &mut self.vcs.pulls;
        let k = key.key.as_str();
        let sidebar = self.panel == Panel::Pulls && self.sidebar_focus.is_focused(w);
        let action = if self.panel == Panel::Pulls
            && p.browsing
            && (sidebar || p.search.focus_handle(cx).is_focused(w))
        {
            let indices = p.matching(cx);
            match k {
                "up" | "down" => {
                    p.cursor = if k == "up" {
                        p.cursor.saturating_sub(1)
                    } else {
                        (p.cursor + 1).min(indices.len().saturating_sub(1))
                    };
                    p.scroll.scroll_to_item(p.cursor, ScrollStrategy::Center);
                    return true;
                }
                "enter" if p.cursor < indices.len() => Action::Open(indices[p.cursor]),
                "escape" => {
                    self.focus_page(w, cx);
                    return true;
                }
                _ => return false,
            }
        } else if self.page == Page::Review
            && (sidebar || self.workspace_focus.is_focused(w))
            && self.vcs.pull_source().is_some()
        {
            match k {
                "j" | "k" if self.group_mode().is_none() => {
                    self.act(IdeCommand::Git(GitAction::Next(k == "j")), w, cx);
                    return true;
                }
                "[" | "]" => Action::Step(k == "]"),
                "escape" if self.panel == Panel::Pulls && !self.vcs.pulls.browsing => Action::Back,
                _ => return false,
            }
        } else {
            return false;
        };
        self.act(IdeCommand::Git(GitAction::Pull(action)), w, cx);
        true
    }
}
