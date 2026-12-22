use super::*;
impl IdeAction for Action {
    fn perform(self, ide: &mut Ide, w: &mut Window, cx: &mut Cx) {
        let p = &mut ide.vcs.pulls;
        if p.busy && !p.browsing && self != Self::Back && self != Self::Web {
            return;
        }
        match self {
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
                if let Some(pull) = p.rows.get(index).cloned() {
                    p.cursor = p
                        .matching(cx)
                        .iter()
                        .position(|i| *i == index)
                        .unwrap_or_default();
                    ide.load_pull(pull, w, cx)
                }
            }
            Self::Back => {
                if p.busy
                    && p.review.is_none()
                    && ide.page == Page::Review
                    && ide.vcs.diff.path.is_empty()
                {
                    ide.vcs.diff = Arc::new(Diff {
                        message: "Select a pull request".into(),
                        ..Default::default()
                    });
                }
                p.browsing = true;
                p.generation += 1;
                p.busy = false;
                p.error.clear();
                w.focus(&p.search.focus_handle(cx));
            }
            Self::Web => {
                if let Some(r) = &p.review {
                    cx.open_url(&r.pull.url)
                }
            }
            Self::Tab(tab) => {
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
                "j" | "k" => {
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
