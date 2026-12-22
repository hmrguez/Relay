use super::*;
use std::{collections::HashMap, sync::Arc};

// Members are plain snapshots without back references. A step carries the same
// ordering into the next review, even when its PR isn't in the filtered list.
#[derive(Clone)]
pub struct Stack {
    members: Arc<[Pull]>,
    index: usize,
}

impl Stack {
    pub fn label(&self) -> String {
        format!("{} / {}", self.index + 1, self.members.len())
    }

    fn adjacent(&self, next: bool) -> Option<usize> {
        self.index.checked_add_signed(if next { 1 } else { -1 })
    }

    pub fn neighbor(&self, next: bool) -> Option<&Pull> {
        self.members.get(self.adjacent(next)?)
    }

    pub fn step(&self, next: bool) -> Option<Pull> {
        let index = self.adjacent(next)?;
        let mut pull = self.members.get(index)?.clone();
        pull.stack = Some(Self {
            members: self.members.clone(),
            index,
        });
        Some(pull)
    }
}

// gh pr list doesn't expose stack entries. Batch just the listed node IDs and
// ask for the full members so scope, search and pagination don't cut a stack.
const QUERY: &str = r#"query($ids:[ID!]!){
    nodes(ids:$ids){... on PullRequest {
        stack { size entries(first:100){nodes{position pullRequest{
            id number title author{login} isDraft url baseRefOid headRefOid baseRefName headRefName
        }}}}
    }}
}"#;

#[derive(Deserialize)]
struct NativeStack {
    size: usize,
    entries: Entries,
}
#[derive(Deserialize)]
struct Entries {
    nodes: Vec<Entry>,
}
#[derive(Deserialize)]
struct Entry {
    position: usize,
    #[serde(rename = "pullRequest")]
    pull: Pull,
}

fn native(root: &Path, ids: &[&str]) -> Result<Value> {
    let output = gh(
        root,
        &["api", "graphql", "--hostname", "github.com"],
        Some(json!({"query": QUERY, "variables": {"ids": ids}})),
    )?;
    Ok(serde_json::from_slice(&output)?)
}

fn collect(mut data: Value, stacks: &mut HashMap<String, Stack>) {
    let Some(nodes) = data["data"]["nodes"].as_array_mut() else {
        return;
    };
    for node in nodes {
        let Some(value) = node.get_mut("stack").filter(|s| !s.is_null()) else {
            continue;
        };
        let Ok(stack) = serde_json::from_value::<NativeStack>(value.take()) else {
            continue;
        };
        let mut entries = stack.entries.nodes;
        if entries.len() < 2 || entries.len() != stack.size {
            continue;
        }
        entries.sort_by_key(|e| e.position);
        if !entries.iter().enumerate().all(|(i, e)| e.position == i + 1)
            || stacks.contains_key(&entries[0].pull.url)
        {
            continue;
        }
        let members: Arc<[Pull]> = entries.into_iter().map(|e| e.pull).collect();
        for (index, pull) in members.iter().enumerate() {
            stacks.insert(
                pull.url.clone(),
                Stack {
                    members: members.clone(),
                    index,
                },
            );
        }
    }
}

pub(super) fn populate(root: &Path, rows: &mut [Pull]) {
    let ids = rows
        .iter()
        .filter(|p| !p.is_cross_repository && !p.id.is_empty() && p.repo().is_ok())
        .map(|p| p.id.as_str())
        .collect::<Vec<_>>();
    let mut stacks = HashMap::new();
    for batch in ids.chunks(100) {
        // An unavailable stack API must never prevent listing or reviewing PRs.
        let Ok(data) = native(root, batch) else { break };
        collect(data, &mut stacks);
    }
    for pull in rows.iter_mut() {
        pull.stack = stacks.remove(&pull.url);
    }
    infer(rows);
}

// Also recognize traditional branch stacks. Only follow unique links from a
// root; forks, duplicate heads, diverging children and cycles give no order.
fn infer(rows: &mut [Pull]) {
    let mut heads = HashMap::new();
    let mut children = HashMap::new();
    for (i, p) in rows.iter().enumerate() {
        if p.is_cross_repository || p.head_ref_name.is_empty() || p.base_ref_name.is_empty() {
            continue;
        }
        heads
            .entry(p.head_ref_name.as_str())
            .and_modify(|v| *v = None)
            .or_insert(Some(i));
        children
            .entry(p.base_ref_name.as_str())
            .and_modify(|v| *v = None)
            .or_insert(Some(i));
    }
    let mut chains = Vec::new();
    for &root in heads.values().flatten() {
        if heads.contains_key(rows[root].base_ref_name.as_str()) || rows[root].stack.is_some() {
            continue;
        }
        let mut chain = vec![root];
        let mut current = root;
        while let Some(&Some(child)) = children.get(rows[current].head_ref_name.as_str()) {
            if rows[child].stack.is_some() || heads[rows[child].head_ref_name.as_str()].is_none() {
                break;
            }
            chain.push(child);
            current = child;
        }
        if chain.len() > 1 {
            chains.push(chain);
        }
    }
    for chain in chains {
        let members: Arc<[Pull]> = chain.iter().map(|&i| rows[i].clone()).collect();
        for (index, i) in chain.into_iter().enumerate() {
            rows[i].stack = Some(Stack {
                members: members.clone(),
                index,
            });
        }
    }
}

impl Pull {
    // A review opened via a stack can be outside the current list scope.
    // Include it in the lookup without adding it to the visible results.
    pub fn refresh_stack(&mut self, root: &Path, rows: &mut Vec<Pull>) {
        if let Some(i) = rows.iter().position(|row| row.url == self.url) {
            rows[i] = self.clone();
            populate(root, rows);
            self.stack = rows[i].stack.clone();
        } else {
            rows.push(self.clone());
            populate(root, rows);
            self.stack = rows.pop().unwrap().stack;
        }
    }
}

#[cfg(test)]
mod tests;
