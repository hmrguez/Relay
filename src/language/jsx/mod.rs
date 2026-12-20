mod resolve;
mod scan;
use gpui_component::highlighter::{LanguageConfig, LanguageRegistry};
pub use resolve::{Cache, Resolver};
use std::collections::BTreeSet;

// GPUI has a process-wide registry with no unregister operation. Recycle
// entries when buffers close, keeping each open buffer's predicates private.
static SLOTS: std::sync::Mutex<Vec<bool>> = std::sync::Mutex::new(Vec::new());
pub struct Slot(usize);
impl Slot {
    pub fn new() -> Self {
        let mut slots = SLOTS.lock().unwrap();
        let index = slots.iter().position(|used| !*used).unwrap_or(slots.len());
        if index == slots.len() {
            slots.push(true)
        } else {
            slots[index] = true
        }
        Self(index)
    }
    pub fn install(&self, syntax: &str, clients: &BTreeSet<String>) -> String {
        let name = format!("relay-jsx-{}", self.0);
        let config = grammar(syntax, &name, clients);
        LanguageRegistry::singleton().register(&name, &config);
        name
    }
}
impl Drop for Slot {
    fn drop(&mut self) {
        SLOTS.lock().unwrap()[self.0] = false;
    }
}

// Building every embedded grammar is expensive. The JS grammar uses them
// only inside tagged template literals, except for JSDoc comments.
pub fn editor_syntax(syntax: &'static str, text: &str) -> &'static str {
    if syntax == "jsx" && !text.contains('`') {
        "jsx-simple"
    } else {
        syntax
    }
}

pub(super) fn register() {
    let registry = LanguageRegistry::singleton();
    for syntax in ["tsx", "jsx", "jsx-simple"] {
        let config = grammar(syntax, syntax, &BTreeSet::new());
        registry.register(syntax, &config);
    }
}

// GPUI's main query runs on rope chunks. Inject just the JSX tag name so
// predicates see the exact UTF-8 bytes, even if the name spans chunks.
fn grammar(syntax: &str, name: &str, clients: &BTreeSet<String>) -> LanguageConfig {
    let registry = LanguageRegistry::singleton();
    let js = registry.language("javascript").unwrap();
    let mut config = if syntax != "tsx" {
        let mut jsx = js.clone();
        jsx.injection_languages
            .retain(|lang| lang == "jsdoc" || (syntax == "jsx" && lang != "tsx"));
        jsx
    } else {
        let mut tsx = registry.language("tsx").unwrap();
        tsx.injections = "".into();
        tsx.injection_languages.clear();
        tsx
    };
    let base = if syntax != "tsx" {
        js.highlights.clone()
    } else {
        registry.language("typescript").unwrap().highlights
    };
    // Keep @tag for regular components so existing overrides still work.
    // GPUI has a fixed set of captures. @primary and @hint are unused by
    // the other grammars and mapped to client and native JSX in Palette.
    let tags = format!("{name}-tags");
    let mut query = String::new();
    if !clients.is_empty() {
        let names = clients
            .iter()
            .map(|n| serde_json::to_string(n).unwrap())
            .collect::<Vec<_>>()
            .join(" ");
        query.push_str(&format!(
            "((program) @primary (#any-of? @primary {names}))\n"
        ));
    }
    query.push_str(
        r#"((program) @tag (#match? @tag "^[^a-z]|[.]"))
(program) @hint
"#,
    );
    let injected = LanguageConfig::new(tags.clone(), js.language, vec![], &query, "", "");
    registry.register(&tags, &injected);
    config.name = name.to_owned().into();
    config.injection_languages.push(tags.clone().into());
    // Finish member matches after their children so the normal property
    // capture cannot overwrite the component color in <Menu.Item />.
    config.injections = format!(
        r#"{}
([
 (jsx_opening_element name: (identifier) @injection.content)
 (jsx_opening_element name: (member_expression) @injection.content ">")
 (jsx_closing_element name: (identifier) @injection.content)
 (jsx_closing_element name: (member_expression) @injection.content ">")
 (jsx_self_closing_element name: (identifier) @injection.content)
 (jsx_self_closing_element name: (member_expression) @injection.content "/>")
] (#set! injection.language "{tags}"))
"#,
        config.injections
    )
    .into();
    config.highlights = format!(
        r#"(jsx_attribute (property_identifier) @attribute)
(import_specifier name: (identifier) @function)
{base}
"#
    )
    .into();
    config
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_component::{
        highlighter::{HighlightTheme, SyntaxHighlighter},
        input::Rope,
    };
    #[test]
    fn tag_colors() {
        register();
        for syntax in ["tsx", "jsx", "jsx-simple"] {
            let name = format!("test-{syntax}");
            let config = grammar(
                syntax,
                &name,
                &BTreeSet::from(["Click".to_owned(), "Menu.Item".to_owned()]),
            );
            LanguageRegistry::singleton().register(&name, &config);
            let mut h = SyntaxHighlighter::new(&name);
            let text = "const x = <div><Click title='x'><Other /><Menu.Item /></Click></div>";
            h.update(None, &Rope::from(text));
            let mut theme = (*HighlightTheme::default_dark()).clone();
            for (i, s) in [
                &mut theme.style.syntax.primary,
                &mut theme.style.syntax.tag,
                &mut theme.style.syntax.hint,
                &mut theme.style.syntax.attribute,
            ]
            .into_iter()
            .enumerate()
            {
                *s = Some(
                    serde_json::from_value(serde_json::json!({"color":format!("#{}00000",i+1)}))
                        .unwrap(),
                );
            }
            let styles = h.styles(&(0..text.len()), &theme);
            for (token, kind) in [
                ("Click", "primary"),
                ("Other", "tag"),
                ("Item", "primary"),
                ("div", "hint"),
                ("title", "attribute"),
            ] {
                for (i, _) in text.match_indices(token) {
                    let color = styles.iter().find(|(r, _)| r.contains(&i)).unwrap().1.color;
                    assert_eq!(
                        color,
                        theme.style(kind).unwrap().color,
                        "{syntax} {token}: {styles:?}"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod bench;
#[cfg(test)]
mod integration;
