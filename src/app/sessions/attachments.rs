use super::*;
use anyhow::{Result, ensure};
use std::io::Write;
use tempfile::TempPath;

#[derive(Default)]
pub(in crate::app) struct Attachments {
    pub(in crate::app) files: Vec<Attachment>,
    pub(in crate::app) preparing: usize,
    // Claude may read an image long after the terminal accepts the prompt.
    sent: Vec<TempPath>,
}

pub(in crate::app) struct Attachment {
    pub(in crate::app) path: PathBuf,
    pub(in crate::app) line: Option<u32>,
    temporary: Option<TempPath>,
}

impl Attachment {
    fn reference(&self, root: &Path) -> Result<String> {
        ensure!(self.path.is_file(), "Cannot find {}", self.path.display());
        let path = self.path.strip_prefix(root).unwrap_or(&self.path);
        let path = path
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("Invalid filename"))?;
        ensure!(
            !path.contains('"') && !path.contains(char::is_control),
            "Claude cannot reference this filename. Rename it and try again."
        );
        let mut reference = if path.contains(char::is_whitespace) {
            format!("@\"{path}\"")
        } else {
            format!("@{path}")
        };
        if let Some(line) = self.line {
            reference.push_str(&format!(" (line {line})"));
        }
        Ok(reference)
    }

    fn image(image: Image) -> Result<Self> {
        let suffix = match image.format {
            ImageFormat::Jpeg => ".jpg",
            ImageFormat::Gif => ".gif",
            ImageFormat::Webp => ".webp",
            ImageFormat::Svg => ".svg",
            _ => ".png",
        };
        let mut file = tempfile::Builder::new()
            .prefix("Relay-")
            .suffix(suffix)
            .tempfile()?;
        if matches!(image.format, ImageFormat::Tiff | ImageFormat::Bmp) {
            image::load_from_memory(&image.bytes)?.write_to(&mut file, image::ImageFormat::Png)?;
        } else {
            file.write_all(&image.bytes)?;
        }
        let temporary = file.into_temp_path();
        Ok(Self {
            path: temporary.to_path_buf(),
            line: None,
            temporary: Some(temporary),
        })
    }
}

impl Attachments {
    pub(super) fn prompt(&self, root: &Path, text: &str) -> Result<String> {
        ensure!(
            self.preparing == 0,
            "Wait for the image to finish attaching"
        );
        let mut prompt = text.to_owned();
        for file in &self.files {
            if !prompt.is_empty() {
                prompt.push('\n');
            }
            prompt.push_str(&file.reference(root)?);
        }
        Ok(prompt)
    }

    pub(super) fn submitted(&mut self) {
        self.sent
            .extend(self.files.drain(..).filter_map(|file| file.temporary));
    }
}

impl Ide {
    fn attachments(&mut self, input: &Field) -> Option<&mut Attachments> {
        self.sessions
            .chats
            .iter_mut()
            .filter_map(|c| c.composer.as_mut())
            .find(|d| d.input == *input)
            .map(|d| &mut d.attachments)
    }

    pub(in crate::app) fn attach_files(
        &mut self,
        input: &Field,
        paths: &[PathBuf],
        line: Option<u32>,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        let Some(files) = self.attachments(input) else {
            return;
        };
        let mut invalid = false;
        for path in paths {
            if !path.is_file() {
                invalid = true;
                continue;
            }
            if !files
                .files
                .iter()
                .any(|f| f.path == *path && f.line == line)
            {
                files.files.push(Attachment {
                    path: path.clone(),
                    line,
                    temporary: None,
                });
            }
        }
        if invalid {
            self.status = "Choose readable files to attach".into();
        }
        if self
            .visible_chat()
            .is_some_and(|id| self.session_focus(id, cx) == Some(input.focus_handle(cx)))
        {
            w.focus(&input.focus_handle(cx));
        }
        cx.notify();
    }

    pub(in crate::app) fn remove_attachment(
        &mut self,
        input: &Field,
        index: usize,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        if let Some(files) = self.attachments(input)
            && index < files.files.len()
        {
            files.files.remove(index);
            w.focus(&input.focus_handle(cx));
            cx.notify();
        }
    }

    pub(in crate::app) fn choose_attachments(&self, input: Field, w: &mut Window, cx: &mut Cx) {
        let choice = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Attach".into()),
        });
        cx.spawn_in(w, async move |weak, cx| {
            let selection = choice.await;
            let _ = weak.update_in(cx, |v, w, cx| match selection {
                Ok(Ok(Some(paths))) => v.attach_files(&input, &paths, None, w, cx),
                Ok(Err(err)) => {
                    v.status = err.to_string();
                    cx.notify();
                }
                _ => {}
            });
        })
        .detach();
    }

    pub(in crate::app) fn paste_attachment(
        &mut self,
        input: Field,
        w: &mut Window,
        cx: &mut Cx,
    ) -> bool {
        let paths = copied_paths();
        if !paths.is_empty() {
            self.attach_files(&input, &paths, None, w, cx);
            return true;
        }
        let Some(ClipboardEntry::Image(image)) = cx
            .read_from_clipboard()
            .and_then(|item| item.into_entries().next())
        else {
            return false;
        };
        let Some(files) = self.attachments(&input) else {
            return false;
        };
        files.preparing += 1;
        cx.notify();
        let task = cx
            .background_executor()
            .spawn(async move { Attachment::image(image) });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                let Some(files) = v.attachments(&input) else {
                    return;
                };
                files.preparing -= 1;
                match result {
                    Ok(file) => files.files.push(file),
                    Err(e) => v.status = format!("Cannot attach clipboard image · {e}"),
                }
                cx.notify();
            });
        })
        .detach();
        true
    }
}

fn copied_paths() -> Vec<PathBuf> {
    #[cfg(all(target_os = "macos", not(test)))]
    {
        unsafe extern "C" {
            fn relay_copied_files(
                data: *mut std::ffi::c_void,
                add: extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char),
            );
        }
        extern "C" fn append(data: *mut std::ffi::c_void, path: *const std::ffi::c_char) {
            use std::os::unix::ffi::OsStrExt;
            // AppKit calls back synchronously while both arguments are live.
            unsafe {
                (*data.cast::<Vec<PathBuf>>()).push(PathBuf::from(std::ffi::OsStr::from_bytes(
                    std::ffi::CStr::from_ptr(path).to_bytes(),
                )));
            }
        }
        let mut paths = Vec::new();
        unsafe {
            relay_copied_files(std::ptr::from_mut(&mut paths).cast(), append);
        }
        paths
    }
    #[cfg(any(not(target_os = "macos"), test))]
    Vec::new()
}
