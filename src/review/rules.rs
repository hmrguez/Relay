pub const HIGH: u8 = 0;
pub const NORMAL: u8 = 1;
pub const SUPPORT: u8 = 2;

pub fn test(path: &str) -> bool {
    [".spec.", ".test.", "__tests__/", "tests/"]
        .iter()
        .any(|k| path.contains(k))
}

pub fn route(path: &str) -> Option<String> {
    if test(path) {
        return None;
    }
    let parts = path.split('/').collect::<Vec<_>>();
    let index = parts.iter().rposition(|p| matches!(*p, "pages" | "app"))?;
    let pages = parts[index] == "pages";
    let leaf = parts.last()?;
    if index + 1 >= parts.len() {
        return None;
    }
    let name = leaf.rsplit_once('.')?.0;
    if !pages
        && !matches!(
            name,
            "page" | "route" | "layout" | "error" | "loading" | "not-found"
        )
    {
        return None;
    }
    let mut url = parts[index + 1..parts.len() - 1]
        .iter()
        .copied()
        .filter(|s| !s.starts_with('@') && !(s.starts_with('(') && s.ends_with(')')))
        .collect::<Vec<_>>();
    if pages && name != "index" {
        url.push(name)
    }
    Some(format!(
        "{} /{}",
        if pages { "Pages" } else { name },
        url.join("/")
    ))
}

pub fn classify(
    path: &str,
    old: &str,
    new: &str,
    problem: Option<&str>,
    rules: super::Rules,
) -> (u8, String) {
    let has = |s: &str, tokens: &[&str]| tokens.iter().any(|k| s.contains(k));
    let both = |tokens: &[&str]| has(old, tokens) || has(new, tokens);
    let auth = [
        "auth",
        "permission",
        "session",
        "tenant",
        "policy",
        "access",
        "role",
        "secret",
        "token",
        "password",
    ];
    let guards = [
        "if (",
        "if(",
        "throw ",
        "assert",
        "invariant",
        "forbidden",
        "unauthorized",
        "403",
        "401",
    ];
    let a = old.to_lowercase();
    let b = new.to_lowercase();
    let assertions = ["expect(", "assert", "it(", "test(", ".toBe", ".toEqual"];
    let result = if test(path) && has(old, &assertions) && old != new {
        (HIGH, "Removed or changed assertion / test")
    } else if test(path) && !new.is_empty() {
        (SUPPORT, "Test evidence")
    } else if has(&a, &guards) && !has(&b, &guards) {
        (HIGH, "Removed guard or failure path")
    } else if has(&a, &auth)
        || has(&b, &auth)
        || has(&path.to_lowercase(), &["middleware.", "proxy.", "/auth/"])
    {
        (HIGH, "Access or runtime boundary")
    } else if rules.next
        && both(&[
            "use server",
            "use client",
            "use cache",
            "@next-codemod-error",
            "UnsafeUnwrapped",
            "getServerSideProps",
            "getStaticProps",
            "redirect(",
            "matcher:",
            "revalidate",
            "unstable_cache",
            "cacheTag(",
            "no-store",
        ])
    {
        (HIGH, "Next.js boundary, redirect or cache")
    } else if both(&[
        ".delete",
        ".remove",
        ".destroy",
        "DROP ",
        "DELETE ",
        ".truncate",
        "unlink(",
        ".revoke",
    ]) {
        (HIGH, "Destructive operation")
    } else if both(&[
        ".create",
        ".update",
        ".upsert",
        ".save(",
        ".insert",
        "fetch(",
        ".send(",
        ".transaction",
        "$transaction",
        "Promise.all",
        "method:",
    ]) {
        (HIGH, "Write, external call or concurrency")
    } else if rules.next
        && route(path).is_some()
        && both(&[
            " GET",
            " POST",
            " PUT",
            " PATCH",
            " DELETE",
            "export default",
        ])
    {
        (HIGH, "Route entry")
    } else if rules.react
        && both(&[
            "useEffect",
            "useLayoutEffect",
            "key=",
            "action=",
            "onSubmit",
            ".Provider",
            "useCallback",
        ])
    {
        (HIGH, "React identity, effect or form target")
    } else if let Some(problem) = problem {
        (NORMAL, problem)
    } else if has(&a, &guards) || has(&b, &guards) || both(&["catch", "else ", "finally"]) {
        (NORMAL, "Branch or failure handling")
    } else if both(&["return ", "Response.", "res."]) {
        (NORMAL, "Result or rendered output")
    } else if new.is_empty() {
        (NORMAL, "Removed code")
    } else if new.trim_start().starts_with("import ") {
        (NORMAL, "Module dependency")
    } else if both(&["export ", "interface ", "type "]) {
        (NORMAL, "Declaration or contract")
    } else {
        (NORMAL, "Changed behavior")
    };
    (result.0, result.1.into())
}
