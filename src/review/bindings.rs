use super::syntax::{Scope, Syntax};
use tree_sitter::Node;
impl Syntax {
    pub(super) fn bind(&mut self, n: Node, text: &str) {
        let raw = |v: Node| &text[v.byte_range()];
        let import = n.kind() == "import_statement";
        let module = n
            .child_by_field_name("source")
            .map(raw)
            .unwrap_or("")
            .trim_matches(['\'', '"']);
        if raw(n).starts_with("import type ") || raw(n).starts_with("export type ") {
            return;
        }
        let Some(clause) = n.named_child(0) else {
            return;
        };
        for part in clause.named_children(&mut clause.walk()) {
            if import && part.kind() == "identifier" {
                self.imports
                    .insert(raw(part).into(), (module.into(), "default".into()));
            }
            let mut spec = |node: Node| {
                if raw(node).starts_with("type ") {
                    return;
                }
                if let Some(name) = node.child_by_field_name("name") {
                    let alias = node.child_by_field_name("alias").unwrap_or(name);
                    if import {
                        self.imports
                            .insert(raw(alias).into(), (module.into(), raw(name).into()));
                    } else {
                        self.exports
                            .insert(raw(alias).into(), (module.into(), raw(name).into()));
                    }
                }
            };
            if part.kind() == "named_imports" {
                for child in part.named_children(&mut part.walk()) {
                    spec(child)
                }
            } else if part.kind() == "export_specifier" {
                spec(part)
            }
        }
    }
}

impl Syntax {
    pub(super) fn reference(&mut self, n: Node, parent: Node, text: &str) {
        let kind = n.kind();
        let raw = |v: Node| &text[v.byte_range()];
        let line = n.start_position().row;
        if kind == "jsx_attribute"
            && let Some(tag) = parent
                .child_by_field_name("name")
                .filter(|n| n.kind() == "identifier")
            && let Some(prop) = n.named_child(0)
            && raw(tag).starts_with(char::is_uppercase)
        {
            self.uses.push((
                line + 1,
                raw(tag).into(),
                format!("passes {} to", raw(prop)),
            ));
        }
        if kind == "call_expression"
            && let Some(callee) = n.child_by_field_name("function")
            && matches!(
                raw(callee),
                "cacheTag" | "revalidateTag" | "updateTag" | "revalidatePath"
            )
            && let Some(value) = n
                .child_by_field_name("arguments")
                .and_then(|a| a.named_child(0))
                .filter(|n| n.kind() == "string")
        {
            let prefix = if raw(callee) == "revalidatePath" {
                "path"
            } else {
                "tag"
            };
            let literal = raw(value).trim_matches(['\'', '"']);
            if literal.len() <= 256 && !literal.contains('\\') {
                self.cache.push((line + 1, format!("{prefix} {literal}")));
            }
        }
        let call = match kind {
            "call_expression" => n.child_by_field_name("function").map(|v| (v, "calls")),
            "jsx_opening_element" | "jsx_self_closing_element" => {
                n.child_by_field_name("name").map(|v| (v, "renders"))
            }
            "type_identifier" if parent.kind() == "type_annotation" => Some((n, "uses type")),
            "identifier"
                if matches!(
                    parent.kind(),
                    "arguments" | "jsx_expression" | "return_statement"
                ) =>
            {
                Some((n, "passes"))
            }
            _ => None,
        };
        if let Some((target, verb)) = call
            && matches!(target.kind(), "identifier" | "type_identifier")
        {
            let name = raw(target);
            self.uses.push((line + 1, name.into(), verb.into()));
            if matches!(name, "it" | "test" | "describe")
                && let Some(title) = n
                    .child_by_field_name("arguments")
                    .and_then(|a| a.named_child(0))
                    .filter(|n| n.kind() == "string")
            {
                self.scopes.push(Scope {
                    name: raw(title)
                        .trim_matches(['\'', '"'])
                        .chars()
                        .take(90)
                        .collect(),
                    lines: line + 1..n.end_position().row + 2,
                    exported: None,
                    module_binding: false,
                });
            }
            if name.starts_with("use") && name.chars().nth(3).is_some_and(char::is_uppercase) {
                self.scopes.push(Scope {
                    name: name.into(),
                    lines: line + 1..n.end_position().row + 2,
                    exported: None,
                    module_binding: false,
                });
            }
        }
    }
}
