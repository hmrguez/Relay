use super::*;
use std::hash::{DefaultHasher, Hash, Hasher};
use tree_sitter::Node;

pub(super) fn hash(value: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

pub(super) struct Block {
    pub file: usize,
    pub role: &'static str,
    pub lines: std::ops::Range<usize>,
    pub bytes: std::ops::Range<usize>,
    pub edits: Vec<usize>,
    pub tokens: Vec<u64>,
    pub context: u64,
    pub bindings: u64,
    pub boundary: Option<&'static str>,
}

impl Block {
    pub fn keys(&self, similar: bool) -> impl Iterator<Item = u64> + '_ {
        std::iter::once(hash((self.role, &self.tokens))).chain(
            self.tokens
                .windows(6)
                .filter(move |_| similar)
                .map(|w| hash((self.role, w))),
        )
    }
}

fn collect(n: Node, text: &str, tokens: &mut Vec<u64>, depth: usize) -> Option<()> {
    if depth > 64 || tokens.len() > 1500 {
        return None;
    }
    if n.child_count() == 0 {
        tokens.push(hash((n.kind(), &text[n.byte_range()])));
    } else {
        for child in n.children(&mut n.walk()) {
            collect(child, text, tokens, depth + 1)?;
        }
    }
    Some(())
}

pub(super) fn index(out: &Outline, trees: &[[Syntax; 2]], rules: Rules, side: usize) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut budget = 350_000usize;
    for (file, pair) in trees.iter().enumerate() {
        let s = &pair[side];
        let Some(tree) = &s.tree else { continue };
        let text = &out.files[file].source.as_ref().unwrap().text[side];
        let start = out.edits.partition_point(|e| e.file < file);
        let end = out.edits.partition_point(|e| e.file <= file);
        let mut cursor = tree.walk();
        'nodes: loop {
            let n = cursor.node();
            let kind = n.kind();
            let statement = rules.fragments
                && matches!(
                    kind,
                    "lexical_declaration"
                        | "return_statement"
                        | "expression_statement"
                        | "if_statement"
                        | "try_statement"
                )
                && n.parent().is_some_and(|p| p.kind() == "statement_block");
            let declaration = matches!(
                kind,
                "function_declaration"
                    | "method_definition"
                    | "class_declaration"
                    | "interface_declaration"
                    | "type_alias_declaration"
            ) || (kind == "variable_declarator"
                && !n
                    .parent()
                    .and_then(|p| p.parent())
                    .is_some_and(|p| p.kind() == "statement_block"));
            let jsx = rules.fragments && matches!(kind, "jsx_element" | "jsx_self_closing_element");
            if statement || declaration || jsx {
                let next = statement.then(|| n.next_named_sibling()).flatten();
                for tail in [Some(n), next].into_iter().flatten() {
                    let bytes = n.start_byte()..tail.end_byte();
                    if !(24..=16000).contains(&bytes.len()) {
                        continue;
                    }
                    let lines = n.start_position().row + 1..tail.end_position().row + 2;
                    let first = start
                        + out.edits[start..end]
                            .partition_point(|e| e.spans[side].lines.end <= lines.start);
                    let edits = (first..end)
                        .take_while(|&i| out.edits[i].spans[side].lines.start < lines.end)
                        .filter(|&i| !out.edits[i].spans[side].lines.is_empty())
                        .collect::<Vec<_>>();
                    if edits.is_empty() && (side == 1 || !rules.copies) {
                        continue;
                    }
                    let mut tokens = Vec::new();
                    if collect(n, text, &mut tokens, 0).is_none()
                        || (n != tail && collect(tail, text, &mut tokens, 0).is_none())
                        || tokens.len() < 9
                    {
                        continue;
                    }
                    let Some(left) = budget.checked_sub(tokens.len()) else {
                        return blocks;
                    };
                    budget = left;
                    let context = hash((
                        s.boundary,
                        n.parent().map(|p| p.kind()),
                        s.scope(&lines).map(|i| &s.scopes[i].name),
                    ));
                    let mut imports = std::collections::BTreeSet::new();
                    let first = s.uses.partition_point(|(l, ..)| *l < lines.start);
                    for (line, name, _) in &s.uses[first..] {
                        if *line >= lines.end {
                            break;
                        }
                        if let Some((module, target)) = s.imports.get(name) {
                            let dir = if module.starts_with('.') {
                                std::path::Path::new(out.files[file].path(side)).parent()
                            } else {
                                None
                            };
                            imports.insert((name, dir, module, target, s.shadowed.contains(name)));
                        }
                    }
                    blocks.push(Block {
                        bindings: hash(imports),
                        boundary: s.boundary,
                        file,
                        role: if tail == n { kind } else { "statement run" },
                        lines,
                        bytes,
                        edits,
                        tokens,
                        context,
                    });
                }
            }
            if cursor.goto_first_child() {
                continue;
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    break 'nodes;
                }
            }
        }
    }
    blocks
}
