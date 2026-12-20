use super::*;
use gpui::{Context, Task, Window};
use gpui_component::input::{CompletionProvider, InputState};
use lsp_types::{CompletionContext, CompletionResponse};
// InputState paints the symbol and supplies the pointing-hand hitbox. It also
// moves the local caret on mouse-down even for external files. Anchor that
// move at the source token, then let Relay follow the link on mouse-up so
// cross-file navigation and Back share the same history path as Command-B.
impl gpui_component::input::DefinitionProvider for Document {
    fn definitions(
        &self,
        text: &Rope,
        offset: usize,
        w: &mut Window,
        cx: &mut gpui::App,
    ) -> Task<Result<Vec<lsp_types::LocationLink>>> {
        let Some(range) = source_symbol(text, offset, self.language.identifier) else {
            return Task::ready(Ok(vec![]));
        };
        let cursor = text.offset_to_position(range.start);
        let origin = lsp_types::Range::new(
            text.offset_to_position(range.start),
            text.offset_to_position(range.end),
        );
        let anchor = lsp_types::Range::new(cursor, cursor);
        let source = self.uri.clone();
        let server = self.server.clone();
        let params = self.params(text, range.start);
        w.spawn(cx, async move |_| {
            gpui::Timer::after(std::time::Duration::from_millis(28)).await;
            let response = server.request("textDocument/definition", params).await;
            if !response.is_ok_and(|r| {
                r.get(0).unwrap_or(&r)["uri"]
                    .as_str()
                    .and_then(file)
                    .is_some()
            }) {
                return Ok(vec![]);
            }
            Ok(vec![lsp_types::LocationLink {
                origin_selection_range: Some(origin),
                target_uri: source.parse()?,
                target_range: anchor,
                target_selection_range: anchor,
            }])
        })
    }
}
fn source_symbol(
    text: &Rope,
    offset: usize,
    identifier: fn(char) -> bool,
) -> Option<std::ops::Range<usize>> {
    if offset > text.len() {
        return None;
    }
    let ident = |c: &char| identifier(*c);
    let left: usize = text
        .chars_at(offset)
        .reversed()
        .take_while(ident)
        .map(char::len_utf8)
        .sum();
    let right: usize = text
        .chars_at(offset)
        .take_while(ident)
        .map(char::len_utf8)
        .sum();
    (left + right > 0).then_some(offset - left..offset + right)
}
#[test]
fn command_hover_finds_the_whole_token() {
    let text = Rope::from("a.$café(  )");
    let identifier = crate::language::for_path(Path::new("x.js"))
        .lsp
        .unwrap()
        .identifier;
    assert_eq!(source_symbol(&text, 4, identifier), Some(2..8));
    assert_eq!(source_symbol(&text, 9, identifier), None);
    assert_eq!(source_symbol(&text, 8, identifier), Some(2..8));
}
impl CompletionProvider for Document {
    fn completions(
        &self,
        text: &Rope,
        offset: usize,
        trigger: CompletionContext,
        _: &mut Window,
        cx: &mut Context<InputState>,
    ) -> Task<Result<CompletionResponse>> {
        self.update(text.to_string());
        let mut p = self.params(text, offset);
        p["context"] = json!(trigger);
        let f = self.server.request("textDocument/completion", p);
        cx.background_executor().spawn(async move {
            let v = f.await?;
            if v.is_null() {
                return Ok(CompletionResponse::Array(vec![]));
            }
            Ok(serde_json::from_value(v)?)
        })
    }
    fn is_completion_trigger(&self, _: usize, s: &str, _: &mut Context<InputState>) -> bool {
        (self.language.completion_trigger)(s)
    }
}
