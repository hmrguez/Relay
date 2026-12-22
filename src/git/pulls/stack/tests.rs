use super::*;

fn fields(number: u64, base: &str, head: &str) -> Value {
    json!({"title":head, "number":number, "isDraft":true,
        "url":format!("https://github.com/example/project/pull/{number}"),
        "headRefOid":"head", "baseRefOid":"base", "headRefName":head, "baseRefName":base})
}

fn pull(number: u64, base: &str, head: &str) -> Pull {
    serde_json::from_value(fields(number, base, head)).unwrap()
}

#[test]
fn native_positions_include_members_outside_the_list() {
    // Only the second PR appeared in the requested scope.
    let response = json!({"data":{"nodes":[{"stack":{"size":4, "entries":{"nodes":[
        {"position":3,"pullRequest":fields(12,"two","three")},
        {"position":1,"pullRequest":fields(9,"main","one")},
        {"position":4,"pullRequest":fields(14,"three","four")},
        {"position":2,"pullRequest":fields(7,"one","two")}
    ]}}}, {"stack": null}]}});
    let mut stacks = HashMap::new();
    collect(response, &mut stacks);
    let second = &stacks[&pull(7, "one", "two").url];
    assert_eq!(second.label(), "2 / 4");
    let first = second.step(false).unwrap();
    assert_eq!(first.number, 9);
    let first = first.stack.unwrap();
    assert_eq!(first.label(), "1 / 4");
    assert!(first.step(false).is_none());
    assert_eq!(first.neighbor(true).unwrap().number, 7);
    let third = second.step(true).unwrap();
    assert_eq!(third.number, 12);
    let last = third.stack.unwrap().step(true).unwrap();
    assert_eq!(last.number, 14);
    let last = last.stack.unwrap();
    assert_eq!(last.label(), "4 / 4");
    assert!(last.step(true).is_none());
}

#[test]
fn branch_stacks_follow_dependencies_and_leave_list_order_alone() {
    let mut rows = vec![
        pull(5, "ui", "tests"),
        pull(8, "main", "unrelated"),
        pull(4, "api", "ui"),
        pull(9, "main", "api"),
    ];
    infer(&mut rows);
    assert_eq!(rows[0].number, 5);
    assert_eq!(rows[0].stack.as_ref().unwrap().label(), "3 / 3");
    assert!(rows[1].stack.is_none());
    let middle = rows[2].stack.as_ref().unwrap();
    assert_eq!(middle.step(false).unwrap().number, 9);
    assert_eq!(middle.step(true).unwrap().number, 5);
}

#[test]
fn forks_cycles_and_ambiguous_branches_do_not_create_stacks() {
    let mut fork = pull(10, "main", "external");
    fork.is_cross_repository = true;
    let mut rows = vec![
        pull(1, "b", "a"),
        pull(2, "a", "b"),
        pull(3, "main", "parent"),
        pull(4, "parent", "left"),
        pull(5, "parent", "right"),
        pull(6, "main", "same"),
        pull(7, "dev", "same"),
        pull(8, "same", "child"),
        pull(9, "external", "local"),
        fork,
    ];
    infer(&mut rows);
    assert!(rows.iter().all(|p| p.stack.is_none()));
}

#[test]
fn refresh_relinks_retargeted_branches_without_expanding_the_list() {
    let mut rows = vec![pull(1, "main", "base"), pull(2, "base", "parent")];
    let mut current = pull(3, "parent", "changes");
    current.refresh_stack(Path::new("."), &mut rows);
    assert_eq!(current.stack.as_ref().unwrap().label(), "3 / 3");
    assert_eq!(rows.len(), 2);
    current.base_ref_name = "main".into();
    current.refresh_stack(Path::new("."), &mut rows);
    assert!(current.stack.is_none());
    assert_eq!(rows[1].stack.as_ref().unwrap().label(), "2 / 2");
    let mut second = rows[1].clone();
    second.base_ref_name = "main".into();
    second.refresh_stack(Path::new("."), &mut rows);
    assert!(rows.iter().all(|p| p.stack.is_none()));
}
