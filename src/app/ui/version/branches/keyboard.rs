use super::commands::run;
use super::*;
impl Ide {
    pub(super) fn branch_select(&mut self, i: usize, child: bool, w: &mut Window, cx: &mut Cx) {
        let rows = if child {
            let Some((b, _)) = &self.picker.branches.submenu else {
                return;
            };
            Rc::new(actions(&self.vcs.repo, b))
        } else {
            self.picker.selected = i;
            self.branch_rows(cx)
        };
        let Some(row) = rows.get(i) else {
            return;
        };
        match row.kind.clone() {
            Kind::Quick(a) | Kind::Action(a) => self.act(a, w, cx),
            Kind::Group(group) => {
                self.picker.branches.invalidate();
                self.picker.branches.reset();
                if !self.picker.branches.folded.remove(&group) {
                    self.picker.branches.folded.insert(group);
                }
            }
            Kind::Ref(b) => self.picker.branches.set_submenu(Some(b)),
        }
        cx.notify();
    }
    pub(super) fn dismiss_branches(&mut self, w: &mut Window, cx: &mut Cx) {
        self.picker.mode = None;
        self.picker.branches.reset();
        self.focus_page(w, cx);
        cx.notify()
    }
    pub(crate) fn branch_key(&mut self, key: &Keystroke, w: &mut Window, cx: &mut Cx) -> bool {
        let k = key.key.as_str();
        let Some(picker) = &self.picker.mode else {
            return false;
        };
        if !matches!(
            picker,
            Picker::Branches
                | Picker::BranchActions(_)
                | Picker::WorkingFiles(_)
                | Picker::BranchPrompt(_)
                | Picker::NewBranch
        ) {
            return false;
        }
        if k == "escape" || k == "left" && self.picker.branches.submenu.is_some() {
            if self.picker.branches.submenu.is_some() {
                self.picker.branches.reset()
            } else {
                self.dismiss_branches(w, cx)
            }
            return true;
        }
        if matches!(picker, Picker::BranchPrompt(_) | Picker::NewBranch) {
            if k != "enter" {
                return false;
            }
            let q = self.picker.filter.read(cx).value().trim().to_owned();
            if !q.is_empty() {
                let op = if let Picker::BranchPrompt(p) = picker {
                    p.operation(q)
                } else {
                    Op::Switch(q, true)
                };
                self.act(run(op), w, cx);
            }
            return true;
        }
        if !matches!(
            k,
            "enter" | "down" | "up" | "left" | "right" | "tab" | "home" | "end"
        ) || key.modifiers.platform
        {
            return false;
        }
        self.picker.branches.hover += 1;
        self.picker.branches.hovered = None;
        let child = self.picker.branches.submenu.is_some();
        let (rows, index, scroll) = if let Some((b, i)) = &self.picker.branches.submenu {
            (
                Rc::new(actions(&self.vcs.repo, b)),
                *i,
                &self.picker.branches.sub_scroll,
            )
        } else {
            (
                self.branch_rows(cx),
                self.picker.selected,
                &self.picker.results_scroll,
            )
        };
        let n = rows.len();
        if n == 0 {
            return true;
        }
        let i = index.min(n - 1);
        let quick = quick_count(&rows);
        let next = match k {
            "home" => 0,
            "end" => n - 1,
            "up" | "down" => vertical_step(i, n, quick, k == "down"),
            "tab" if key.modifiers.shift => (i + n - 1) % n,
            "tab" => (i + 1) % n,
            "left" if i < quick && quick > 1 => (i + quick - 1) % quick,
            "right" if i < quick && quick > 1 => (i + 1) % quick,
            "left" | "right" if !child && self.picker.filter.read(cx).value().is_empty() => {
                let right = k == "right";
                let e = &rows[i];
                if matches!(&e.kind,Kind::Group(g) if self.picker.branches.folded.contains(g)==right)
                    || right && matches!(e.kind, Kind::Ref(_))
                {
                    self.branch_select(i, false, w, cx);
                    return true;
                }
                if right {
                    if matches!(e.kind, Kind::Group(_)) {
                        (i + 1).min(n - 1)
                    } else {
                        return true;
                    }
                } else {
                    (0..i).rev().find(|j| rows[*j].level < e.level).unwrap_or(i)
                }
            }
            "enter" | "right" if k == "enter" || !child && matches!(rows[i].kind, Kind::Ref(_)) => {
                self.branch_select(i, child, w, cx);
                return true;
            }
            _ => return false,
        };
        scroll.scroll_to_item(visual_row(next, quick), ScrollStrategy::Center);
        if let Some((_, index)) = &mut self.picker.branches.submenu {
            *index = next
        } else {
            self.picker.selected = next
        }
        true
    }
}
