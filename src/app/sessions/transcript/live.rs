use super::*;
use ui::markdown::Prepared;

#[derive(Default)]
pub(in crate::app) struct Live {
    pub(in crate::app) text: Arc<str>,
    pub(in crate::app) blocks: Vec<Block>,
    pub(in crate::app) prepared: Vec<Prepared>,
    // Byte offset through the completed blocks in the original PTY text.
    offset: usize,
}

impl Live {
    // A partial list marker, setext underline or table separator can still
    // change the preceding block. Keep that context in the parse window.
    fn restart(&self, next: &str) -> (usize, usize) {
        if next.starts_with(self.text.as_ref()) {
            (self.blocks.len().saturating_sub(2), self.offset)
        } else {
            (0, 0)
        }
    }

    fn replace(
        &mut self,
        text: Arc<str>,
        (keep, offset): (usize, usize),
        blocks: Vec<Block>,
        prepared: Vec<Prepared>,
    ) {
        self.text = text;
        self.blocks.truncate(keep);
        self.blocks.extend(blocks);
        self.prepared.truncate(keep);
        self.prepared.extend(prepared);
        let end = self.blocks.len().saturating_sub(2);
        // A redraw can collapse the tail back into a single block.
        let (start, mut bytes) = if end < keep { (0, 0) } else { (keep, offset) };
        for b in &self.blocks[start..end] {
            bytes += b.before.len() + b.prefix.len() + b.body.len() + b.suffix.len();
        }
        self.offset = bytes;
    }
}

fn same_reply(source: &str, screen: &str) -> bool {
    let visible = |c: &char| c.is_alphanumeric();
    let mut saved = source.chars().filter(visible);
    let mut painted = screen.chars().filter(visible).peekable();
    painted.peek().is_some() && painted.all(|c| saved.next() == Some(c))
}

impl Transcript {
    pub(super) fn latest(&self) -> Option<&Arc<str>> {
        self.pending
            .as_ref()
            .map(|(text, _)| text)
            .or_else(|| self.live.as_ref().map(|v| &v.text))
    }

    pub(in crate::app::sessions) fn preview(
        &mut self,
        term: &Entity<Terminal>,
        agent: Agent,
        cx: &mut Cx,
    ) {
        let previous = self.latest().map(AsRef::as_ref);
        let Some(text) = term.read(cx).live_reply(agent, previous) else {
            return;
        };
        if text.len() > 32 * 1024
            || previous == Some(&text)
            || self.logged_frame.as_deref() == Some(&text)
        {
            return;
        }
        if let Some(last) = self.messages.last()
            && !last.message.user
            && same_reply(&last.message.text, &text)
        {
            return;
        }
        let restart = self.live.as_ref().map_or((0, 0), |v| v.restart(&text));
        let next: Arc<str> = text.into();
        let source = next.clone();
        let parse = cx.background_executor().spawn(async move {
            let blocks = Document::message(&source[restart.1..]);
            let prepared = blocks.iter().map(Prepared::chat).collect();
            (blocks, prepared)
        });
        // Keep only the newest frame. Use the terminal identity since a new
        // Codex session can acquire its permanent ID while parsing.
        let id = term.entity_id();
        let text = next.clone();
        let task = cx.spawn(async move |weak, cx| {
            let (blocks, prepared) = parse.await;
            let _ = weak.update(cx, |ide, cx| {
                let Some(chat) = ide
                    .sessions
                    .chats
                    .iter_mut()
                    .find(|c| c.terminal.as_ref().is_some_and(|t| t.entity_id() == id))
                else {
                    return;
                };
                let view = &mut chat.transcript;
                if !view
                    .pending
                    .as_ref()
                    .is_some_and(|(active, _)| Arc::ptr_eq(active, &text))
                {
                    return;
                }
                view.pending = None;
                let list = view.list();
                let top = list.logical_scroll_top();
                let start = view.saved_rows() + restart.0;
                let old = list.item_count();
                let count = blocks.len();
                let live = view.live.get_or_insert_default();
                // Parsing revisits completed blocks for context. Keep selections
                // in the unchanged prefix when the next chunk adds more rows.
                let unchanged = live.blocks[restart.0..]
                    .iter()
                    .zip(&blocks)
                    .take_while(|(old, new)| old == new)
                    .count();
                view.selection
                    .invalidate_from(view.messages.len(), restart.0 + unchanged);
                live.replace(text, restart, blocks, prepared);
                list.splice(start..old, count);
                if (start..old).contains(&top.item_ix) && top.item_ix < start + count {
                    list.scroll_to(top);
                }
                cx.notify();
            });
        });
        self.pending = Some((next, task));
    }
}

#[cfg(test)]
mod tests {
    use super::{Document, Live, Prepared};

    #[test]
    fn incremental_blocks_match_fresh_parses_at_every_character() {
        let mut live = Live::default();
        for sample in [
            "# First\n\n## Second\n\nThird\n---\n\n🦊 **bold**\n\n- red\n- [x] blue\n- green",
            "A\n\nB\n\n| key | value |\n| --- | --- |\n| a | 1 |\n\nEnd",
            "Start\n\n~~~rs\nlet a = 1;\n\n# example\n~~~\n\n> note\n\nAfter",
            "1. item\n2. next\n   - child\n   - another\n3. last\n\ntext\n",
            "New\r\n\r\n# Title\r\n\r\n- [ ] one\r\n- [x] two\r\n\r\nEnd",
        ] {
            for (at, c) in sample.char_indices() {
                let text = &sample[..at + c.len_utf8()];
                let restart = live.restart(text);
                let blocks = Document::message(&text[restart.1..]);
                let prepared = blocks.iter().map(Prepared::chat).collect();
                live.replace(text.into(), restart, blocks, prepared);
                assert_eq!(live.blocks, Document::message(text), "{text:?}");
            }
        }
        let (keep, bytes) = live.restart(&format!("{}!", live.text));
        assert!(bytes > 0 && keep == live.blocks.len() - 2);
        assert_eq!(live.restart("rewritten"), (0, 0));
    }
}
