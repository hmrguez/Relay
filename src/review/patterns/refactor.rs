use super::*;
use site::Site;

fn identifier(s: &str) -> bool {
    s.starts_with(char::is_alphabetic) && s.chars().all(|c| c.is_alphanumeric() || c == '_')
}
fn class(site: &Site) -> Option<String> {
    let mut node = site.node;
    while node.kind() != "class_declaration" {
        node = node.parent()?;
    }
    Some(site.text[node.child_by_field_name("name")?.byte_range()].into())
}

pub(super) fn wiring(pair: &[Site; 2]) -> Option<(String, String, String)> {
    if pair
        .iter()
        .any(|s| s.node.kind() != "method_definition" || !s.whole())
        || class(&pair[0])? != class(&pair[1])?
    {
        return None;
    }
    let old = pair[0].parts()?;
    let new = pair[1].parts()?;
    let [
        "constructor",
        "(",
        "private",
        "readonly",
        service,
        ":",
        ty,
        ")",
        "{",
        "}",
    ] = old.as_slice()
    else {
        return None;
    };
    let [
        "constructor",
        "(",
        "private",
        "readonly",
        deps,
        ":",
        "{",
        "readonly",
        field,
        ":",
        other,
        "}",
        ")",
        "{",
        "}",
    ] = new.as_slice()
    else {
        return None;
    };
    if service != field
        || ty != other
        || !identifier(service)
        || !identifier(ty)
        || !identifier(deps)
    {
        return None;
    }
    Some((class(&pair[0])?, service.to_string(), deps.to_string()))
}

pub(super) struct Candidate {
    pub pattern: Pattern,
    pub family: String,
    pub template: String,
    pub valid: bool,
    pub wiring: Option<usize>,
}
pub(super) fn receiver(pair: &[Site; 2], file: usize, wires: &Wires) -> Option<Candidate> {
    if pair.iter().any(|s| {
        !s.whole() || !matches!(s.node.kind(), "expression_statement" | "return_statement")
    }) {
        return None;
    }
    let old = pair[0].parts()?;
    let new = pair[1].parts()?;
    let base = usize::from(old.first() == Some(&"return"));
    let ["this", ".", service, ".", method, "(", rest @ ..] = old.get(base..)? else {
        return None;
    };
    let ["this", ".", deps, ".", field, ".", target, "(", args @ ..] = new.get(base..)? else {
        return None;
    };
    let owner = class(&pair[0])?;
    if class(&pair[1])? != owner || !identifier(method) {
        return None;
    }
    let key = (file, owner.clone(), service.to_string(), deps.to_string());
    let wiring = wires.get(&key).copied().flatten();
    let direct = pair.iter().all(|s| {
        s.node.parent().is_some_and(|p| {
            p.kind() == "statement_block"
                && p.parent().is_some_and(|m| m.kind() == "method_definition")
        })
    });
    let valid = pair.iter().all(|s| s.line.lines().count() == 1)
        && direct
        && wiring.is_some()
        && service == field
        && method == target
        && args == rest
        && old[..base] == new[..base]
        && rest.ends_with(&[")", ";"])
        && rest[..rest.len() - 2]
            .iter()
            .all(|v| *v == "," || identifier(v) || v.parse::<u64>().is_ok());
    Some(Candidate {
        pattern: Pattern::Receiver,
        family: format!("{owner} · this.{service} → this.{deps}.{field}"),
        template: format!("{} {}", pair[0].node.kind(), old.join(" ")),
        valid,
        wiring,
    })
}

// Restrict the hole to component names along a resolved render chain. Both
// versions must render exactly the same child. No spread, other sink or effect.
pub(super) fn forward(
    pair: &[Site; 2],
    id: usize,
    out: &Outline,
    trees: &[[Syntax; 2]],
) -> Option<Candidate> {
    if pair.iter().any(|s| !s.whole()) {
        return None;
    }
    let old = pair[0].parts()?;
    let new = pair[1].parts()?;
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
    let e = &out.edits[id];
    let mut incoming = HashSet::new();
    let mut outgoing = [HashSet::new(), HashSet::new()];
    let mut valid = pair.iter().all(|s| s.line.lines().count() == 1)
        && source == owner
        && child == target
        && prop == attr
        && attr == value
        && identifier(prop)
        && !matches!(*prop, "key" | "ref" | "children")
        && child.starts_with(char::is_uppercase)
        && owner.starts_with(char::is_uppercase)
        && prop != child
        && prop != owner;
    for (other, why) in &e.links {
        let neighbor = &out.edits[*other];
        if why.starts_with(&format!("renders {child} · ")) {
            outgoing[usize::from(why.contains(" · new "))].insert(*other);
        }
        if why.starts_with(&format!("passes {prop} to {owner} · new ")) {
            incoming.insert(*other);
        }
        for side in 0..2 {
            let from = &trees[e.file][side];
            let to = &trees[neighbor.file][side];
            valid &= to.boundary == trees[neighbor.file][1 - side].boundary
                && from.boundary == to.boundary
                && from.imports == trees[e.file][1 - side].imports
                && !from.shadowed.contains(*target);
        }
    }
    valid &= incoming.len() == 1
        && outgoing[0] == outgoing[1]
        && outgoing[1].len() == 1
        && !incoming.contains(&id)
        && outgoing[1].iter().all(|&i| out.edits[i].symbol == *child);
    Some(Candidate {
        pattern: Pattern::Prop,
        family: format!("Forwards {prop}"),
        template: format!("{} {prop}", pair[0].node.kind()),
        valid,
        wiring: None,
    })
}
