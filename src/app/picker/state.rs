use super::*;
pub(in crate::app) struct PickerState {
    pub(in crate::app) branches: ui::branches::BranchMenu,
    pub(in crate::app) mode: Option<Picker>,
    pub(in crate::app) anchor: Option<Point<Pixels>>,
    pub(in crate::app) filter: Field,
    pub(in crate::app) selected: usize,
    pub(in crate::app) results_scroll: UniformListScrollHandle,
    pub(in crate::app) cached: std::cell::OnceCell<Rc<Vec<Choice>>>,
    pub(in crate::app) hits: Vec<(PathBuf, usize, String)>,
    pub(in crate::app) searching: bool,
    pub(in crate::app) search_id: u64,
}
impl PickerState {
    pub(in crate::app) fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let filter = cx.new(|cx| InputState::new(w, cx));
        cx.subscribe_in(&filter, w, |v, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                v.picker.selected = 0;
                v.picker.cached.take();
                v.picker.branches.invalidate();
                v.picker.branches.reset();
                v.picker
                    .results_scroll
                    .scroll_to_item(0, ScrollStrategy::Top);
                if v.picker.mode == Some(Picker::Text) {
                    v.search(cx)
                }
                cx.notify()
            }
        })
        .detach();
        Self {
            branches: Default::default(),
            mode: None,
            anchor: None,
            filter,
            selected: 0,
            results_scroll: UniformListScrollHandle::new(),
            cached: Default::default(),
            hits: vec![],
            searching: false,
            search_id: 0,
        }
    }
}
