use super::*;
use picture::Picture;

pub(in crate::app) enum Preview {
    Markdown(Entity<ui::markdown::Markdown>),
    Svg(Entity<Picture>),
    Image(Entity<Picture>, Option<SystemTime>),
}

impl Editor {
    pub(in crate::app) fn raw_buffer(&self, path: &Path) -> Option<&Buffer> {
        if self.preview.is_some() {
            return None;
        }
        self.buffers.get(path)
    }

    pub(in crate::app) fn open_file(&mut self, path: &Path, jump: bool, cx: &mut App) {
        let prefs = &cx.global::<Preferences>().behavior;
        let raw = jump
            || match PreviewKind::for_path(path) {
                Some(PreviewKind::Markdown) => !prefs.markdown_preview,
                Some(PreviewKind::Svg) => !prefs.svg_preview,
                _ => false,
            };
        self.show_file(path, raw, cx)
    }

    fn show_file(&mut self, path: &Path, raw: bool, cx: &mut App) {
        self.preview = match PreviewKind::for_path(path) {
            Some(PreviewKind::Image) => {
                let modified = stamp(path);
                let path = path.to_owned();
                let picture = Picture::load(move || picture::raster(&path), cx);
                Some(Preview::Image(picture, modified))
            }
            Some(kind) if !raw => {
                let raw = self.buffers[path].input.clone();
                Some(if kind == PreviewKind::Svg {
                    let text = raw.read(cx).value();
                    Preview::Svg(Picture::load(move || picture::svg(&text), cx))
                } else {
                    Preview::Markdown(ui::markdown::Markdown::new(raw, cx))
                })
            }
            _ => None,
        };
    }
}

impl Ide {
    pub(in crate::app) fn toggle_preview(&mut self, w: &mut Window, cx: &mut Cx) {
        if let Page::File(path) = &self.page
            && PreviewKind::for_path(path).is_some_and(PreviewKind::editable)
        {
            self.editor
                .show_file(path, self.editor.preview.is_some(), cx);
            self.focus_page(w, cx);
        }
    }

    pub(in crate::app) fn show_raw(&mut self, w: &mut Window, cx: &mut Cx) {
        if self.editor.preview.is_some() {
            self.toggle_preview(w, cx);
        }
    }

    pub(super) fn refresh_preview(&mut self, changed: Option<&Path>, cx: &mut Cx) {
        let Page::File(path) = &self.page else { return };
        let refresh = match &self.editor.preview {
            Some(Preview::Image(_, modified)) => *modified != stamp(path),
            Some(_) => changed == Some(path),
            None => false,
        };
        if refresh {
            self.editor.show_file(path, false, cx);
            cx.notify();
        }
    }
}
