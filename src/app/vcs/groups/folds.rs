use super::*;
use crate::review::Pattern;
#[derive(Default)]
pub struct Folds {
    pub hidden: HashSet<usize>,
    pub enabled: HashSet<usize>,
    pub promoted: HashSet<usize>,
}

impl Behavior {
    pub(super) fn compression(self) -> [bool; 3] {
        [
            self.compress_spacing,
            self.compress_receivers,
            self.compress_props,
        ]
        .map(|v| self.group_compress && v)
    }
}
impl Queue {
    pub(super) fn configure_folds(&mut self, prefs: Behavior) {
        self.folds = Folds::default();
        for (&id, batch) in &self.outline.batches {
            if id != batch.members[0] {
                continue;
            }
            let enabled = prefs.compression()[match batch.pattern {
                Pattern::Spacing => 0,
                Pattern::Receiver => 1,
                Pattern::Prop => 2,
            }];
            if enabled {
                self.folds.enabled.extend(&batch.members);
                self.folds.hidden.extend(batch.members.iter().skip(1));
            }
        }
        self.expose_current();
        self.reveal()
    }
    pub(super) fn expose_current(&mut self) {
        if let Some(id) = self.current
            && matches!(self.level, Level::Group(_))
            && self.folds.hidden.contains(&id)
        {
            self.fold_action(Action::ToggleSet);
        }
    }
    pub(super) fn fold_action(&mut self, action: Action) {
        if action == Action::ExpandAll {
            self.folds.hidden.clear();
            self.reveal();
            return;
        }
        let Some(id) = self.current.filter(|id| self.folds.enabled.contains(id)) else {
            return;
        };
        let batch = &self.outline.batches[&id];
        let collapsed = batch.members.iter().any(|m| self.folds.hidden.contains(m));
        let promote = action == Action::Promote;
        if promote && !self.folds.promoted.remove(&id) {
            self.folds.promoted.insert(id);
        }
        let collapse = if promote { collapsed } else { !collapsed };
        let example = if !self.folds.promoted.contains(&id) {
            Some(id)
        } else {
            batch
                .members
                .iter()
                .find(|i| !self.folds.promoted.contains(i))
                .copied()
        };
        for &member in &batch.members {
            if collapse && Some(member) != example && !self.folds.promoted.contains(&member) {
                self.folds.hidden.insert(member);
            } else {
                self.folds.hidden.remove(&member);
            }
        }
        self.reveal()
    }
}

#[cfg(test)]
#[core::prelude::v1::test]
fn collapse_only_changes_group_stops_and_pins_survive_recollapsing() {
    crate::language::register_syntax();
    let old = "function calculate(){\n const a=1;\n log();\n const b=2;\n log();\n const c=3;\n log();\n const d=4;\n}";
    let c = crate::review::Comparison::new(old.into(), old.replace('=', " = ").into()).unwrap();
    let file = crate::review::File {
        path: "test.ts".into(),
        previous: None,
        status: "M".into(),
        source: Ok(Arc::new(c)),
    };
    let outline = Outline::build(
        vec![file],
        Default::default(),
        Rules::default(),
        &Default::default(),
    )
    .unwrap();
    let mut q = Queue::default();
    q.outline = outline;
    q.level = Level::Group(0);
    q.current = Some(0);
    q.configure_folds(Behavior::default());
    assert_eq!(q.ids(), [0, 1, 2, 3]);
    q.configure_folds(Behavior {
        group_compress: true,
        ..Default::default()
    });
    assert_eq!(q.ids(), [0]);
    q.check(0);
    q.level = Level::Unchecked;
    assert_eq!(q.ids(), [1, 2, 3]);
    q.level = Level::Group(0);
    q.fold_action(Action::ToggleSet);
    assert_eq!(q.ids(), [0, 1, 2, 3]);
    q.current = Some(2);
    q.fold_action(Action::Promote);
    q.fold_action(Action::ToggleSet);
    assert_eq!(q.ids(), [0, 2]);
    q.fold_action(Action::ExpandAll);
    assert_eq!(q.ids(), [0, 1, 2, 3]);
    assert_eq!(q.checked.len(), 1);
    q.check(0);
    assert!(q.checked.is_empty());
}
