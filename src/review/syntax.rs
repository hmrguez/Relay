use gpui_component::highlighter::LanguageRegistry;
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};
use tree_sitter::{Node, Parser};

pub struct Scope {
    pub name: String,
    pub lines: Range<usize>,
    pub exported: Option<String>,
    pub module_binding: bool,
}

#[derive(Default)]
pub struct Syntax {
    pub tree: Option<tree_sitter::Tree>,
    pub cuts: Vec<usize>,
    pub scopes: Vec<Scope>,
    pub imports: BTreeMap<String, (String, String)>,
    pub exports: BTreeMap<String, (String, String)>,
    pub uses: Vec<(usize, String, String)>,
    pub cache: Vec<(usize, String)>,
    pub shadowed: BTreeSet<String>,
    pub problem: Option<&'static str>,
    pub boundary: Option<&'static str>,
}

impl Syntax {
    pub fn parse(path: &str, text: &str) -> Self {
        let lang = match path.rsplit('.').next() {
            Some("ts" | "mts" | "cts") => "typescript",
            Some("tsx") => "tsx",
            _ => {
                return Self {
                    problem: Some("Unconnected · no TypeScript rules"),
                    ..Self::default()
                };
            }
        };
        let mut parser = Parser::new();
        let tree = (text.len() <= 1_000_000)
            .then(|| {
                let config = LanguageRegistry::singleton().language(lang)?;
                parser.set_language(&config.language).ok()?;
                parser.parse(text, None)
            })
            .flatten();
        let Some(tree) = tree.filter(|t| !t.root_node().has_error()) else {
            return Self {
                problem: Some("Unconnected · incomplete syntax or size limit"),
                ..Self::default()
            };
        };
        let mut s = Self::default();
        let mut cursor = tree.walk();
        loop {
            let n = cursor.node();
            s.visit(n, text);
            if cursor.goto_first_child() {
                continue;
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    s.uses.sort_by_key(|u| u.0);
                    s.cuts.sort_unstable();
                    s.cuts.dedup();
                    drop(cursor);
                    s.tree = Some(tree);
                    return s;
                }
            }
        }
    }

    fn visit(&mut self, n: Node, text: &str) {
        if !n.is_named() {
            return;
        }
        let Some(parent) = n.parent() else { return };
        let raw = |v: Node| &text[v.byte_range()];
        let field = |key: &str| n.child_by_field_name(key).map(raw);
        let line = n.start_position().row;
        let kind = n.kind();
        let top = parent.kind() == "program";
        let boundary = (top
            && (!matches!(kind, "import_statement" | "comment")
                || n.prev_named_sibling().is_none_or(|p| p.kind() != kind)))
            || kind == "method_definition"
            || (parent.kind() == "statement_block"
                && matches!(
                    kind,
                    "if_statement"
                        | "return_statement"
                        | "throw_statement"
                        | "try_statement"
                        | "for_statement"
                        | "switch_statement"
                        | "expression_statement"
                        | "lexical_declaration"
                ))
            || matches!(kind, "catch_clause" | "else_clause" | "finally_clause");
        if boundary
            && n.prev_named_sibling()
                .is_none_or(|p| p.end_position().row < line)
        {
            self.cuts.push(line);
        }
        if top && kind == "expression_statement" {
            match raw(n).trim_end_matches(';').trim_matches(['\'', '"']) {
                "use client" => self.boundary = Some("client"),
                "use server" => self.boundary = Some("server"),
                _ => (),
            }
        }
        if matches!(kind, "import_statement" | "export_statement") {
            self.bind(n, text);
        }
        if matches!(
            kind,
            "required_parameter"
                | "optional_parameter"
                | "catch_clause"
                | "variable_declarator"
                | "function_declaration"
                | "arrow_function"
        ) {
            let binding = field("pattern")
                .or_else(|| field("parameter"))
                .or_else(|| field("name"));
            let owner = if kind == "variable_declarator" {
                parent.parent()
            } else {
                Some(parent)
            };
            if !owner.is_some_and(|p| matches!(p.kind(), "program" | "export_statement"))
                && let Some(binding) = binding
            {
                self.shadowed.extend(
                    binding
                        .split(|c: char| !c.is_alphanumeric() && !matches!(c, '_' | '$'))
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned),
                );
            }
        }
        self.reference(n, parent, text);
        let wrapper = if kind == "variable_declarator" {
            parent
        } else {
            n
        };
        if !matches!(
            kind,
            "function_declaration"
                | "class_declaration"
                | "method_definition"
                | "variable_declarator"
                | "interface_declaration"
                | "type_alias_declaration"
                | "enum_declaration"
        ) {
            return;
        }
        let Some(owner) = wrapper.parent() else {
            return;
        };
        if kind == "variable_declarator" && !matches!(owner.kind(), "program" | "export_statement")
        {
            return;
        }
        let default =
            owner.kind() == "export_statement" && raw(owner).starts_with("export default");
        if let Some(name) = field("name").or(default.then_some("default")) {
            self.scopes.push(Scope {
                name: name.chars().take(80).collect(),
                lines: wrapper.start_position().row + 1..wrapper.end_position().row + 2,
                module_binding: matches!(owner.kind(), "program" | "export_statement"),
                exported: (owner.kind() == "export_statement").then(|| {
                    if default {
                        "default".into()
                    } else {
                        name.into()
                    }
                }),
            });
        }
    }

    pub fn scope(&self, lines: &Range<usize>) -> Option<usize> {
        if lines.is_empty() {
            return None;
        }
        self.scopes
            .iter()
            .enumerate()
            .rev()
            .find(|(_, s)| {
                s.lines.contains(&lines.start) && s.lines.end >= lines.end.saturating_sub(1)
            })
            .map(|(i, _)| i)
    }
}
