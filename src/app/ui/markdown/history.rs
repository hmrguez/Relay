use super::*;
impl Markdown {
    pub(super) fn sync(&mut self, typing: bool, w: &mut Window, cx: &mut ContextMd) {
        self.selection = Default::default();
        let old = self.raw.read(cx).value();
        let new = self.doc.source();
        if old.as_str() != new {
            if !typing
                || self
                    .typing
                    .is_none_or(|t| t.elapsed() > Duration::from_millis(650))
            {
                self.undo.push(old.to_string());
                let limit = (12_000_000 / old.len().max(1)).clamp(2, 80);
                if self.undo.len() > limit {
                    self.undo.drain(..self.undo.len() - limit);
                }
            }
            self.redo.clear();
            self.typing = typing.then(Instant::now);
            self.patch(&old, &new, w, cx);
        }
        self.resize();
        cx.notify();
    }

    pub(super) fn resize(&self) {
        let n = self.doc.blocks.len() + 1;
        let old = self.list.item_count();
        if n != old {
            self.list.splice(n.min(old)..old, n.saturating_sub(old));
        }
    }

    // Only replace the changed span. The source buffer owns autosave, conflict checks
    // and source-mode undo. GPUI input ranges count UTF-16 code units.
    pub(super) fn patch(&self, old: &str, new: &str, w: &mut Window, cx: &mut ContextMd) {
        let (range, value) = change(old, new);
        self.raw.update(cx, |s, cx| {
            let text = s.text();
            let utf16 =
                text.offset_to_offset_utf16(range.start)..text.offset_to_offset_utf16(range.end);
            s.replace_text_in_range(Some(utf16), value, w, cx);
        });
    }

    pub(super) fn restore(&mut self, redo: bool, w: &mut Window, cx: &mut ContextMd) {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let Some(next) = from.pop() else { return };
        let old = self.raw.read(cx).value();
        to.push(old.to_string());
        self.patch(&old, &next, w, cx);
        self.doc = Document::parse(&next);
        self.resize();
        let i = self
            .editing
            .as_ref()
            .map_or(0, |e| e.index)
            .min(self.doc.blocks.len() - 1);
        self.edit(i, usize::MAX, w, cx);
    }
}

pub(super) fn change<'a>(old: &str, new: &'a str) -> (std::ops::Range<usize>, &'a str) {
    let common = |(a, b): &(char, char)| a == b;
    let start = old
        .chars()
        .zip(new.chars())
        .take_while(common)
        .map(|(c, _)| c.len_utf8())
        .sum::<usize>();
    let tail = old[start..]
        .chars()
        .rev()
        .zip(new[start..].chars().rev())
        .take_while(common)
        .map(|(c, _)| c.len_utf8())
        .sum::<usize>();
    (start..old.len() - tail, &new[start..new.len() - tail])
}
