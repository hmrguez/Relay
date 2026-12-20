pub fn fuzzy(path: &str, query: &str) -> Option<usize> {
    let path = path.to_lowercase();
    let q = query.to_lowercase();
    let file = path.rsplit('/').next()?;
    if file == q {
        return Some(0);
    }
    if file.starts_with(&q) {
        return Some(1 + file.len());
    }
    if file.contains(&q) {
        return Some(100 + file.len());
    }
    let mut it = path.chars();
    for c in q.chars() {
        it.find(|&v| v == c)?;
    }
    Some(200 + path.len())
}
#[cfg(test)]
mod tests {
    use super::fuzzy;
    #[test]
    fn ranks_basename() {
        assert!(fuzzy("src/App.tsx", "app") < fuzzy("src/application.ts", "app"));
        assert!(fuzzy("src/main.ts", "smt").is_some())
    }
}
