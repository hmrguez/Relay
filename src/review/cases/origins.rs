use super::*;
const BASE: &str = "export function subtotal(items: Item[]) {\n const subtotal = items.reduce((sum, item) => sum + item.price, 0);\n return subtotal * 2;\n}";
#[test]
fn compares_residual_with_real_coordinates_and_keeps_both_edits() {
    let new = BASE
        .replace("subtotal(items", "total(items")
        .replace("* 2", "* 3");
    let files = || vec![file("old.ts", BASE, ""), file("new.ts", "", &new)];
    let out = build(files());
    let id = out
        .edits
        .iter()
        .position(|e| e.file == 1 && e.spans[1].lines.start == 3)
        .unwrap();
    let m = &out.origins[&id];
    assert!(m.label.contains("with edits"));
    assert!(m.rows.iter().any(|(l, r, _)| l.is_none() && *r == Some(3)));
    assert_eq!(out.edits[id].rank, 0);
    assert_eq!(out.edits[m.targets[0].unwrap()].file, 0);
    let off = Outline::build(
        files(),
        Default::default(),
        Rules {
            origins: false,
            ..Default::default()
        },
        &Default::default(),
    )
    .unwrap();
    assert!(off.origins.is_empty());
}
#[test]
fn surviving_original_is_a_copy_and_duplicate_origins_are_ambiguous() {
    let out = build(vec![
        file("a.ts", BASE, &format!("{BASE}\nlog();")),
        file("b.ts", "", BASE),
    ]);
    assert!(out.origins.values().all(|m| m.targets[0].is_none()));
    assert!(out.origins.values().any(|m| m.label.contains("copy")));
    let out = build(vec![
        file("a.ts", BASE, ""),
        file("b.ts", BASE, ""),
        file("c.ts", "", BASE),
    ]);
    assert!(out.origins.is_empty());
    assert!(out.edits.iter().any(|e| e.reason.contains("Ambiguous")));
}
