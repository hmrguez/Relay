use super::*;
pub(super) struct FileTree {
    pub(super) focus: FocusHandle,
    pub(super) scroll: UniformListScrollHandle,
    pub(super) index: usize,
    pub(super) refresh: Option<Task<()>>,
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
            refresh: None,
            dirs: Default::default(),
            entries: vec![],
            motion: None,
            paths: Default::default(),
        }
    }

    pub(super) fn reset(&mut self, root: &Path, expand_src: bool) {
        self.dirs = HashSet::from([root.to_owned()]);
        if expand_src {
            self.dirs.insert(root.join("src"));
        }
        self.paths = Default::default();
        self.refresh = None;
        self.entries.clear();
        self.index = 0;
        self.motion = None;
    }
}
impl Ide {
    pub(super) fn project_tree(&self, cx: &App) -> Vec<TreeEntry> {
        project::tree(
            &self.root,
            &self.files.dirs,
            cx.global::<Preferences>().behavior.show_git_folder,
        )
    }

    // Periodic directory scans can spend several frames in filesystem calls.
    pub(super) fn refresh_tree(&mut self, cx: &mut Cx) {
        let id = self.load_id;
        let root = self.root.clone();
        let dirs = self.files.dirs.clone();
        let show_git = cx.global::<Preferences>().behavior.show_git_folder;
        let task = cx
            .background_executor()
            .spawn(async move { (project::tree(&root, &dirs, show_git), dirs) });
        self.files.refresh = Some(cx.spawn(async move |weak, cx| {
            let (entries, dirs) = task.await;
            let _ = weak.update(cx, |v, cx| {
                if v.load_id == id && v.files.dirs == dirs && v.files.entries != entries {
                    v.files.entries = entries;
                    cx.notify();
                }
            });
        }));
    }

    pub(super) fn reveal(&mut self, force: bool, cx: &App) {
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
            self.files.refresh = None;
            self.files.entries = self.project_tree(cx);
            if let Some(i) = self.files.entries.iter().position(|(p, _, _)| p == path) {
                self.files.index = i;
                self.files
                    .scroll
                    .scroll_to_item(i, gpui::ScrollStrategy::Center);
            }
        }
    }
}
