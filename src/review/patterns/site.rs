use super::*;
use tree_sitter::Node;
pub(super) struct Site<'a> {
    pub lines: std::ops::Range<usize>,
    pub node: Node<'a>,
    pub text: &'a str,
    pub line: &'a str,
}
impl<'a> Site<'a> {
    pub fn from(tree: &'a Syntax, text: &'a str, span: &super::super::Span) -> Option<Self> {
        let line = &text[span.bytes.clone()];
        if line.len() > 4096 || span.lines.is_empty() {
            return None;
        }
        let start = span.bytes.end - line.trim_start().len();
        let end = span.bytes.start + line.trim_end().len();
        if start >= end {
            return None;
        }
        let mut node = tree
            .tree
            .as_ref()?
            .root_node()
            .named_descendant_for_byte_range(start, end)?;
        while let Some(p) = node
            .parent()
            .filter(|p| p.byte_range() == node.byte_range() && p.kind() != "program")
        {
            node = p
        }
        Some(Self {
            lines: span.lines.clone(),
            node,
            text,
            line,
        })
    }
    pub fn whole(&self) -> bool {
        self.line.trim() == &self.text[self.node.byte_range()]
    }
    pub fn parts(&self) -> Option<Vec<&'a str>> {
        let mut parts = Vec::new();
        let mut c = self.node.walk();
        loop {
            let n = c.node();
            if n.child_count() == 0 {
                parts.push(&self.text[n.byte_range()]);
            }
            if c.goto_first_child() {
                continue;
            }
            while !c.goto_next_sibling() {
                if !c.goto_parent() {
                    return Some(parts);
                }
            }
            if parts.len() > 128 {
                return None;
            }
        }
    }
}

fn signature(n: Node, text: &str, depth: usize, buf: &mut Vec<(u16, usize, String)>) -> Option<()> {
    if depth > 20
        || !matches!(
            n.kind(),
            "lexical_declaration"
                | "variable_declarator"
                | "identifier"
                | "const"
                | "let"
                | "="
                | "number"
                | "binary_expression"
                | "parenthesized_expression"
                | "+"
                | "-"
                | "*"
                | "/"
                | "%"
                | "("
                | ")"
                | ";"
                | "true"
                | "false"
        )
    {
        return None;
    }
    let token = if n.child_count() == 0 {
        text[n.byte_range()].into()
    } else {
        String::new()
    };
    buf.push((n.kind_id(), n.child_count(), token));
    for child in n.children(&mut n.walk()) {
        signature(child, text, depth + 1, buf)?;
    }
    Some(())
}
pub(super) fn spacing(pair: &[Site; 2]) -> Option<(String, bool)> {
    let mut keys = Vec::new();
    let mut tokens = Vec::new();
    for site in pair {
        let n = site.node;
        if !site.whole()
            || n.kind() != "lexical_declaration"
            || n.parent()?.kind() != "statement_block"
            || !site.line.trim_end().ends_with(';')
            || site
                .line
                .trim_end_matches(['\n', '\r'])
                .contains(['\n', '\r'])
            || site
                .line
                .chars()
                .any(|c| c.is_whitespace() && !matches!(c, ' ' | '\t' | '\r' | '\n'))
        {
            return None;
        }
        let mut sig = Vec::new();
        signature(n, site.text, 0, &mut sig)?;
        let key = sig.iter().map(|(k, _, _)| *k).collect::<Vec<_>>();
        keys.push(key);
        tokens.push(sig);
    }
    let ending = |s: &str| (s.ends_with('\n'), s.ends_with("\r\n"), s.ends_with('\r'));
    if keys[0] != keys[1] || ending(pair[0].line) != ending(pair[1].line) {
        return None;
    }
    Some((format!("{:?}", keys[0]), tokens[0] == tokens[1]))
}

pub(super) fn permutation(pair: &[Site; 2]) -> Option<String> {
    if pair.iter().any(|s| s.node.byte_range().len() > 16384) {
        return None;
    }
    let mut lists = Vec::new();
    for site in pair {
        let mut cursor = site.node.walk();
        let mut found = None;
        loop {
            let n = cursor.node();
            let kind = n.kind();
            if site.lines.contains(&(n.start_position().row + 1))
                && matches!(
                    kind,
                    "formal_parameters"
                        | "arguments"
                        | "object"
                        | "jsx_self_closing_element"
                        | "jsx_opening_element"
                )
            {
                let mut words = Vec::new();
                for child in n.named_children(&mut n.walk()) {
                    let item = match kind {
                        "jsx_self_closing_element" | "jsx_opening_element"
                            if child.kind() != "jsx_attribute" =>
                        {
                            continue;
                        }
                        "jsx_self_closing_element" | "jsx_opening_element" => {
                            child.named_child(0)?
                        }
                        "formal_parameters" => child.child_by_field_name("pattern")?,
                        "object" => child.child_by_field_name("key").unwrap_or(child),
                        _ => child,
                    };
                    words.push(&site.text[item.byte_range()]);
                }
                if words.len() >= 2 {
                    found = Some((kind, words));
                    break;
                }
            }
            if cursor.goto_first_child() {
                continue;
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    break;
                }
            }
            if cursor.node() == site.node {
                break;
            }
        }
        lists.push(found?);
    }
    let (kind, a) = &lists[0];
    let (other, b) = &lists[1];
    let mut left = a.clone();
    let mut right = b.clone();
    left.sort();
    right.sort();
    (kind == other && a != b && left == right).then(|| {
        format!(
            "Reordered {} · ({}) → ({})",
            kind.replace('_', " "),
            a.join(", "),
            b.join(", ")
        )
    })
}
