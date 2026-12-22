use super::*;
use git::pulls::{self as api, Pull, Review, Scope, Source};
use std::collections::VecDeque;
mod actions;
mod files;

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Files,
    Comments,
}

#[derive(Clone, PartialEq)]
pub enum Action {
    Filter(Scope),
    More,
    Refresh,
    Open(usize),
    Back,
    Web,
    Tab(Tab),
    File(usize),
    Step(bool),
    Viewed(usize),
    Thread(usize),
}

pub struct Pulls {
    pub search: Field,
    pub scope: Scope,
    pub rows: Vec<Pull>,
    pub limit: usize,
    pub cursor: usize,
    pub scroll: UniformListScrollHandle,
    pub file_scroll: UniformListScrollHandle,
    pub tab: Tab,
    pub review: Option<Review>,
    pub browsing: bool,
    pub busy: bool,
    pub error: String,
    pub viewed: HashSet<usize>,
    pub thread: Option<usize>,
    loaded: bool,
    generation: u64,
    sources: VecDeque<(usize, Source)>,
    pub(super) target: Option<Target>,
}
pub(super) enum Target {
    Last,
    Line(bool, usize),
}

impl Pulls {
    pub(super) fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let search = cx.new(|cx| InputState::new(w, cx).placeholder("Title, author or #number"));
        cx.subscribe(&search, |v, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                v.vcs.pulls.cursor = 0;
                v.vcs.pulls.scroll = Default::default();
                cx.notify()
            }
        })
        .detach();
        Self {
            search,
            scope: Scope::All,
            rows: vec![],
            limit: 100,
            cursor: 0,
            scroll: Default::default(),
            file_scroll: Default::default(),
            tab: Tab::Files,
            review: None,
            browsing: true,
            busy: false,
            error: String::new(),
            viewed: Default::default(),
            thread: None,
            loaded: false,
            generation: 0,
            sources: Default::default(),
            target: None,
        }
    }

    pub fn matching(&self, cx: &App) -> Vec<usize> {
        let q = self.search.read(cx).value().trim().to_lowercase();
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                q.is_empty()
                    || format!(
                        "#{} {} {} {}",
                        r.number,
                        r.title,
                        r.author.as_ref().map_or("", |a| &a.login),
                        r.head_ref_name
                    )
                    .to_lowercase()
                    .contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }
    fn begin(&mut self) -> u64 {
        self.generation += 1;
        self.busy = true;
        self.error.clear();
        self.generation
    }
}

impl Ide {
    pub(in crate::app) fn open_pulls(&mut self, w: &mut Window, cx: &mut Cx) {
        if !self.vcs.pulls.loaded && !self.vcs.pulls.busy {
            self.list_pulls(cx)
        }
        if self.vcs.pulls.browsing {
            w.focus(&self.vcs.pulls.search.focus_handle(cx))
        } else {
            w.focus(&self.sidebar_focus)
        }
    }
    fn list_pulls(&mut self, cx: &mut Cx) {
        let p = &mut self.vcs.pulls;
        let id = (self.load_id, p.begin());
        let (scope, limit, root) = (p.scope, p.limit, self.root.clone());
        let task = cx
            .background_executor()
            .spawn(async move { api::list(&root, scope, limit) });
        cx.spawn(async move |weak, cx| {
            let rows = task.await;
            let _ = weak.update(cx, |v, cx| {
                let p = &mut v.vcs.pulls;
                if id != (v.load_id, p.generation) {
                    return;
                }
                p.busy = false;
                match rows {
                    Ok(rows) => {
                        p.loaded = true;
                        p.rows = rows;
                        p.cursor = p.cursor.min(p.matching(cx).len().saturating_sub(1))
                    }
                    Err(e) => p.error = e.to_string(),
                }
                cx.notify()
            });
        })
        .detach()
    }
    fn load_pull(&mut self, pull: Pull, w: &mut Window, cx: &mut Cx) {
        let p = &mut self.vcs.pulls;
        let id = (self.load_id, p.begin());
        let root = self.root.clone();
        let same = p.review.as_ref().is_some_and(|r| r.pull.url == pull.url);
        if !same {
            p.review = None;
            p.viewed.clear();
            p.tab = Tab::Files;
            p.file_scroll = Default::default();
        }
        let path = same.then(|| self.vcs.diff.path.clone());
        p.browsing = false;
        p.thread = None;
        self.visit(Page::Review, cx);
        self.focus_page(w, cx);
        self.vcs.diff_id += 1;
        let diff_id = self.vcs.diff_id;
        self.vcs.revision = None;
        self.vcs.diff = Arc::new(Diff {
            message: format!("Loading #{}…", pull.number),
            ..Default::default()
        });
        let task = cx
            .background_executor()
            .spawn(async move { api::load(&root, pull) });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                let p = &mut v.vcs.pulls;
                if id != (v.load_id, p.generation) {
                    return;
                }
                p.busy = false;
                let active = diff_id == v.vcs.diff_id;
                match result {
                    Ok(review) => {
                        if !p.review.as_ref().is_some_and(|r| {
                            r.pull.head_ref_oid == review.pull.head_ref_oid && r.base == review.base
                        }) {
                            p.sources.clear();
                            p.viewed.clear();
                        }
                        let i = review
                            .files
                            .iter()
                            .position(|f| Some(&f.filename) == path.as_ref())
                            .unwrap_or_default();
                        let empty = review.files.is_empty();
                        p.review = Some(review);
                        if active {
                            if empty {
                                v.vcs.diff = Arc::new(Diff {
                                    message: "No changed files".into(),
                                    ..Default::default()
                                })
                            } else {
                                v.pull_file(i, None, cx)
                            }
                        }
                    }
                    Err(e) => {
                        p.error = e.to_string();
                        p.browsing = p.review.is_none();
                        if active {
                            v.vcs.diff = Arc::new(Diff {
                                message: "Could not load pull request".into(),
                                ..Default::default()
                            })
                        }
                    }
                }
                cx.notify()
            });
        })
        .detach()
    }
}
