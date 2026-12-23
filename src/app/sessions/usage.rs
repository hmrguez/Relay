use super::*;
use terminal::ClaudeUsage;

// Claude's plan limits are shared across the project's chats.
#[derive(Default)]
pub(in crate::app) struct Usage {
    pub(in crate::app) reading: Option<ClaudeUsage>,
    checked: Option<Instant>,
    dirty: bool,
    pending: Option<Task<()>>,
}

impl Usage {
    pub(super) fn turn_finished(&mut self) {
        self.dirty = true;
    }

    fn due(&self) -> bool {
        let interval = Duration::from_secs(if self.dirty { 30 } else { 300 });
        self.pending.is_none() && self.checked.is_none_or(|t| t.elapsed() >= interval)
    }

    pub(super) fn observe(&mut self, value: ClaudeUsage, cx: &mut Cx) {
        // A live /usage menu supersedes any older background request.
        self.pending = None;
        self.checked = Some(Instant::now());
        self.dirty = false;
        if self.reading != Some(value) {
            self.reading = Some(value);
            cx.notify();
        }
    }

    pub(super) fn poll(&mut self, root: &Path, cx: &mut Cx) {
        if !self.due() {
            return;
        }
        self.checked = Some(Instant::now());
        self.dirty = false;
        let fetch = cx
            .background_executor()
            .spawn(ClaudeUsage::fetch(root.to_owned()));
        self.pending = Some(cx.spawn(async move |weak, cx| {
            let reading = fetch.await;
            let _ = weak.update(cx, |v, cx| {
                let usage = &mut v.sessions.usage;
                usage.pending = None;
                if usage.reading != reading {
                    usage.reading = reading;
                    cx.notify();
                }
            });
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, Instant, Usage};

    #[test]
    fn refreshes_after_a_turn_with_a_cooldown_and_polls_while_idle() {
        let mut usage = Usage::default();
        assert!(usage.due());
        usage.checked = Some(Instant::now() - Duration::from_secs(31));
        assert!(!usage.due());
        usage.turn_finished();
        assert!(usage.due());
        usage.checked = Some(Instant::now());
        assert!(!usage.due());
        usage.dirty = false;
        usage.checked = Some(Instant::now() - Duration::from_secs(301));
        assert!(usage.due());
    }
}
