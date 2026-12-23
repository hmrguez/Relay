use super::*;

use preferences::Behavior;

#[derive(Clone, Copy)]
pub(super) enum SaveState {
    Clean,
    Pending(Instant),
    Failed,
}

pub(in crate::app) enum SaveTrigger<'a> {
    Idle(Instant),
    Blur(&'a Path),
    WindowInactive,
    All,
}

impl SaveState {
    pub(super) fn changed(dirty: bool, now: Instant) -> Self {
        if dirty {
            Self::Pending(now)
        } else {
            Self::Clean
        }
    }

    fn should_save(self, path: &Path, trigger: &SaveTrigger, prefs: &Behavior) -> bool {
        match (self, trigger) {
            (Self::Clean, _) => false,
            (_, SaveTrigger::All) => true,
            // Don't retry a conflict on every tick or when its dialog takes focus.
            (Self::Failed, _) => false,
            (Self::Pending(edited), SaveTrigger::Idle(now)) => {
                prefs.idle_save && *now >= edited + Duration::from_millis(prefs.idle_ms.into())
            }
            (Self::Pending(_), SaveTrigger::Blur(blurred)) => prefs.blur_save && path == *blurred,
            (Self::Pending(_), SaveTrigger::WindowInactive) => prefs.inactive_save,
        }
    }
}

impl Buffer {
    pub(in crate::app) fn dirty(&self) -> bool {
        !matches!(self.state, SaveState::Clean)
    }
}

impl Ide {
    pub(in crate::app) fn save_all(&mut self, w: &mut Window, cx: &mut Cx) -> bool {
        if !self.save_buffers(SaveTrigger::All, w, cx) {
            return false;
        }
        self.persist();
        cx.notify();
        true
    }

    pub(in crate::app) fn save_buffers(
        &mut self,
        trigger: SaveTrigger,
        w: &mut Window,
        cx: &mut Cx,
    ) -> bool {
        for (path, b) in &mut self.editor.buffers {
            if !b
                .state
                .should_save(path, &trigger, &cx.global::<Preferences>().behavior)
            {
                continue;
            }
            let value = b.input.read(cx).value().to_string();
            if let Err(e) = project::save(path, &b.original, &value) {
                b.state = SaveState::Failed;
                self.status = format!("{} · {e}", name(path));
                if matches!(trigger, SaveTrigger::All)
                    || (self.picker.mode.is_none()
                        && self.dialog.is_none()
                        && !self.options.open
                        && self.data.form.is_none()
                        && self.vcs.menu.is_none())
                {
                    let path = path.clone();
                    self.pick(Picker::Conflict(path), w, cx);
                }
                cx.notify();
                return false;
            }
            if self.vcs.queues[2].local.is_some() {
                self.vcs.queues[2].stale = true;
            }
            if self.vcs.queues[0].ready {
                self.vcs.queues[0].stale = true
            }
            b.original = value;
            b.stamp = stamp(path);
            b.state = SaveState::Clean;
            if let Some(doc) = &b.doc {
                doc.saved()
            }
            cx.notify();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Behavior, SaveState, SaveTrigger::*};
    const IDLE_DELAY: Duration = Duration::from_secs(1);
    use std::{
        path::Path,
        time::{Duration, Instant},
    };

    #[test]
    fn idle_delay_restarts_after_each_edit() {
        let path = Path::new("one");
        let start = Instant::now();
        let later = start + Duration::from_millis(500);
        let first = SaveState::changed(true, start);
        let second = SaveState::changed(true, later);
        assert!(first.should_save(path, &Idle(start + IDLE_DELAY), &Behavior::default()));
        assert!(!second.should_save(path, &Idle(start + IDLE_DELAY), &Behavior::default()));
        assert!(second.should_save(path, &Idle(later + IDLE_DELAY), &Behavior::default()));
    }

    #[test]
    fn focus_loss_bypasses_the_delay_for_the_right_buffer() {
        let path = Path::new("one");
        let now = Instant::now();
        let pending = SaveState::changed(true, now);
        assert!(!pending.should_save(path, &Idle(now), &Behavior::default()));
        assert!(!pending.should_save(path, &Blur(Path::new("two")), &Behavior::default()));
        assert!(pending.should_save(path, &Blur(path), &Behavior::default()));
        assert!(pending.should_save(path, &WindowInactive, &Behavior::default()));
        assert!(pending.should_save(path, &All, &Behavior::default()));
    }

    #[test]
    fn autosave_triggers_are_independent_and_never_block_explicit_save() {
        let file = Path::new("one");
        let now = Instant::now();
        let pending = SaveState::changed(true, now);
        let mut prefs = Behavior {
            idle_save: false,
            blur_save: false,
            inactive_save: false,
            idle_ms: 3000,
            ..Default::default()
        };
        let later = Idle(now + Duration::from_secs(3));
        for trigger in [&later, &Blur(file), &WindowInactive] {
            assert!(!pending.should_save(file, trigger, &prefs));
        }
        assert!(pending.should_save(file, &All, &prefs));
        prefs.idle_save = true;
        assert!(!pending.should_save(file, &Idle(now + IDLE_DELAY), &prefs));
        assert!(pending.should_save(file, &later, &prefs));
        assert!(!pending.should_save(file, &Blur(file), &prefs));
        assert!(!pending.should_save(file, &WindowInactive, &prefs));
    }

    #[test]
    fn undo_and_failed_saves_cancel_pending_autosaves() {
        let path = Path::new("one");
        let now = Instant::now();
        let reverted = SaveState::changed(false, now);
        for trigger in [Blur(path), WindowInactive, Idle(now + IDLE_DELAY)] {
            assert!(!reverted.should_save(path, &trigger, &Behavior::default()));
            assert!(!SaveState::Failed.should_save(path, &trigger, &Behavior::default()));
        }
        assert!(!reverted.should_save(path, &All, &Behavior::default()));
        assert!(SaveState::Failed.should_save(path, &All, &Behavior::default()));
    }
}
