use super::*;
use ::markdown::{
    ParseOptions,
    mdast::{AlignKind, Node},
    to_mdast,
};

pub(super) struct Table {
    align: Vec<AlignKind>,
    widths: Vec<f32>,
    rows: Vec<Vec<inline::Content>>,
}

impl Table {
    pub(super) fn parse(source: &str, origin: Origin) -> Option<Self> {
        let Node::Root(root) = to_mdast(source, &ParseOptions::gfm()).ok()? else {
            return None;
        };
        let [Node::Table(table)] = root.children.as_slice() else {
            return None;
        };
        // Avoid expanding a large, sparse table into thousands of empty views.
        if table.align.len().saturating_mul(table.children.len()) > 4096 {
            return None;
        }
        let mut widths = vec![10f32; table.align.len()];
        let mut rows = vec![];
        for row in &table.children {
            let mut cells = vec![];
            for (ix, cell) in row.children()?.iter().take(widths.len()).enumerate() {
                let inline = cell.children()?;
                let text = if let (Some(first), Some(last)) = (inline.first(), inline.last()) {
                    &source[first.position()?.start.offset..last.position()?.end.offset]
                } else {
                    ""
                };
                widths[ix] = widths[ix].max((text.chars().count() as f32).min(35.));
                // Keep the table parser's inline context, including escaped pipes in code.
                let prose = inline::Prose::from_nodes(source, inline, origin);
                cells.push(inline::content(prose, text, origin));
            }
            rows.push(cells);
        }
        let total: f32 = widths.iter().sum();
        for width in &mut widths {
            *width /= total;
        }
        Some(Self {
            align: table.align.clone(),
            widths,
            rows,
        })
    }
}

pub(super) fn render(
    source: &str,
    preview: Option<Preview>,
    w: &mut Window,
    cx: &mut App,
) -> Option<Div> {
    let origin = origin(&preview);
    let cache = w.use_keyed_state(
        ("table-data", (origin == Origin::Chat) as usize),
        cx,
        |_, _| (source.to_owned(), Table::parse(source, origin).map(Rc::new)),
    );
    if cache.read(cx).0 != source {
        cache.update(cx, |c, _| {
            *c = (source.to_owned(), Table::parse(source, origin).map(Rc::new))
        });
    }
    let table = cache.read(cx).1.clone()?;
    Some(grid(&table, preview, w, cx))
}

pub(super) fn grid(table: &Table, preview: Option<Preview>, w: &mut Window, cx: &mut App) -> Div {
    let mut grid = col().w_full().min_w(px(106. * table.align.len() as f32));
    for (r, cells) in table.rows.iter().enumerate() {
        let mut line = div()
            .flex()
            .flex_row()
            .id(r)
            .w_full()
            .when(r == 0, |d| {
                d.bg(tone(RAISED))
                    .rounded_t(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tone(INK))
            })
            .when(r > 0, |d| d.border_t_1().border_color(tone(EDGE)));
        for (c, align) in table.align.iter().enumerate() {
            let cell = div()
                .id(c)
                .min_w(px(106.))
                .flex_shrink()
                .w(relative(table.widths[c]))
                .px(px(13.))
                .py(px(9.))
                .when(c > 0, |d| d.border_l_1().border_color(tone(LINE)))
                .whitespace_normal()
                .when(*align == AlignKind::Right, |d| d.text_right())
                .when(*align == AlignKind::Center, |d| d.text_center())
                .when_some(cells.get(c), |d, content| {
                    d.child(w.with_id(("cell", r * table.align.len() + c), |w| {
                        let mut view = preview.clone();
                        if let Some(view) = &mut view {
                            view.cell = r * table.align.len() + c;
                            view.last_cell = r + 1 == table.rows.len() && c + 1 == cells.len();
                        }
                        inline::render_content(content.clone(), view, w, cx)
                    }))
                });
            line = line.child(cell);
        }
        grid = grid.child(line);
    }
    div()
        .w_full()
        .rounded(px(11.))
        .border_1()
        .border_color(tone(EDGE))
        .overflow_hidden()
        .child(div().id("table-scroll").overflow_x_scroll().child(grid))
}
