use gpui_component::highlighter::LanguageRegistry;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use tree_sitter::{Node, Parser};

#[derive(Default)]
pub(super) struct Scan {
    pub local: BTreeSet<String>,
    // Tag spelling -> (binding, byte offset at its first JSX use).
    pub tags: BTreeMap<String, (String, usize)>,
}

fn parse(source: &str, syntax: &str) -> Option<tree_sitter::Tree> {
    let mut parser = Parser::new();
    let config = LanguageRegistry::singleton().language(syntax)?;
    parser.set_language(&config.language).ok()?;
    parser.parse(source, None)
}

fn directive(root: Node, source: &str) -> bool {
    for node in root.named_children(&mut root.walk()) {
        match node.kind() {
            "comment" | "hash_bang_line" => continue,
            "expression_statement" => {
                let Some(literal) = node.named_child(0).filter(|n| n.kind() == "string") else {
                    break;
                };
                if matches!(
                    &source[literal.byte_range()],
                    "'use client'" | "\"use client\""
                ) {
                    return true;
                }
            }
            _ => break,
        }
    }
    false
}

pub(super) fn client_module(source: &str) -> bool {
    source.contains("use client")
        && parse(source, "tsx").is_some_and(|tree| directive(tree.root_node(), source))
}

pub(super) fn scan(source: &str, syntax: &str) -> Scan {
    let Some(tree) = parse(source, syntax) else {
        return Scan::default();
    };
    let root = tree.root_node();
    let mut scan = Scan::default();
    let client = directive(root, source);
    let mut bindings = HashMap::new();
    for import in root
        .named_children(&mut root.walk())
        .filter(|n| n.kind() == "import_statement")
    {
        let Some(module) = import.child_by_field_name("source") else {
            continue;
        };
        let Some(clause) = import
            .named_child(0)
            .filter(|n| n.kind() == "import_clause")
        else {
            continue;
        };
        let mut bind = |local: Node, export: &str| {
            bindings.insert(
                &source[local.byte_range()],
                format!("{}:{export}", &source[module.byte_range()]),
            );
        };
        for part in clause.named_children(&mut clause.walk()) {
            match part.kind() {
                "identifier" => bind(part, "default"),
                "namespace_import" => {
                    if let Some(local) = part.named_child(0) {
                        bind(local, "*")
                    }
                }
                "named_imports" => {
                    for spec in part.named_children(&mut part.walk()) {
                        if let Some(name) = spec.child_by_field_name("name") {
                            bind(
                                spec.child_by_field_name("alias").unwrap_or(name),
                                &source[name.byte_range()],
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }
    if bindings.is_empty() && !client {
        return scan;
    }
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if matches!(
            node.kind(),
            "jsx_opening_element" | "jsx_self_closing_element"
        ) && let Some(tag) = node.child_by_field_name("name")
        {
            let name = &source[tag.byte_range()];
            let base = name.split('.').next().unwrap();
            if (name.contains('.') || !name.starts_with(|c: char| c.is_ascii_lowercase()))
                && !scan.tags.contains_key(name)
            {
                if let Some(binding) = bindings.get(base) {
                    let pos = tag.start_byte() + name.rfind('.').map_or(0, |i| i + 1);
                    scan.tags.insert(name.to_owned(), (binding.clone(), pos));
                } else if client {
                    scan.local.insert(name.to_owned());
                }
            }
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return scan;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_directives() {
        assert!(client_module(
            "// test\n'use strict'; /* hi */ \"use client\"; export default 1"
        ));
        for text in [
            "// 'use client'",
            "const x='use client';",
            "'use client' + str",
            "init(); 'use client';",
            "function f(){'use client';}",
        ] {
            assert!(!client_module(text), "{text}");
        }
    }
    #[test]
    fn imports_used_as_elements() {
        super::super::register();
        let text = r#"import A, {B as C, D} from './a';
import * as Menu from "./menu";
const x=<><A/><Menu.Item/><C/><A/><div/></>"#;
        for syntax in ["jsx", "tsx"] {
            let scan = scan(text, syntax);
            assert_eq!(scan.tags.len(), 3);
            assert_eq!(scan.tags["C"].0, "'./a':B");
            assert_eq!(scan.tags["Menu.Item"].1, text.find("Item").unwrap());
        }
    }
}
