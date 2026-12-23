use super::*;

impl Selection {
    // Resolve only the selected messages, even when the endpoints are offscreen.
    pub(in crate::app::ui) fn copy<'a>(
        &self,
        blocks: impl Fn(usize) -> Option<&'a [Block]>,
    ) -> Option<String> {
        let (a, b) = self.ordered()?;
        let (from, to) = (a.position, b.position);
        if from == to {
            return None;
        }
        let (first, last) =
            if from.message == to.message && from.block == to.block && from.cell == to.cell {
                let raw = (a.source)(from.byte..to.byte);
                (raw.start, raw.end)
            } else {
                // Keep the outer pipes when a selection includes the whole table.
                let start = if from.cell == 0 && from.byte == 0 {
                    0
                } else {
                    (a.source)(from.byte..a.displayed_len).start
                };
                let end = if b.last_cell && to.byte == b.displayed_len {
                    blocks(to.message)?.get(to.block)?.body.len()
                } else {
                    (b.source)(0..to.byte).end
                };
                (start, end)
            };
        let mut text = String::new();
        for message in from.message..=to.message {
            let blocks = blocks(message)?;
            let begin = if message == from.message {
                from.block
            } else {
                0
            };
            let end = if message == to.message {
                to.block
            } else {
                blocks.len().checked_sub(1)?
            };
            if message != from.message {
                text.push_str("\n\n");
            }
            for i in begin..=end {
                let block = blocks.get(i)?;
                let initial = message == from.message && i == from.block;
                let final_block = message == to.message && i == to.block;
                let start = if initial { first } else { 0 };
                let end = if final_block { last } else { block.body.len() };
                if i != begin {
                    text.push_str(&block.before);
                }
                let whole = start == 0 && end == block.body.len();
                if whole || (!initial && end > 0) {
                    text.push_str(&block.prefix);
                }
                text.push_str(block.body.get(start..end)?);
                if whole || (!final_block && start < block.body.len()) {
                    text.push_str(&block.suffix);
                }
            }
        }
        Some(text)
    }
}
