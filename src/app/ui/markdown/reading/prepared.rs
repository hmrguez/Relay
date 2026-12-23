use super::*;

// Only immutable content crosses the worker boundary. Layout, focus and
// selection belong to the window and are instantiated for visible rows.
pub(in crate::app) struct Prepared(Content);

enum Content {
    Inline(inline::Content),
    Table(table::Table),
    Framed,
}

impl Prepared {
    pub(in crate::app) fn chat(block: &Block) -> Self {
        Self::parse(block, Origin::Chat)
    }

    fn parse(block: &Block, origin: Origin) -> Self {
        if block.kind.literal() || block.kind == Kind::Divider {
            return Self(Content::Framed);
        }
        if block.kind == Kind::Other
            && block.body.contains('|')
            && let Some(table) = table::Table::parse(&block.body, origin)
        {
            return Self(Content::Table(table));
        }
        let heading;
        let source = if matches!(block.kind, Kind::Heading(_)) {
            heading = block.source();
            &heading
        } else {
            &block.body
        };
        Self(Content::Inline(inline::content(
            inline::Prose::parse(source, origin),
            source,
            origin,
        )))
    }

    fn render(&self, block: &Block, preview: Option<Preview>, w: &mut Window, cx: &mut App) -> Div {
        match &self.0 {
            Content::Inline(content) => inline::render_content(content.clone(), preview, w, cx),
            Content::Table(table) => table::grid(table, preview, w, cx),
            Content::Framed => body(block, preview, w, cx),
        }
    }

    pub(in crate::app::ui) fn live_row(
        &self,
        blocks: &[Block],
        i: usize,
        w: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let text = self.render(&blocks[i], None, w, cx);
        reading_row(blocks, i, false, text)
    }
}
