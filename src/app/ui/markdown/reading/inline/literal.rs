use super::*;
use gpui_component::{highlighter::SyntaxHighlighter, input::Rope};

// Use the same shaped text for syntax highlighting, hit testing and selection.
// The chat TextView keeps its own selection and does not expose its layout.
pub(in super::super) fn literal(
    body: &str,
    lang: &str,
    view: Preview,
    w: &mut Window,
    cx: &mut App,
) -> Div {
    let theme = Theme::global(cx).highlight_theme.clone();
    let parse = || {
        let styles = if lang.is_empty() {
            vec![]
        } else {
            let mut syntax = SyntaxHighlighter::new(lang);
            syntax.update(None, &Rope::from(body));
            syntax.styles(&(0..body.len()), &theme)
        };
        let prose = Arc::new(Prose {
            text: body.to_string(),
            ..Default::default()
        });
        (prose, lang.to_owned(), theme.clone(), styles)
    };
    let cache = w.use_keyed_state("literal", cx, |_, _| parse());
    let (prose, cached_lang, cached_theme, _) = cache.read(cx);
    if prose.text != body || cached_lang != lang || !Arc::ptr_eq(&theme, cached_theme) {
        cache.update(cx, |v, _| *v = parse());
    }
    let (prose, _, _, styles) = cache.read(cx);
    let text = StyledText::new(prose.text.clone()).with_highlights(styles.iter().cloned());
    let layout = text.layout().clone();
    let range = view.range(body.len());
    div()
        .relative()
        .child(source::register(view, layout.clone(), prose.clone()))
        .when(!range.is_empty(), |d| {
            d.child(paint::background(layout, prose.clone(), Some(range)))
        })
        .child(text)
}
