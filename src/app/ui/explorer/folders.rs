use super::*;

// Keep keyboard navigation on the new tree while the old descendants disappear.
pub(crate) struct FolderMotion {
    folder: Option<PathBuf>,
    pub(super) outgoing: Option<Vec<TreeEntry>>,
    count: usize,
    start: Instant,
    from: f32,
}

impl FolderMotion {
    const DURATION: f32 = 0.15;

    pub(super) fn fraction(&self, now: Instant) -> f32 {
        let t = (now.duration_since(self.start).as_secs_f32() / Self::DURATION).min(1.);
        let to = if self.outgoing.is_some() { 0. } else { 1. };
        self.from + (to - self.from) * (t * t * (3. - 2. * t))
    }

    pub(super) fn affects(&self, path: &Path, depth: usize) -> bool {
        self.folder
            .as_ref()
            .map_or(depth > 1, |p| path != p && path.starts_with(p))
    }

    pub(super) fn rotating(&self, path: &Path, depth: usize, next: Option<&TreeEntry>) -> bool {
        self.folder.as_ref().map_or_else(
            || depth == 1 && next.is_some_and(|entry| entry.1 > depth),
            |p| path == p,
        )
    }

    pub(super) fn visible(&self, index: usize, fraction: f32) -> f32 {
        if self.folder.is_none() {
            return fraction;
        }
        (self.count as f32 * fraction - index as f32).clamp(0., 1.)
    }
}

impl Ide {
    pub(crate) fn refresh_folders(&mut self, folder: Option<PathBuf>, opening: bool, cx: &Cx) {
        self.files.refresh = None;
        let next = project::tree(&self.root, &self.files.dirs);
        let old = std::mem::replace(&mut self.files.entries, next);
        let previous = self.files.motion.take();
        if cx.global::<Preferences>().reduce_motion {
            return;
        }
        let start = Instant::now();
        let from = previous
            .filter(|m| m.folder == folder && m.outgoing.is_some() == opening)
            .map_or(if opening { 0. } else { 1. }, |m| m.fraction(start));
        self.files.motion = Some(FolderMotion {
            folder,
            count: old.len().abs_diff(self.files.entries.len()),
            outgoing: (!opening).then_some(old),
            start,
            from,
        });
    }

    pub(in crate::app::ui) fn tick_folders(&mut self, w: &Window, cx: &Cx) {
        if let Some(m) = &self.files.motion {
            if m.start.elapsed().as_secs_f32() >= FolderMotion::DURATION
                || self.panel != Panel::Files
                || cx.global::<Preferences>().reduce_motion
            {
                self.files.motion = None;
            } else {
                w.request_animation_frame();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, FolderMotion, Instant, Path};
    #[test]
    fn reveal_only_descendants_and_reverse_in_place() {
        let start = Instant::now();
        let mut motion = FolderMotion {
            folder: Some("src".into()),
            outgoing: None,
            count: 3,
            start,
            from: 0.,
        };
        assert!(!motion.affects(Path::new("src"), 1));
        assert!(!motion.affects(Path::new("src-old/lib.rs"), 2));
        assert!(motion.affects(Path::new("src/lib.rs"), 2));
        let mid = start + Duration::from_millis(75);
        let half = motion.fraction(mid);
        assert_eq!(motion.visible(0, half), 1.);
        assert_eq!(motion.visible(1, half), 0.5);
        assert_eq!(motion.visible(2, half), 0.);
        motion.outgoing = Some(vec![]);
        motion.start = mid;
        motion.from = half;
        assert_eq!(motion.fraction(mid), half);
        assert_eq!(motion.fraction(mid + Duration::from_millis(150)), 0.);
    }
}
