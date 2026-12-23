use super::{
    outline::{Configs, Outline},
    rules,
    syntax::Syntax,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path},
};

fn relative(base: &Path, path: &str) -> Option<String> {
    let mut result = base.to_owned();
    for part in Path::new(path).components() {
        match part {
            Component::Normal(p) => result.push(p),
            Component::CurDir => (),
            Component::ParentDir if result.pop() => (),
            _ => return None,
        }
    }
    result.to_str().map(str::to_owned)
}

struct Graph<'a> {
    side: usize,
    paths: BTreeMap<&'a str, usize>,
    trees: &'a [[Syntax; 2]],
    configs: &'a Configs,
}

impl Graph<'_> {
    fn module(&self, path: &str, module: &str) -> Option<usize> {
        let dir = Path::new(path).parent()?;
        let base = if module.starts_with('.') {
            relative(dir, module)?
        } else {
            let configs = &self.configs[self.side];
            let (root, json) = dir
                .ancestors()
                .map(|d| (d, configs.get(d.join("tsconfig.json").to_str().unwrap())))
                .find(|(d, c)| {
                    c.is_some() || configs.contains_key(d.join("package.json").to_str().unwrap())
                })?;
            let config: serde_json::Value = serde_json::from_str(json?).ok()?;
            let options = &config["compilerOptions"];
            let root = relative(root, options["baseUrl"].as_str().unwrap_or("."))?;
            let mut candidates =
                options["paths"]
                    .as_object()?
                    .iter()
                    .filter_map(|(alias, targets)| {
                        let suffix = module.strip_prefix(alias.strip_suffix('*')?)?;
                        let [target] = targets.as_array()?.as_slice() else {
                            return None;
                        };
                        relative(Path::new(&root), &target.as_str()?.replace('*', suffix))
                    });
            let result = candidates.next()?;
            if candidates.next().is_some() {
                return None;
            }
            result
        };
        let mut matches = ["", ".ts", ".tsx", "/index.ts", "/index.tsx"]
            .into_iter()
            .filter_map(|suffix| self.paths.get(format!("{base}{suffix}").as_str()));
        let target = *matches.next()?;
        matches.next().is_none().then_some(target)
    }

    fn definition(
        &self,
        files: &[super::File],
        mut file: usize,
        mut name: String,
    ) -> Option<(usize, usize, usize)> {
        for depth in 0..8 {
            let s = &self.trees[file][self.side];
            if s.shadowed.contains(&name) {
                return None;
            }
            let edge = if depth == 0 {
                s.imports.get(&name)
            } else {
                s.exports.get(&name)
            };
            if let Some((module, target)) = edge {
                name = target.clone();
                if !module.is_empty() {
                    file = self.module(files[file].path(self.side), module)?;
                    continue;
                }
            }
            let mut found = s.scopes.iter().enumerate().filter(|(_, scope)| {
                if !scope.module_binding {
                    return false;
                }
                if depth == 0 || edge.is_some() {
                    scope.name == name
                } else {
                    scope.exported.as_ref() == Some(&name)
                }
            });
            let (n, _) = found.next()?;
            return found.next().is_none().then_some((file, self.side, n));
        }
        None
    }
}

#[derive(Default)]
pub(super) struct Renders {
    pub callers: [BTreeMap<usize, Vec<usize>>; 2],
    pub children: [BTreeMap<usize, Vec<usize>>; 2],
    pub props: BTreeMap<usize, Vec<(usize, String)>>,
}

// Link only actual references on changed lines. A common import or a shared spelling
// is never an edge. Fan-in, competing callees and cycles remain navigable links.
pub fn connect(
    out: &mut Outline,
    trees: &[[Syntax; 2]],
    scopes: &BTreeMap<(usize, usize, usize), usize>,
    configs: &Configs,
    seeds: &mut [usize],
    next: bool,
    cancelled: &std::sync::atomic::AtomicBool,
) -> anyhow::Result<Renders> {
    let mut renders = Renders::default();
    let mut targets = BTreeMap::<usize, BTreeSet<usize>>::new();
    let mut callers = BTreeMap::<usize, BTreeSet<usize>>::new();
    for side in 0..2 {
        let graph = Graph {
            side,
            paths: out
                .files
                .iter()
                .enumerate()
                .filter(|(_, f)| f.source.as_ref().is_ok_and(|c| !c.text[side].is_empty()))
                .map(|(i, f)| (f.path(side), i))
                .collect(),
            trees,
            configs,
        };
        for id in 0..out.edits.len() {
            anyhow::ensure!(
                !cancelled.load(std::sync::atomic::Ordering::Relaxed),
                "Cancelled"
            );
            let file = out.edits[id].file;
            let lines = out.edits[id].spans[side].lines.clone();
            let s = &trees[file][side];
            let start = s.uses.partition_point(|(l, ..)| *l < lines.start);
            for (line, name, verb) in &s.uses[start..] {
                if *line >= lines.end {
                    break;
                }
                let Some(def) = graph.definition(&out.files, file, name.clone()) else {
                    if s.imports.contains_key(name) && !out.edits[id].reason.contains("unresolved")
                    {
                        out.edits[id]
                            .reason
                            .push_str(&format!(" · unresolved {name}"));
                    }
                    continue;
                };
                let Some(&to) = scopes.get(&def) else {
                    continue;
                };
                let (a, b) = (seeds[id], seeds[to]);
                if a == b {
                    continue;
                }
                if verb == "renders" {
                    renders.callers[side].entry(to).or_default().push(id);
                    renders.children[side].entry(id).or_default().push(to);
                } else if side == 1
                    && let Some(prop) = verb
                        .strip_prefix("passes ")
                        .and_then(|v| v.strip_suffix(" to"))
                {
                    renders
                        .props
                        .entry(to)
                        .or_default()
                        .push((id, prop.to_owned()));
                }
                let version = if side == 0 { "old" } else { "new" };
                let reason = format!("{verb} {name} · {version} L{line}");
                out.edits[id].links.push((to, reason.clone()));
                out.edits[to].links.push((id, reason));
                if next && s.boundary != trees[def.0][side].boundary && file != def.0 {
                    out.edits[id].rank = rules::HIGH;
                    out.edits[id].reason.push_str(" · check runtime boundary");
                    continue;
                }
                if verb == "uses type" || verb == "passes" {
                    continue;
                }
                targets.entry(a).or_default().insert(b);
                callers.entry(b).or_default().insert(a);
            }
        }
    }
    let effects = out
        .edits
        .iter()
        .enumerate()
        .filter(|(_, e)| e.reason.starts_with("Destructive") || e.reason.starts_with("Write,"))
        .map(|(i, _)| seeds[i])
        .collect::<BTreeSet<_>>();
    let initial = seeds.to_vec();
    for seed in seeds.iter_mut() {
        let mut current = *seed;
        let mut seen = BTreeSet::new();
        while seen.insert(current) && seen.len() <= 8 {
            let Some(dest) = targets.get(&current).filter(|set| set.len() == 1) else {
                break;
            };
            let next = *dest.first().unwrap();
            let test = rules::test(&out.files[out.edits[current].file].path);
            if !test && effects.contains(&current) && effects.contains(&next) {
                break;
            }
            if !test
                && callers[&next]
                    .iter()
                    .filter(|i| !rules::test(&out.files[out.edits[**i].file].path))
                    .count()
                    > 1
            {
                break;
            }
            if seen.contains(&next) {
                current = *seed;
                break;
            }
            current = initial[next];
        }
        *seed = current;
    }
    Ok(renders)
}
