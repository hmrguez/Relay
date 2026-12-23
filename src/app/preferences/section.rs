#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    General,
    Appearance,
    Layout,
    Editor,
    Saving,
    Preview,
    Project,
    Search,
    Languages,
    Sessions,
    Terminal,
    Git,
    Groups,
    Data,
    Keys,
}

impl Section {
    pub const ALL: &[(Self, &str, &str)] = &[
        (Self::General, "General", "settings-2"),
        (Self::Appearance, "Appearance", "palette"),
        (Self::Layout, "Layout", "layout-dashboard"),
        (Self::Editor, "Editor", "compose"),
        (Self::Saving, "Saving", "save"),
        (Self::Preview, "Previews", "eye"),
        (Self::Project, "Project", "folder"),
        (Self::Search, "Search", "search"),
        (Self::Languages, "Languages", "book-open"),
        (Self::Sessions, "Sessions", "agents"),
        (Self::Terminal, "Terminal", "square-terminal"),
        (Self::Git, "Git", "branch"),
        (Self::Groups, "Review Groups", "review"),
        (Self::Data, "Data", "db"),
        (Self::Keys, "Shortcuts", "keyboard"),
    ];
    pub fn label(self) -> &'static str {
        Self::ALL.iter().find(|s| s.0 == self).unwrap().1
    }
}
