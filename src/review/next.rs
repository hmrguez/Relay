use super::{Configs, Outline, rules, syntax::Syntax};
use std::{collections::BTreeMap, path::Path};

// Context edges carry no coverage. Layout ancestry and matching cache keys do
// not establish execution order, so they are excluded from call-chain merging.
pub fn relate(out: &mut Outline, trees: &[[Syntax; 2]], configs: &Configs) {
    for side in 0..2 {
        let version = if side == 0 { "old" } else { "new" };
        let mut leads = BTreeMap::new();
        let mut keys = BTreeMap::new();
        let mut links = vec![];
        for (i, e) in out.edits.iter().enumerate() {
            if e.spans[side].lines.is_empty() {
                continue;
            }
            let path = out.files[e.file].path(side);
            let best = leads.entry(path).or_insert(i);
            if e.rank < out.edits[*best].rank {
                *best = i
            }
            for (line, key) in &trees[e.file][side].cache {
                if e.spans[side].lines.contains(line)
                    && let Some(&j) = keys.get(key)
                    && i != j
                {
                    links.push((i, j, format!("Same {key} · {version}")));
                } else if e.spans[side].lines.contains(line) {
                    keys.insert(key, i);
                }
            }
        }
        for (&path, &id) in &leads {
            let Some(route) = rules::route(path) else {
                continue;
            };
            let mut parents = Path::new(path).ancestors().skip(1);
            if let Some(package) = parents
                .clone()
                .find_map(|p| configs[side].get(p.join("package.json").to_str()?))
                && let Ok(json) = serde_json::from_str::<serde_json::Value>(package)
                && let Some(next) = json["dependencies"]["next"]
                    .as_str()
                    .or_else(|| json["devDependencies"]["next"].as_str())
            {
                let info = format!(" · Next.js {next}");
                if !out.edits[id].reason.contains(&info) {
                    out.edits[id].reason.push_str(&info)
                }
            }
            if !route.starts_with("page ") {
                continue;
            }
            for dir in &mut parents {
                let key = dir.join("layout.tsx");
                if let Some(&layout) = leads.get(key.to_str().unwrap()) {
                    links.push((layout, id, format!("Layout for {route} · {version}")));
                }
                if dir.ends_with("app") {
                    break;
                }
            }
        }
        for (i, j, reason) in links {
            out.edits[i].links.push((j, reason.clone()));
            out.edits[j].links.push((i, reason));
        }
    }
}
