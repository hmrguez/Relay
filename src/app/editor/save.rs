use super::*;

const IDLE_DELAY: Duration = Duration::from_secs(1);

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
            Self::Pending(now + IDLE_DELAY)
        } else {
            Self::Clean
        }
    }

    fn should_save(self, path: &Path, trigger: &SaveTrigger) -> bool {
        match (self, trigger) {
            (Self::Clean, _) => false,
            (_, SaveTrigger::All) => true,
            // Don't retry a conflict on every tick or when its dialog takes focus.
            (Self::Failed, _) => false,
            (Self::Pending(deadline), SaveTrigger::Idle(now)) => *now >= deadline,
            (Self::Pending(_), SaveTrigger::Blur(blurred)) => path == *blurred,
            (Self::Pending(_), SaveTrigger::WindowInactive) => true,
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
            if !b.state.should_save(path, &trigger) {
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
    use super::{IDLE_DELAY, SaveState, SaveTrigger::*};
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
        assert!(first.should_save(path, &Idle(start + IDLE_DELAY)));
        assert!(!second.should_save(path, &Idle(start + IDLE_DELAY)));
        assert!(second.should_save(path, &Idle(later + IDLE_DELAY)));
    }

    #[test]
    fn focus_loss_bypasses_the_delay_for_the_right_buffer() {
        let path = Path::new("one");
        let now = Instant::now();
        let pending = SaveState::changed(true, now);
        assert!(!pending.should_save(path, &Idle(now)));
        assert!(!pending.should_save(path, &Blur(Path::new("two"))));
        assert!(pending.should_save(path, &Blur(path)));
        assert!(pending.should_save(path, &WindowInactive));
        assert!(pending.should_save(path, &All));
    }

    #[test]
    fn undo_and_failed_saves_cancel_pending_autosaves() {
        let path = Path::new("one");
        let now = Instant::now();
        let reverted = SaveState::changed(false, now);
        for trigger in [Blur(path), WindowInactive, Idle(now + IDLE_DELAY)] {
            assert!(!reverted.should_save(path, &trigger));
            assert!(!SaveState::Failed.should_save(path, &trigger));
        }
        assert!(!reverted.should_save(path, &All));
        assert!(SaveState::Failed.should_save(path, &All));
    }
}
