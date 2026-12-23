use super::{Comparison, Span, rules, syntax::Syntax, trace};
use std::{collections::BTreeMap, sync::Arc};

pub struct File {
    pub path: String,
    pub previous: Option<String>,
    pub status: String,
    pub source: Result<Arc<Comparison>, String>,
}
impl File {
    pub fn path(&self, side: usize) -> &str {
        if side == 0
            && let Some(old) = &self.previous
        {
            return old;
        }
        &self.path
    }
}
#[derive(Default)]
pub struct Outline {
    pub files: Vec<File>,
    pub edits: Vec<Edit>,
    pub groups: Vec<Group>,
    pub owners: Vec<usize>,
    pub config_id: u64,
}
pub struct Edit {
    pub file: usize,
    pub spans: [Span; 2],
    pub symbol: String,
    pub reason: String,
    pub rank: u8,
    pub links: Vec<(usize, String)>,
}
impl Edit {
    pub fn target(&self) -> Option<(bool, usize)> {
        [1, 0]
            .into_iter()
            .find(|&i| !self.spans[i].lines.is_empty())
            .map(|i| (i == 0, self.spans[i].lines.start))
    }
}
pub struct Group {
    pub title: String,
    pub members: Vec<usize>,
}

pub type Configs = [BTreeMap<String, Arc<str>>; 2];
impl Outline {
    pub fn build(
        files: Vec<File>,
        mut configs: Configs,
        rules: super::Rules,
        cancelled: &std::sync::atomic::AtomicBool,
    ) -> anyhow::Result<Self> {
        let mut out = Self {
            files,
            ..Default::default()
        };
        let mut trees = Vec::new();
        let mut scopes = BTreeMap::new();
        let mut seeds = Vec::new();
        for (index, f) in out.files.iter().enumerate() {
            anyhow::ensure!(
                !cancelled.load(std::sync::atomic::Ordering::Relaxed),
                "Cancelled"
            );
            let text = f.source.as_ref().ok();
            let syntax: [Syntax; 2] = std::array::from_fn(|i| {
                let Some(c) = text else {
                    return Syntax::default();
                };
                if f.path(i).ends_with("tsconfig.json") || f.path(i).ends_with("package.json") {
                    configs[i].insert(f.path(i).into(), c.text[i].clone());
                }
                if rules.syntax {
                    Syntax::parse(f.path(i), &c.text[i])
                } else {
                    Syntax {
                        problem: Some("Syntax rules off"),
                        ..Default::default()
                    }
                }
            });
            let parts = text
                .map(|c| c.spans(syntax.each_ref().map(|s| s.cuts.as_slice())))
                .unwrap_or_default();
            if parts.is_empty() {
                let reason = match &f.source {
                    Err(e) => format!("Unavailable · {e}"),
                    Ok(_) if f.previous.is_some() => format!("Renamed from {}", f.path(0)),
                    _ => format!("{} · no text differences", f.status.trim()),
                };
                seeds.push(out.edits.len());
                out.edits.push(Edit {
                    file: index,
                    spans: Default::default(),
                    symbol: String::new(),
                    reason,
                    rank: if rules.next
                        && f.previous.is_some()
                        && rules::route(f.path(0)) != rules::route(&f.path)
                    {
                        rules::HIGH
                    } else {
                        rules::NORMAL
                    },
                    links: vec![],
                });
            }
            for spans in parts {
                let c = text.unwrap();
                let id = out.edits.len();
                let side = usize::from(!spans[1].lines.is_empty());
                let path = f.path(side);
                let scope = syntax[side].scope(&spans[side].lines);
                let symbol = scope
                    .map(|n| syntax[side].scopes[n].name.clone())
                    .unwrap_or_default();
                let mut seed = id;
                for i in [side, 1 - side] {
                    if let Some(n) = syntax[i].scope(&spans[i].lines) {
                        let owner = *scopes.entry((index, i, n)).or_insert(seed);
                        if side == i {
                            seed = owner
                        }
                    }
                }
                seeds.push(seed);
                let problem = (0..2).find_map(|i| {
                    (!spans[i].lines.is_empty())
                        .then_some(syntax[i].problem)
                        .flatten()
                });
                let (mut rank, mut reason) = rules::classify(
                    path,
                    &c.text[0][spans[0].bytes.clone()],
                    &c.text[1][spans[1].bytes.clone()],
                    problem,
                    rules,
                );
                if rules.next
                    && f.previous.is_some()
                    && rules::route(f.path(0)) != rules::route(&f.path)
                {
                    rank = rules::HIGH;
                    reason = format!("Route moved · {}", f.path(0));
                }
                if let Some(p) = problem
                    && !reason.contains(p)
                {
                    reason.push_str(&format!(" · {p}"))
                }
                out.edits.push(Edit {
                    file: index,
                    spans,
                    symbol,
                    reason,
                    rank,
                    links: vec![],
                });
            }
            trees.push(syntax);
        }
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        configs.hash(&mut h);
        out.config_id = h.finish();
        if rules.links && rules.next {
            super::next::relate(&mut out, &trees, &configs)
        }
        if rules.links {
            trace::connect(
                &mut out, &trees, &scopes, &configs, &mut seeds, rules.next, cancelled,
            )?
        }
        // Unexplained sites are a checklist, not evidence for a common behavior.
        let mut unconnected = BTreeMap::new();
        for (i, e) in out.edits.iter().enumerate() {
            if e.symbol.is_empty()
                && e.links.is_empty()
                && e.rank != rules::HIGH
                && e.target().is_some()
            {
                seeds[i] = *unconnected.entry(e.rank).or_insert(i);
            }
        }
        out.order(seeds, rules);
        Ok(out)
    }

    fn order(&mut self, seeds: Vec<usize>, rules: super::Rules) {
        let mut groups = BTreeMap::<usize, Vec<usize>>::new();
        for (id, seed) in seeds.into_iter().enumerate() {
            groups.entry(seed).or_default().push(id)
        }
        let key = |id: &usize| {
            let e = &self.edits[*id];
            (
                if rules.prioritize {
                    (e.rank, rules::priority(&e.reason))
                } else {
                    (0, 0)
                },
                &self.files[e.file].path,
                e.spans[0].lines.start,
                e.spans[1].lines.start,
            )
        };
        for (seed, mut members) in groups {
            members.sort_by_key(key);
            let e = &self.edits[seed];
            let f = &self.files[e.file];
            let path = f.path(usize::from(!e.spans[1].lines.is_empty()));
            let label = if e.symbol.is_empty() {
                path.rsplit('/').next().unwrap()
            } else {
                &e.symbol
            };
            let title = if e.symbol.is_empty() && members.len() > 1 && e.links.is_empty() {
                "Unconnected changes".into()
            } else if rules.next
                && let Some(route) = rules::route(path)
            {
                format!("{label} · {route}")
            } else {
                label.into()
            };
            self.groups.push(Group { title, members });
        }
        self.groups.sort_by_key(|g| key(&g.members[0]));
        self.owners = vec![usize::MAX; self.edits.len()];
        for (i, g) in self.groups.iter().enumerate() {
            for id in &g.members {
                self.owners[*id] = i
            }
        }
    }
}
