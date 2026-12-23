use super::syntax::Syntax;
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
