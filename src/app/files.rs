use super::*;
pub(super) struct FileTree {
    pub(super) focus: FocusHandle,
    pub(super) scroll: UniformListScrollHandle,
    pub(super) index: usize,
    pub(super) dirs: HashSet<PathBuf>,
    pub(super) entries: Vec<TreeEntry>,
    pub(super) motion: Option<ui::FolderMotion>,
    pub(super) paths: Arc<Vec<PathBuf>>,
}
impl FileTree {
    pub(super) fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle(),
            scroll: Default::default(),
            index: 0,
            dirs: Default::default(),
            entries: vec![],
            motion: None,
            paths: Default::default(),
        }
    }

    pub(super) fn reset(&mut self, root: &Path) {
        self.dirs = HashSet::from([root.to_owned(), root.join("src")]);
        self.paths = Default::default();
        self.entries.clear();
        self.index = 0;
        self.motion = None;
    }
}
impl Ide {
    pub(super) fn reveal(&mut self, force: bool) {
        self.files.motion = None;
        if let Page::File(path) = &self.page {
            if !force && !project::auto_reveal(&self.root, path) {
                return;
            }
            for p in path
                .ancestors()
                .skip(1)
                .take_while(|p| p.starts_with(&self.root))
            {
                self.files.dirs.insert(p.to_owned());
            }
            self.files.entries = project::tree(&self.root, &self.files.dirs);
            if let Some(i) = self.files.entries.iter().position(|(p, _, _)| p == path) {
                self.files.index = i;
                self.files
                    .scroll
                    .scroll_to_item(i, gpui::ScrollStrategy::Center);
            }
        }
    }
}
