use super::*;
#[test]
fn spacing_promotes_one_exception_in_a_hundred() {
    let body = |after| {
        let mut text = "function calculate() {\n".to_string();
        for n in 0..100 {
            let eq = if after { " = " } else { "=" };
            let value = if after && n == 63 { 300 } else { 30 };
            text.push_str(&format!(" const v{n}{eq}{value};\n log(v{n});\n"));
        }
        text + "}"
    };
    let out = build(vec![file("a.ts", &body(false), &body(true))]);
    assert_eq!(out.batches.len(), 99);
    assert_eq!(out.groups[0].members[0], 63);
    assert!(out.edits[63].reason.contains("300"));
}
#[test]
fn order_and_sensitive_constructs_stay_visible() {
    let old = "function run(id, opt) {\n const a='x';\n // hi\n const b='x';\n log();\n const c='x';\n log();\n const d={id,opt};\n return <View a={a} b={b} />;\n}";
    let new = old
        .replace("id, opt", "opt, id")
        .replace("='x'", " = 'x'")
        .replace("id,opt", "opt,id")
        .replace("a={a} b={b}", "b={b} a={a}");
    let out = build(vec![file("a.tsx", old, &new)]);
    assert!(out.batches.is_empty());
    assert!(
        out.edits
            .iter()
            .any(|e| e.reason.contains("(id, opt) → (opt, id)"))
    );
}
#[test]
fn receiver_requires_matching_wiring_and_arguments() {
    let old = "class Client {\n constructor(private readonly store: Store) {}\n run() {\n  this.store.read(id);\n  log();\n  this.store.read(id);\n  log();\n  this.store.read(id);\n  log();\n  this.store.read(other);\n }\n}";
    let new = old
        .replace("store: Store", "deps: { readonly store: Store }")
        .replace("this.store", "this.deps.store")
        .replace("read(other)", "read(id)");
    let out = build(vec![file("a.ts", old, &new)]);
    assert_eq!(
        out.batches.len(),
        3,
        "{:?}",
        out.edits.iter().map(|e| &e.reason).collect::<Vec<_>>()
    );
    assert!(out.edits[4].reason.contains("Exception"));
    assert!(out.edits[0].reason.contains("wiring"));
    let out = build(vec![file("a.ts", old, &new.replace("Store", "Wrong"))]);
    assert!(out.batches.is_empty());
}
#[test]
fn only_intermediate_resolved_wrappers_can_collapse() {
    let old = "function Start() { return <A />; }\n\nfunction A() { return <B />; }\n\nfunction B() { return <C />; }\n\nfunction C() { return <End />; }\n\nfunction End() { return <div />; }";
    let new = "function Start() { return <A label={value} />; }\n\nfunction A({ label }) { return <B label={label} />; }\n\nfunction B({ label }) { return <C label={label} />; }\n\nfunction C({ label }) { return <End label={label} />; }\n\nfunction End({ label }) { return <div>{label}</div>; }";
    let out = build(vec![file("a.tsx", old, new)]);
    assert_eq!(
        out.batches.keys().copied().collect::<Vec<_>>(),
        [1, 2, 3],
        "{:?}",
        out.edits
            .iter()
            .map(|e| (&e.reason, &e.links))
            .collect::<Vec<_>>()
    );
    let lines = |s: &str| s.replace("{ return", "{\n  return").replace("; }", ";\n}");
    let out = build(vec![file("a.tsx", &lines(old), &lines(new))]);
    assert_eq!(out.batches.len(), 3);
    for corrupt in [
        "label={other}",
        "{...props}",
        "label={label || fallback}",
        "ref={label}",
    ] {
        let out = build(vec![file(
            "a.tsx",
            old,
            &new.replace("<C label={label}", &format!("<C {corrupt}")),
        )]);
        assert!(out.batches.is_empty());
    }
}
