use super::*;
impl Ide {
    pub(in crate::app) fn group_key(
        &mut self,
        key: &Keystroke,
        w: &mut Window,
        cx: &mut Cx,
    ) -> bool {
        let Some(i) = self.group_mode() else {
            return false;
        };
        let prefs = cx.global::<Preferences>().behavior;
        let q = &self.vcs.queues[i];
        if q.level == Level::Search
            && !key.modifiers.modified()
            && q.search
                .as_ref()
                .is_some_and(|s| s.focus_handle(cx).is_focused(w))
        {
            let action = match key.key.as_str() {
                "enter" => q.ids().first().copied().map(Action::Select),
                "escape" => Some(Action::Overview),
                _ => return false,
            };
            if let Some(action) = action {
                self.act(IdeCommand::Git(GitAction::Guided(action)), w, cx)
            }
            return true;
        }
        if !prefs.available(i, q)
            || !prefs.group_keys
            || key.modifiers.modified()
            || self.page != Page::Review
            || !(self.workspace_focus.is_focused(w) || self.sidebar_focus.is_focused(w))
        {
            return false;
        }
        let action = match key.key.as_str() {
            "j" | "k" => GitAction::Next(key.key == "j"),
            "enter" => GitAction::Guided(Action::Inspect),
            "escape" if q.comparing => GitAction::Guided(Action::Compare(false)),
            "escape" => GitAction::Guided(if self.vcs.queues[i].level == Level::Overview {
                Action::Show(false)
            } else {
                Action::Overview
            }),
            _ => return false,
        };
        self.act(IdeCommand::Git(action), w, cx);
        true
    }

    pub(in crate::app) fn select_review_line(&mut self, left: bool, line: usize, cx: &mut Cx) {
        let Some(i) = self.group_mode() else { return };
        if self.active_groups().is_none() {
            return;
        }
        let q = &mut self.vcs.queues[i];
        let file = q.outline.edits[q.current.unwrap()].file;
        if let Some(id) = q
            .outline
            .edits
            .iter()
            .position(|e| e.file == file && e.spans[usize::from(!left)].lines.contains(&line))
        {
            q.current = Some(id);
            q.anchor = Some((left, line));
            if let Level::Group(_) = q.level {
                q.level = Level::Group(q.outline.owners[id])
            }
            q.expose_current();
            q.reveal();
            self.vcs.finish_jump(Some(pulls::Target::Line(left, line)));
            cx.notify()
        }
    }
}
