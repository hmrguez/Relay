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

    pub(in super::super) fn parse(block: &Block, origin: Origin) -> Self {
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

    pub(in super::super) fn render(
        &self,
        block: &Block,
        preview: Option<Preview>,
        w: &mut Window,
        cx: &mut App,
    ) -> Div {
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
        preview: Preview,
        w: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let text = self.render(&blocks[i], Some(preview), w, cx);
        reading_row(blocks, i, false, text)
    }
}

impl Prepared {
    // Match the visible paragraph's text shaping without building its input
    // handlers, selection overlays, drag handles or menu for offscreen rows.
    pub(in super::super) fn height(
        &self,
        kind: Kind,
        font: f32,
        height: f32,
        width: Pixels,
        w: &Window,
        cx: &App,
    ) -> Option<Pixels> {
        let Content::Inline(Ok(prose)) = &self.0 else {
            return None;
        };
        let mut style = w.text_style();
        if matches!(kind, Kind::Heading(_)) {
            style.font_weight = FontWeight::SEMIBOLD;
        }
        let runs = prose.runs(&style, &Theme::global(cx).mono_font_family);
        let wrap = wrap_preview(cx).then_some(width);
        let lines = w
            .text_system()
            .shape_text(prose.text.clone().into(), px(font), &runs, wrap, None)
            .ok()?;
        let h = lines
            .iter()
            .map(|line| line.size(px(height)).height)
            .fold(px(0.), |a, b| a + b);
        Some(h.max(px(height)))
    }
}
