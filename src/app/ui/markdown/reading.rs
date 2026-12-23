use super::*;
use gpui_component::text::{TextView, TextViewStyle};
use selection::Preview;

mod code;
mod prepared;
pub(in crate::app) use prepared::Prepared;
mod discussion;
pub(in crate::app::ui) use discussion::Discussion;
mod inline;
mod table;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Origin {
    Editor,
    Chat,
}

fn origin(preview: &Option<Preview>) -> Origin {
    if preview.is_some() {
        Origin::Editor
    } else {
        Origin::Chat
    }
}

pub(in crate::app::ui) const WIDTH: f32 = 736.;

pub(super) fn type_size(kind: Kind, title: bool, compact: bool) -> (f32, f32) {
    match kind {
        Kind::Heading(1) if title && !compact => (31., 40.),
        Kind::Heading(1) if title => (26., 34.),
        Kind::Heading(1) => (22., 30.),
        Kind::Heading(2) => (17.5, 25.),
        Kind::Heading(3) => (16., 24.),
        Kind::Heading(_) => (15., 24.),
        Kind::Code | Kind::Metadata => (12.5, 20.),
        _ => (14., 23.),
    }
}

// Use the same distances between visible blocks in a list item and a message.
// The non-scrolling GPUI TextView treats every root child as the last one.
pub(super) fn gap(blocks: &[Block], i: usize) -> f32 {
    if i == 0 {
        return 0.;
    }
    let prev = blocks[i - 1].kind;
    let next = blocks[i].kind;
    let framed = |k: Kind| k.literal() || matches!(k, Kind::Quote | Kind::Other | Kind::Divider);
    match (prev, next) {
        (a, b) if a.list() && b.list() => 2.,
        (_, Kind::Heading(_)) => 16.,
        (Kind::Heading(_), b) if !framed(b) => 4.,
        (a, b) if framed(a) || framed(b) => 20.,
        (_, b) if b.list() => 6.,
        _ => 14.,
    }
}

pub(super) fn line(block: &Block, font: f32, height: f32) -> Div {
    row()
        .items_start()
        .flex_1()
        .text_size(px(font))
        .line_height(px(height))
        .text_color(tone(CODE))
        .when(matches!(block.kind, Kind::Heading(_)), |d| {
            d.text_color(tone(INK)).font_weight(FontWeight::SEMIBOLD)
        })
        .when(block.kind == Kind::Quote, |d| {
            d.border_l_3().border_color(tone(EDGE)).pl(px(15.))
        })
        .when(block.kind == Kind::Bullet, |d| {
            d.child(div().flex_none().w(px(27.)).pl(px(9.)).child("•"))
        })
        .when(block.kind == Kind::Number, |d| {
            d.child(
                div()
                    .flex_none()
                    .min_w(px(27.))
                    .pl(px(3.))
                    .pr(px(7.))
                    .child(block.prefix.trim().to_owned()),
            )
        })
}

pub(super) fn check(done: bool) -> Stateful<Div> {
    row()
        .id("check")
        .size(px(15.))
        .rounded(px(4.))
        .border_1()
        .border_color(tone(if done { ACCENT } else { CHECK_EDGE }))
        .justify_center()
        .when(done, |s| {
            s.bg(tone(ACCENT))
                .child(icon("check").size(px(12.)).text_color(tone(ON_ACCENT)))
        })
}

fn metadata_language(block: &Block) -> &'static str {
    match block.prefix.trim_end() {
        "+++" => "toml",
        _ => "yaml",
    }
}

pub(super) fn body(block: &Block, preview: Option<Preview>, w: &mut Window, cx: &mut App) -> Div {
    match block.kind {
        Kind::Code => return code::panel(block, preview, w, cx),
        Kind::Metadata => {
            return col()
                .debug_selector(|| "metadata".into())
                .w_full()
                .px(px(16.))
                .py(px(12.))
                .gap(px(6.))
                .bg(tone(RAISED))
                .border_1()
                .border_color(tone(LINE))
                .rounded(px(12.))
                .child(
                    div()
                        .text_color(tone(MUTED))
                        .font_weight(FontWeight::MEDIUM)
                        .child("Metadata"),
                )
                .when(!block.body.is_empty(), |d| {
                    d.child(
                        div()
                            .id("metadata-body")
                            .w_full()
                            .font_family(Theme::global(cx).mono_font_family.clone())
                            .when(!wrap_preview(cx), |d| {
                                d.overflow_x_scroll().whitespace_nowrap()
                            })
                            .child(if let Some(view) = preview {
                                let lang = metadata_language(block);
                                inline::literal(&block.body, lang, view, w, cx).into_any_element()
                            } else {
                                block.body.clone().into_any_element()
                            }),
                    )
                });
        }
        Kind::Divider => {
            return div()
                .relative()
                .py(px(11.))
                .when_some(preview, |d, view| view.atomic(d, 0))
                .child(div().h(px(1.)).bg(tone(EDGE)));
        }
        Kind::Other if block.body.contains('|') => {
            if let Some(view) = table::render(&block.body, preview.clone(), w, cx) {
                return view;
            }
        }
        _ => {}
    }
    // Parse the heading as a heading. A synthetic prefix changes which
    // delimiters can open emphasis at the beginning of the line.
    if matches!(block.kind, Kind::Heading(_)) {
        inline::render(&block.source(), preview, w, cx)
    } else {
        inline::render(&block.body, preview, w, cx)
    }
}

pub(in crate::app::ui) fn message(blocks: &[Block], w: &mut Window, cx: &mut App) -> Div {
    read_only(blocks, false, w, cx)
}

pub(in crate::app::ui) fn message_row(
    blocks: &[Block],
    i: usize,
    w: &mut Window,
    cx: &mut App,
) -> Div {
    let text = body(&blocks[i], None, w, cx);
    col()
        .w_full()
        .whitespace_normal()
        .child(reading_row(blocks, i, false, text))
}

fn read_only(blocks: &[Block], compact: bool, w: &mut Window, cx: &mut App) -> Div {
    let mut view = col().w_full().whitespace_normal();
    for (i, block) in blocks.iter().enumerate() {
        let text = w.with_id(i, |w| body(block, None, w, cx));
        view = view.child(reading_row(blocks, i, compact, text));
    }
    view
}

fn reading_row(blocks: &[Block], i: usize, compact: bool, text: Div) -> Stateful<Div> {
    let block = &blocks[i];
    let (font, height) = match block.kind {
        Kind::Heading(1 | 2) if compact => (15., 21.),
        Kind::Heading(_) if compact => (14., 20.),
        _ if compact => (13., 19.),
        _ => type_size(block.kind, false, false),
    };

    let content = line(block, font, height)
        .flex_none()
        .w_full()
        .when_some(
            if let Kind::Task(done) = block.kind {
                Some(done)
            } else {
                None
            },
            |d, done| d.child(row().h(px(height)).pr(px(10.)).child(check(done))),
        )
        .child(div().flex_1().min_w_0().child(text));
    let gap = gap(blocks, i);
    let spacing = if compact { gap.min(9.) } else { gap };
    div().id(i).pt(px(spacing)).child(content)
}

#[cfg(test)]
mod tests {
    use super::{Document, Rope, metadata_language};
    use gpui_component::highlighter::{HighlightTheme, SyntaxHighlighter};

    #[test]
    fn frontmatter_keys_stand_out_from_string_values() {
        let theme = HighlightTheme::default_dark();
        for source in [
            "---\ntitle: café\nauthor:\n  name: Alex\n---",
            "+++  \r\ntitle = \"café\"\r\n[author]\r\nname = \"Alex\"\r\n+++",
        ] {
            let doc = Document::parse(source);
            let block = &doc.blocks[0];
            let mut syntax = SyntaxHighlighter::new(metadata_language(block));
            syntax.update(None, &Rope::from(block.body.as_str()));
            let styles = syntax.styles(&(0..block.body.len()), &theme);
            let color = |word: &str| {
                let at = block.body.find(word).unwrap();
                let (_, style) = styles.iter().find(|(r, _)| r.contains(&at)).unwrap();
                style.color
            };
            assert!(color("title").is_some());
            assert_eq!(color("title"), color("name"));
            assert_ne!(color("title"), color("café"));
        }
    }
}
