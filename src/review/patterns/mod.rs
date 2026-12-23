use super::{Outline, Rules, rules, syntax::Syntax};
use std::{
    collections::{BTreeMap, HashSet},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
mod forward;
mod refactor;
mod site;
use refactor::Candidate;
use site::Site;
type Wires = BTreeMap<(usize, String, String, String), Option<usize>>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Pattern {
    Spacing,
    Receiver,
    Prop,
}
pub struct Batch {
    pub pattern: Pattern,
    pub members: Vec<usize>,
    pub label: String,
}

fn pair<'a>(out: &'a Outline, trees: &'a [[Syntax; 2]], id: usize) -> Option<[Site<'a>; 2]> {
    let e = &out.edits[id];
    let f = &out.files[e.file];
    let c = f.source.as_ref().ok()?;
    let sides = &trees[e.file];
    if f.previous.is_some()
        || sides[0].boundary != sides[1].boundary
        || rules::test(&f.path)
        || ["generated", "__snapshots__", ".d.ts", "/auth/"]
            .iter()
            .any(|s| f.path.contains(s))
    {
        return None;
    }
    let at = |side: usize| Site::from(&sides[side], &c.text[side], &e.spans[side]);
    Some([at(0)?, at(1)?])
}

pub fn analyze(
    out: &mut Outline,
    trees: &[[Syntax; 2]],
    seeds: &mut [usize],
    options: Rules,
    renders: &super::trace::Renders,
    cancelled: &AtomicBool,
) -> anyhow::Result<()> {
    if !options.syntax || !(options.spacing || options.receivers || options.props || options.order)
    {
        return Ok(());
    }
    let mut wires = Wires::new();
    if options.receivers {
        for id in 0..out.edits.len() {
            let e = &out.edits[id];
            if e.symbol == "constructor"
                && let Some(s) = pair(out, trees, id)
                && let Some((owner, service, deps)) = refactor::wiring(&s)
            {
                wires
                    .entry((e.file, owner, service, deps))
                    .and_modify(|v| *v = None)
                    .or_insert(Some(id));
                out.edits[id].reason = "Constructor wiring · verify dependency".into();
                out.edits[id].rank = rules::HIGH;
            }
        }
    }
    let mut candidates = Vec::new();
    let mut merge = BTreeMap::new();
    for id in 0..out.edits.len() {
        anyhow::ensure!(!cancelled.load(Ordering::Relaxed), "Cancelled");
        let Some(s) = pair(out, trees, id) else {
            continue;
        };
        if options.order
            && let Some(label) = site::permutation(&s)
        {
            let e = &mut out.edits[id];
            e.rank = rules::HIGH;
            e.reason = format!("{label} · {}", e.reason);
            continue;
        }
        let e = &out.edits[id];
        if e.symbol.is_empty()
            || out.origins.contains_key(&id)
            || e.spans[0].lines.len() != e.spans[1].lines.len()
        {
            continue;
        }
        let mut candidate = if options.spacing
            && e.spans[0].lines.len() == 1
            && let Some((template, valid)) = site::spacing(&s)
        {
            Candidate {
                pattern: Pattern::Spacing,
                family: "Horizontal spacing".into(),
                template,
                valid,
                wiring: None,
            }
        } else if options.receivers
            && let Some(c) = refactor::receiver(&s, e.file, &wires)
        {
            c
        } else if options.props
            && options.links
            && let Some(c) = forward::candidate(&s, id, out, trees, renders)
        {
            c
        } else {
            continue;
        };
        let lower = format!("{} {} {}", e.symbol, s[0].line, s[1].line).to_lowercase();
        candidate.valid &= e.rank != rules::HIGH
            && ![
                "auth",
                "permission",
                "access",
                "policy",
                "role",
                "session",
                "token",
                "guard",
                "allow",
                "deny",
                "secret",
                "password",
                "tenant",
                "admin",
                "effect",
                "validate",
                "secure",
                "isowner",
                "canedit",
                "canread",
                "canwrite",
                "grant",
                "privilege",
                "login",
                "logout",
                "check",
                "verify",
                "cache",
                "redirect",
                "delete",
                "update",
                "revoke",
                "destroy",
                "write",
                "insert",
                "save",
                "send",
                "fetch",
                "create",
                "remove",
                "mutate",
            ]
            .iter()
            .any(|k| lower.contains(k));
        if let Some(other) = candidate.wiring {
            merge.insert(seeds[id], seeds[other]);
            out.edits[id].links.push((other, candidate.family.clone()));
            out.edits[other].links.push((id, candidate.family.clone()));
        }
        candidates.push((id, candidate));
    }
    for seed in seeds.iter_mut() {
        if let Some(&next) = merge.get(seed) {
            *seed = next
        }
    }
    let mut families = BTreeMap::new();
    for (id, c) in candidates {
        families
            .entry((seeds[id], c.pattern, c.family))
            .or_insert_with(Vec::new)
            .push((id, c.template, c.valid))
    }
    for ((_, pattern, label), sites) in families {
        let minimum = options.minimum.max(3);
        let mut templates = BTreeMap::new();
        for (id, key, valid) in &sites {
            if *valid {
                templates.entry(key).or_insert_with(Vec::new).push(*id)
            }
        }
        let mut matched = HashSet::<usize>::new();
        for (_, members) in templates
            .into_iter()
            .filter(|(_, ids)| ids.len() >= minimum)
        {
            matched.extend(&members);
            let batch = Arc::new(Batch {
                pattern,
                members,
                label: label.clone(),
            });
            for &id in &batch.members {
                out.batches.insert(id, batch.clone());
                let e = &mut out.edits[id];
                e.reason = format!("{} · {} matches", batch.label, batch.members.len());
                e.rank = rules::SUPPORT;
            }
        }
        for (id, _, valid) in sites {
            if matched.contains(&id) {
                continue;
            }
            let e = &mut out.edits[id];
            if !matched.is_empty() || (!valid && pattern != Pattern::Spacing) {
                let expr =
                    &out.files[e.file].source.as_ref().unwrap().text[1][e.spans[1].bytes.clone()];
                e.reason = format!(
                    "Exception · {} · {}",
                    expr.trim().chars().take(100).collect::<String>(),
                    e.reason
                );
                e.rank = rules::HIGH;
            } else if valid {
                e.reason = format!("{label} · {}", e.reason);
            }
        }
    }
    Ok(())
}
