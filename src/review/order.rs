use super::outline::Group;
use super::{Outline, rules};
use std::collections::BTreeMap;
impl Outline {
    pub(super) fn order(&mut self, seeds: Vec<usize>, rules: super::Rules) {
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
