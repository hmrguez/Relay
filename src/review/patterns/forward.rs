use super::super::trace::Renders;
use super::*;
use refactor::identifier;

// Check the entire function, including unchanged closing braces. Inspect the
// return node itself so a line break after return cannot masquerade as JSX.
fn function<'a>(s: &Site<'a>) -> Option<Vec<&'a str>> {
    let n = if s.node.kind() == "export_statement" {
        s.node.child_by_field_name("declaration")?
    } else {
        s.node
    };
    if n.kind() != "function_declaration"
        || !matches!(n.parent()?.kind(), "program" | "export_statement")
    {
        return None;
    }
    let body = n.child_by_field_name("body")?;
    let ret = body.named_child(0)?;
    if body.named_child_count() != 1
        || ret.kind() != "return_statement"
        || ret.named_child(0)?.kind() != "jsx_self_closing_element"
    {
        return None;
    }
    let raw = &s.text[s.node.byte_range()];
    if !s.whole() && raw.strip_prefix(s.line.trim())?.trim() != "}" {
        return None;
    }
    s.parts()
}

// The incoming and outgoing edges must agree on both revisions. Only the
// wrapper and child names can vary between sites on the same resolved chain.
pub(super) fn candidate(
    pair: &[Site; 2],
    id: usize,
    out: &Outline,
    trees: &[[Syntax; 2]],
    renders: &Renders,
) -> Option<Candidate> {
    let old = function(&pair[0])?;
    let new = function(&pair[1])?;
    if old.first() != new.first() {
        return None;
    }
    let old = old.strip_prefix(&["export"]).unwrap_or(&old);
    let new = new.strip_prefix(&["export"]).unwrap_or(&new);
    let [
        "function",
        source,
        "(",
        ")",
        "{",
        "return",
        "<",
        child,
        "/>",
        ";",
        "}",
    ] = old
    else {
        return None;
    };
    let [
        "function",
        owner,
        "(",
        "{",
        prop,
        "}",
        ")",
        "{",
        "return",
        "<",
        target,
        attr,
        "=",
        "{",
        value,
        "}",
        "/>",
        ";",
        "}",
    ] = new
    else {
        return None;
    };
    let mut valid = source == owner
        && child == target
        && prop == attr
        && attr == value
        && identifier(prop)
        && !matches!(*prop, "key" | "ref" | "children")
        && child.starts_with(char::is_uppercase)
        && owner.starts_with(char::is_uppercase)
        && prop != child
        && prop != owner;
    let file = out.edits[id].file;
    let connected = || -> Option<bool> {
        let [caller] = renders.callers[1].get(&id)?.as_slice() else {
            return None;
        };
        let [sink] = renders.children[1].get(&id)?.as_slice() else {
            return None;
        };
        let [(provider, name)] = renders.props.get(&id)?.as_slice() else {
            return None;
        };
        if caller != provider || name != prop || caller == sink || out.edits[*sink].symbol != *child
        {
            return None;
        }
        for side in 0..2 {
            if renders.callers[side].get(&id)?.as_slice() != [*caller]
                || renders.children[side].get(&id)?.as_slice() != [*sink]
            {
                return None;
            }
            let from = &trees[file][side];
            if from.imports != trees[file][1 - side].imports || from.shadowed.contains(*target) {
                return None;
            }
            for other in [caller, sink] {
                let neighbor = out.edits[*other].file;
                if trees[neighbor][side].boundary != from.boundary
                    || out.files[neighbor].previous.is_some()
                {
                    return None;
                }
            }
        }
        Some(true)
    };
    valid &= connected().unwrap_or(false);
    Some(Candidate {
        pattern: Pattern::Prop,
        family: format!("Forwards {prop}"),
        template: format!("{} {prop}", pair[0].node.kind()),
        valid,
        wiring: None,
    })
}
