use super::{A, CONTROLS, GitAction, Picker, action_icons, actions, check_mask, felt};
use gpui::AssetSource;

#[test]
fn felt_controls_render_at_menu_and_toolbar_sizes() {
    for &path in CONTROLS {
        for size in [12, 15] {
            check_mask(felt(path).unwrap(), path, size);
        }
    }
    for item in actions::SHORTCUTS {
        let glyph = action_icons::command(&item.action);
        assert!(
            super::Assets
                .load(super::control(glyph).0)
                .unwrap()
                .is_some(),
            "{}",
            item.name
        );
    }
}

#[test]
fn related_actions_have_distinct_silhouettes_across_menus() {
    let mut images = std::collections::HashSet::new();
    for (command, name) in [
        (A::Git(GitAction::Toggle), "git-log"),
        (A::Git(GitAction::Filter(Default::default())), "git-log"),
        (A::Pick(Picker::Branches), "branch"),
        (A::Git(GitAction::History(false)), "file-history"),
        (A::Git(GitAction::CommitFile), "commit"),
        (A::Git(GitAction::Commit(true)), "push"),
        (A::Git(GitAction::ToggleDiff(true)), "unified"),
        (A::Git(GitAction::ToggleDiff(false)), "split"),
        (A::Pick(Picker::Messages), "messages"),
        (A::Pick(Picker::Recent), "history"),
        (A::Pick(Picker::Files), "find-file"),
        (A::Pick(Picker::Text), "find-text"),
    ] {
        assert_eq!(action_icons::command(&command), name);
        let shape = felt(super::control(name).0).unwrap();
        assert!(images.insert(shape) || name == "git-log", "{name}");
    }
}

#[test]
fn component_icons_resolve_to_felt() {
    use gpui_component::{IconName::*, IconNamed};
    // These controls are requested directly by GPUI's search, inputs and menus.
    for icon in [
        CaseSensitive,
        Replace,
        ChevronLeft,
        ChevronRight,
        Close,
        CircleX,
        Eye,
        Loader,
        Check,
        Copy,
        ChevronDown,
        ExternalLink,
        Search,
        Inbox,
    ] {
        let path = icon.path();
        let svg = felt(&path).unwrap_or_else(|| panic!("missing {path}"));
        check_mask(svg, &path, 12);
    }
}

#[test]
fn asset_listing_only_returns_loadable_local_paths() {
    let paths = super::Assets.list("").unwrap();
    let mut seen = std::collections::HashSet::new();
    for path in &paths {
        assert!(seen.insert(path), "duplicate {path}");
        assert!(super::Assets.load(path).unwrap().is_some(), "{path}");
    }
    let controls = super::Assets.list("icons/").unwrap();
    assert_eq!(controls, CONTROLS);
    assert!(super::Assets.load("icons/bell.svg").unwrap().is_none());
}
