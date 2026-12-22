use super::*;
impl Vcs {
    pub fn row_count(&self) -> usize {
        match (self.unified, self.expanded) {
            (true, true) => self.diff.unified.len(),
            (true, false) => self.diff.compact_unified.len(),
            (false, true) => self.diff.rows.len(),
            (false, false) => self.diff.compact.len(),
        }
    }

    fn hunk_index(&self) -> Option<usize> {
        let hunks = if self.unified {
            &self.diff.unified_hunks
        } else {
            &self.diff.hunks
        };
        hunks.get(self.hunk).map(|&row| {
            let view = if self.unified {
                &self.diff.compact_unified
            } else {
                &self.diff.compact
            };
            if self.expanded {
                row
            } else {
                view.partition_point(|(i, _)| *i < row)
            }
        })
    }
    pub fn pan_horizontal(&mut self, dx: f32) {
        self.x = (self.x + dx).clamp(0., self.horizontal_limit);
    }
    pub fn pan_review(&mut self, key: &str) {
        if let Some(list) = &self.wrapped {
            let page = (list.viewport_bounds().size.height - px(22.)).max(px(22.));
            match key {
                "up" => list.scroll_by(px(-22.)),
                "down" => list.scroll_by(px(22.)),
                "pageup" => list.scroll_by(-page),
                "pagedown" => list.scroll_by(page),
                "home" => list.scroll_to(ListOffset::default()),
                "end" => list.scroll_to(ListOffset {
                    item_ix: list.item_count(),
                    offset_in_item: px(0.),
                }),
                _ => {}
            }
            return;
        }
        let handle = self.scroll.0.borrow().base_handle.clone();
        let mut offset = handle.offset();
        let page = (handle.bounds().size.height - px(22.)).max(px(22.));
        match key {
            "up" => offset.y += px(22.),
            "down" => offset.y -= px(22.),
            "pageup" => offset.y += page,
            "pagedown" => offset.y -= page,
            "home" => offset.y = px(0.),
            "end" => offset.y = -handle.max_offset().height,
            "left" => return self.pan_horizontal(-32.),
            "right" => return self.pan_horizontal(32.),
            _ => return,
        }
        handle.set_offset(offset);
    }
    pub(super) fn scroll_hunk(&mut self) {
        // Wait for the new layout and folded row count before resolving the target.
        self.reveal_hunk = true;
    }

    pub fn fit_review(&mut self, height: f32, width: f32, prefs: preferences::Behavior) {
        let compact = width < prefs.unified_width.into();
        if !self.manual_layout && compact != self.unified {
            self.unified = compact;
            self.x = 0.;
            self.scroll_hunk();
        }
        let jump = std::mem::take(&mut self.reveal_hunk);
        let viewport = height - 42. - 33. - 2.;
        let handle = self.scroll.0.borrow().base_handle.clone();
        let hunk = self.hunk_index();
        if prefs.wrap_diff {
            self.horizontal_limit = 0.;
            self.x = 0.;
            let count = self.row_count();
            let list = self.wrapped.get_or_insert_with(|| {
                let list = ListState::new(count, ListAlignment::Top, px(2000.));
                let item_ix = (-f32::from(handle.offset().y) / 22.) as usize;
                list.scroll_to(ListOffset {
                    item_ix,
                    offset_in_item: px(0.),
                });
                list
            });
            if count != list.item_count() {
                let top = list.logical_scroll_top();
                list.reset(count);
                list.scroll_to(top);
            }
            if let Some(item_ix) = hunk {
                let bounds = list.viewport_bounds();
                let clipped = list.bounds_for_item(item_ix).is_some_and(|b| {
                    b.top() < bounds.bottom() && b.top() >= bounds.top() + px(viewport)
                });
                if jump || clipped {
                    list.scroll_to(ListOffset {
                        item_ix,
                        offset_in_item: px(0.),
                    });
                }
            }
            return;
        }
        if let Some(list) = self.wrapped.take() {
            self.scroll
                .scroll_to_item_strict(list.logical_scroll_top().item_ix, ScrollStrategy::Top);
        }
        let usable = if self.unified {
            width - 60.
        } else {
            width / 2. - 50.
        };
        self.horizontal_limit = (self.diff.max_width as f32 * 8. - usable).max(0.);
        self.x = self.x.min(self.horizontal_limit);
        let Some(index) = hunk else { return };
        // Keep a visible change in sight when a bottom panel opens.
        let bottom = (index + 1) as f32 * 22. + f32::from(handle.offset().y);
        let previous = f32::from(handle.bounds().size.height);
        if jump || (previous > viewport + 0.5 && bottom > viewport && bottom <= previous + 0.5) {
            self.scroll
                .scroll_to_item_strict(index, ScrollStrategy::Center);
        }
    }
}
