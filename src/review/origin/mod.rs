use super::{Outline, Rules, syntax::Syntax};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
mod blocks;
use blocks::{Block, index};

pub struct Match {
    pub label: String,
    pub warning: Option<&'static str>,
    pub locations: [String; 2],
    pub targets: [Option<usize>; 2],
    pub rows: Vec<(Option<usize>, Option<usize>, String)>,
}

fn overlap(a: &Block, b: &Block) -> bool {
    a.file == b.file && a.lines.start < b.lines.end && b.lines.start < a.lines.end
}

// Index bounded posting lists. Common anchors and tied candidates are deliberately
// inconclusive. Fingerprints nominate a pair, never authorize hiding an edit.
pub fn find(
    out: &mut Outline,
    trees: &[[Syntax; 2]],
    rules: Rules,
    cancelled: &AtomicBool,
) -> anyhow::Result<()> {
    let mut old = index(out, trees, rules, 0);
    let new = index(out, trees, rules, 1);
    // A changed line can contain an intact declaration (e.g. a final newline).
    let present = new
        .iter()
        .map(|b| (b.file, b.context, blocks::hash(&b.tokens)))
        .collect::<HashSet<_>>();
    for a in &mut old {
        if present.contains(&(a.file, a.context, blocks::hash(&a.tokens))) {
            a.edits.clear();
        }
    }
    let mut keys = HashMap::<u64, Vec<usize>>::new();
    for (i, b) in old.iter().enumerate() {
        if !rules.copies && b.edits.is_empty() {
            continue;
        }
        for key in b.keys(rules.similar) {
            let ids = keys.entry(key).or_default();
            if ids.len() < 5 && ids.last() != Some(&i) {
                ids.push(i)
            }
        }
    }
    let mut candidates = Vec::new();
    for (j, b) in new.iter().enumerate() {
        anyhow::ensure!(!cancelled.load(Ordering::Relaxed), "Cancelled");
        let mut votes = BTreeMap::<usize, usize>::new();
        for key in b.keys(rules.similar).collect::<HashSet<_>>() {
            if let Some(ids) = keys.get(&key).filter(|v| v.len() <= 4) {
                for &i in ids {
                    *votes.entry(i).or_default() += 1;
                }
            }
        }
        let mut scores = Vec::new();
        for (i, count) in votes {
            let a = &old[i];
            if a.role != b.role {
                continue;
            }
            let exact = a.tokens == b.tokens;
            if !exact
                && (!rules.similar
                    || count < 3
                    || count * 2 < a.tokens.len().max(b.tokens.len()).saturating_sub(5))
            {
                continue;
            }
            // A same-site candidate is evidence against an extraction.
            let score = if exact {
                100
            } else {
                count * 100 / (a.tokens.len().max(b.tokens.len()) - 5)
            };
            scores.push((score, i));
        }
        scores.sort_unstable_by(|a, b| b.cmp(a));
        let Some(&(score, i)) = scores.first() else {
            continue;
        };
        if overlap(&old[i], b)
            || (old[i].file == b.file && old[i].context == b.context && old[i].edits.is_empty())
        {
            continue;
        }
        if scores.get(1).is_some_and(|s| s.0 + 10 >= score) {
            let e = &mut out.edits[b.edits[0]];
            if !e.reason.contains("Ambiguous origin") {
                e.reason.push_str(" · Ambiguous origin")
            }
            continue;
        }
        candidates.push((i, j, score))
    }
    let mut counts = vec![0; old.len()];
    for &(i, _, _) in &candidates {
        counts[i] += 1
    }
    candidates.sort_by_key(|&(_, j, score)| std::cmp::Reverse((new[j].tokens.len(), score)));
    let mut claimed = HashSet::<usize>::new();
    for (i, j, _) in candidates {
        let a = &old[i];
        let b = &new[j];
        if counts[i] > 1 && !a.edits.is_empty() {
            out.edits[b.edits[0]]
                .reason
                .push_str(" · Multiple destinations");
            continue;
        }
        if b.edits.iter().any(|e| claimed.contains(e)) {
            continue;
        }
        if a.file == b.file && a.edits.iter().any(|e| b.edits.contains(e)) {
            continue;
        }
        anyhow::ensure!(!cancelled.load(Ordering::Relaxed), "Cancelled");
        attach(out, a, b);
        claimed.extend(&b.edits);
    }
    Ok(())
}

fn attach(out: &mut Outline, a: &Block, b: &Block) {
    let pair = [a, b];
    let locations = std::array::from_fn(|s| {
        format!(
            "{} L{}",
            out.files[pair[s].file].path(s),
            pair[s].lines.start
        )
    });
    let targets = pair.map(|p| p.edits.first().copied());
    let label = if a.edits.is_empty() {
        "Possible copy"
    } else if a.tokens != b.tokens {
        "Possible move with edits"
    } else {
        "Matching block"
    };
    let warning = if a.boundary != b.boundary {
        Some("Runtime boundary changed")
    } else if a.bindings != b.bindings {
        Some("Imported bindings differ")
    } else {
        None
    };
    let context = if let Some(warning) = warning {
        format!(" · {warning}")
    } else if a.context != b.context || a.file != b.file {
        " · Verify bindings and execution context".into()
    } else {
        String::new()
    };
    let text: [&str; 2] = std::array::from_fn(|s| {
        &out.files[pair[s].file].source.as_ref().unwrap().text[s][pair[s].bytes.clone()]
    });
    let mut rows = Vec::new();
    let parts = text.map(|s| s.split_inclusive('\n').collect::<Vec<_>>());
    let mut changed = [HashSet::new(), HashSet::new()];
    let diff = similar::TextDiff::configure()
        .timeout(std::time::Duration::from_millis(15))
        .diff_slices(&parts[0], &parts[1]);
    for change in diff.iter_all_changes() {
        let left = change.old_index().map(|n| n + a.lines.start);
        let right = change.new_index().map(|n| n + b.lines.start);
        if left.is_none() || right.is_none() {
            changed[0].extend(left);
            changed[1].extend(right);
        }
        rows.push((
            left,
            right,
            change.value().trim_end_matches('\n').to_owned(),
        ));
    }
    let comparison = Arc::new(Match {
        label: format!("{label} · {}{context}", b.role),
        warning,
        locations,
        targets,
        rows,
    });
    for (side, block) in pair.into_iter().enumerate() {
        for &id in &block.edits {
            if out.origins.contains_key(&id) {
                if let Some(other) = targets[1 - side] {
                    out.edits[id].links.push((other, comparison.label.clone()));
                }
                continue;
            }
            let e = &mut out.edits[id];
            let span = &e.spans[side].lines;
            let residual = span.clone().any(|n| changed[side].contains(&n));
            if let Some(warning) = warning
                && Some(id) == targets[side]
            {
                e.rank = super::rules::HIGH;
                e.reason = format!("{warning} · {}", e.reason)
            }
            if residual {
                e.rank = super::rules::HIGH;
                e.reason = format!("Changed in matched block · {}", e.reason);
            } else if e.rank != super::rules::HIGH
                && span.start >= block.lines.start
                && span.end <= block.lines.end
            {
                e.rank = super::rules::SUPPORT;
            }
            e.reason
                .push_str(&format!(" · {label} · {}", comparison.locations[1 - side]));
            if let Some(other) = targets[1 - side] {
                e.links.push((other, comparison.label.clone()));
            }
            out.origins.insert(id, comparison.clone());
        }
    }
}
