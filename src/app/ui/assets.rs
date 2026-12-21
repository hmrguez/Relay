use super::*;
use std::borrow::Cow;

pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if let Some(svg) = felt(path)
            .or_else(|| file_icons::asset(path))
            .or_else(|| file_icons::folders::asset(path))
        {
            return Ok(Some(Cow::Borrowed(svg)));
        }
        gpui_component_assets::Assets.load(path)
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        gpui_component_assets::Assets.list(path)
    }
}

// Felt. Hand-drawn on a 24-unit grid for 15pt controls. The optional second
// path is solid ink for small dots and playback symbols. GPUI tints the mask.
macro_rules! controls {
    ($($name:literal $line:literal $(, $ink:literal)?;)*) => {
        pub(super) fn control_path(name: &str) -> &'static str {
            match name {
                $($name => concat!("icons/", $name, ".svg"),)*
                _ => {
                    debug_assert!(false, "unregistered Relay control {name}");
                    "icons/ellipsis.svg"
                }
            }
        }
        fn felt(path: &str) -> Option<&'static [u8]> {
            match path {
                $(concat!("icons/", $name, ".svg") => Some(concat!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path fill="none" stroke="black" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" d=""#,
                    $line, r#""/>"#, $(r#"<path d=""#, $ink, r#""/>"#,)?
                    "</svg>"
                ).as_bytes()),)*
                _ => None,
            }
        }
        #[cfg(test)]
        const CONTROLS: &[&str] = &[$(concat!("icons/", $name, ".svg"),)*];
    }
}
controls! {
    // Workspace and navigation
    "agents" "M6 17c-3-.6-4-2.8-4-6.7C2 4.7 4.3 3 12 3s10 1.6 10 7.4c0 5.2-1.6 7.4-8.6 7.3L7.1 21q-1 .4-1-.8ZM7.4 9.9q1.6-2 3.1 0m3.3 0q1.6-2 3.1 0";
    "folder" "M2 10c0-5.8.6-6.5 5.2-6.5 4.2 0 3.1 3.1 6.7 3.1C21 6.5 22 7 22 13.2c0 6.8-.5 7.2-10.2 7.2C2 20.4 2 20 2 10Z";
    "folder-open" "M2.2 16.9 2 7.4q0-4 3.8-4h2c3.4 0 2.5 3.2 6 3.2h3q2.8 0 3 2.9M2.4 16.5l1.7-4.1q1.1-2.7 4.3-2.7l11-.1q3.7 0 2.5 3.5l-1.7 4.6q-1 2.7-4.5 2.7H5.4q-4.2 0-3-3.9Z";
    "compose" "M11 3.6C3.6 3.4 3 4.3 3 12c0 8.3.8 8.9 9 8.9 7.5 0 8.6-.7 8.5-7.5M9 15.3l.7-3.6 8-8.6c2.4-2.3 5.5.8 3.4 3.3l-8.5 8.1Z";
    "square-terminal" "M2 12.2c-.2-7.5.6-8.5 8.3-8.6 10.1-.2 11.5.2 11.6 6.8.2 8.2-.3 9.8-7.5 9.9C3 20.5 2.1 20.6 2 12.2Zm4.8-3.2 2.9 2.6q.5.5-.1 1L6.9 15m5.9.4 4.2-.1";
    "split" "M2 12c0-7.6.7-8.1 10-8.1s10 .7 10 8.1-.8 8.1-10 8.1S2 19.5 2 12ZM12 4q-.3 7 0 16";
    "unified" "M3 12c0-8 .5-9 9-9s9 1 9 9-.7 9-9 9-9-.8-9-9Zm4.3-3.8h9.5m-9.5 4 9.3-.1m-9.3 4h5";
    "restore-pane" "M9 3.5V8q0 1-1 1H3.5M15 3.5V8q0 1 1 1h4.5M3.5 15H8q1 0 1 1v4.5M20.5 15H16q-1 0-1 1v4.5";
    "maximize" "M9 3.5H6q-2.5 0-2.5 2.5v3M15 3.5h3q2.5 0 2.5 2.5v3M3.5 15v3q0 2.5 2.5 2.5h3M20.5 15v3q0 2.5-2.5 2.5h-3";
    "panel-left-close" "M2 12c0-7.6.7-8.1 10-8.1s10 .7 10 8.1-.8 8.1-10 8.1S2 19.5 2 12ZM8 4v16m8.6-11.2-3.2 3.3 3.2 3.1";
    "panel-right-close" "M2 12c0-7.6.7-8.1 10-8.1s10 .7 10 8.1-.8 8.1-10 8.1S2 19.5 2 12ZM16 4v16M7.4 8.8l3.2 3.3-3.2 3.1";
    "layout-dashboard" "M3 7q0-4 3.8-4t3.7 4v3q0 3.3-3.7 3.3T3 10ZM14.5 6q0-3 3.3-3T21 6q0 3-3.3 3t-3.2-3ZM3 19q0-2.4 3.7-2.4t3.7 2.4q0 2.3-3.7 2.3T3 19Zm11.5-3.5q0-3.2 3.3-3.2t3.3 3.2v2.3q0 3.4-3.3 3.4t-3.3-3.4Z";
    "search" "M3.1 10.2c-.2-9.7 14.5-10.1 14.9-.4.4 10.3-14.7 10.5-14.9.4Zm12.7 5.4 5.5 5.6";
    "history" "M2.7 12c-.1-12.4 18.5-12.6 18.6-.2.2 12.6-18.5 12.8-18.6.2Zm9.4-5.1-.1 5.4 3.5 2.1";
    "target" "M4 12C3.7 1.6 19.9 1.2 20 12S4.2 22.6 4 12Zm8-10.5v4m0 13v4M1.5 12h4m13 0h4","M10 12a2 2 0 1 0 4 0 2 2 0 1 0-4 0";
    "settings" "M9.3 3.3Q12 .6 14.8 3.2q3.7-.4 4.6 3.3 3.4 1.7 2 5.5 1.4 3.9-2 5.5-1 3.7-4.7 3.2-2.8 2.9-5.6 0-3.7.4-4.5-3.3-3.5-1.9-2-5.5-1.3-4 2.1-5.4.9-3.6 4.6-3.2ZM8.1 12c0-5.3 7.8-5.4 7.8 0s-7.8 5.3-7.8 0Z";
    "settings-2" "M2.5 7.3H12m6-.1h3.5M2.5 17H6m6 0h9.5M12 7c0-4 6-4 6 0s-6 4-6 0ZM6 17c0-4 6-4 6 0s-6 4-6 0Z";
    "palette" "M2.6 12.3C2.4 6.8 7 2.2 13.2 2.6c9.9.6 11.3 12.3 3.9 12-4-.3-4.4 1.2-3 3.8 2.7 5.4-11.4 3.8-11.5-6.1Z","M6 11a1.5 1.5 0 1 0 3 0 1.5 1.5 0 1 0-3 0m4-3.4a1.5 1.5 0 1 0 3 0 1.5 1.5 0 1 0-3 0m5.2 1.3a1.5 1.5 0 1 0 3 0 1.5 1.5 0 1 0-3 0";
    "keyboard" "M1.8 12q0-7.1 4.6-7.1h11.2q4.6 0 4.6 7.1t-4.6 7.1H6.4q-4.6 0-4.6-7.1Zm4.4-3h.1m3.7 0h.1m3.8 0h.1m3.6 0h.1M6.2 12h.1m3.7 0h.1m3.8 0h.1m3.6 0h.1m-9 3.5h6.6";
    "codex" "M3.7 7.2Q4.5 3.5 8 4q3.6-3.7 7.7-.4 4-.1 4.6 3.7 3.8 3.8.2 8.1.1 3.9-4.1 4.5-4.2 3.5-8.4 0-3.8-.5-4.3-4.1-3.7-4.1 0-8.6Zm4 4q1.5-2.1 3.1 0m2.8 0q1.6-2.1 3.1 0";
    "claude" "M11 2.4 13 21.6M4 6l16 12M2 13l20-2M6 20 18 4M7.5 3.5l9 17M3 16.8l18-9.6m-18 .9 18 7.8M9 21l6-18";
    "user" "M8.2 7.1c0-5.3 7.6-5.3 7.6 0s-7.6 5.1-7.6 0ZM4 20.2c.2-8.5 16-8.5 16 0";
    "star" "M10.7 3.7q1.3-2.7 2.7 0l2 4.3 4.9.6q3 .4.8 2.5l-3.6 3.5.8 5q.4 2.7-2.1 1.3L12 18.5 7.6 21q-2.5 1.3-2-1.4l.8-5-3.5-3.5Q.7 9 3.6 8.6L8.7 8Z";
    "attach" "M8.7 12.4 16 5c4.2-4.3 9 1.2 5.2 5.1l-9.7 9.7C5.7 25.3-2 17.4 3.6 11.7L13 2.3M8.6 12.4c-2.1 2.3.5 4.7 2.7 2.5l6.1-6.2";
    "eye" "M2 12c4.4-9.2 15.4-9.5 20 0-4.9 9.1-15.5 9.3-20 0Zm6.7 0a3.3 3.3 0 1 0 6.6 0 3.3 3.3 0 1 0-6.6 0";
    "save" "M3 8q0-5 5-5h6q1.4 0 2.5 1L20 7.5q1 1 1 2.6V16q0 5-5 5H8q-5 0-5-5ZM8 3v5h7V3.5M7.5 21v-5q0-2 2-2h5q2 0 2 2v5";
    "power" "M12 2.3v9.2M6.4 5.8c-6.8 5.2-3.1 15.6 5.6 15.6S24.2 11 17.6 5.8";
    "play" "M6 6c0-2.9 1.3-3.3 3.8-1.8l9.1 5.9q2.9 1.9 0 3.8l-9.2 5.9C7.2 21.3 6 20.8 6 18Z";
    "stop" "M4.6 12c0-6.7.6-7.3 7.4-7.3s7.4.7 7.4 7.3-.7 7.4-7.4 7.4-7.4-.8-7.4-7.4Z","M4.6 12c0-6.7.6-7.3 7.4-7.3s7.4.7 7.4 7.3-.7 7.4-7.4 7.4-7.4-.8-7.4-7.4Z";
    "spinner" "M12 2.8A9.2 9.2 0 1 1 2.8 12";
    "refresh" "M3 10a9 9 0 0 1 17-2m.4-4.8L20.2 9l-5.6-.3M21 14a9 9 0 0 1-17 2m-.4 4.8.2-5.8 5.6.3";

    // Source control
    "branch" "M6.3 7.7q-.4 3.8 0 8.6M6.2 15.9c1.3-5.7 11.6-.9 11.6-8M6 2.4c3.9-.3 4.1 5.2.4 5.4-3.7.2-4.1-5.1-.4-5.4ZM17.7 2.7c3.7-.3 4 5.1.1 5.2-3.5.1-3.7-4.9-.1-5.2ZM6 16.3c3.7-.4 4.2 5 .4 5.3-3.7.3-4.3-4.9-.4-5.3Z";
    "git-log" "M2.4 5.9q-.2 1.6.1 4.1 2.3.2 4.3-.1M2.7 9.6C5.1.4 17.4 0 20.6 8.3c3.8 10-9.2 18.5-16.2 9M12 7.4l-.1 4.1q0 .7.7 1.1l3 1.9";
    "commit" "M1.8 12h5.5m9.4 0h5.5M7.3 12c-.2-6.2 9.4-6.4 9.4 0s-9.3 6.3-9.4 0Z";
    "review" "M3 12c0-8.2.9-9.3 9-9.3s9 .9 9 9.3-.9 9.3-9 9.3S3 20.4 3 12Zm4.7-3.5h8.5M8 15.8h8.1M12 12.5v5.6";
    "tag" "M3.3 11.4 11 3.7q1.1-1 3.3-1h4q3.1 0 3.1 3.3v4q0 2.1-1.2 3.3l-7.6 7.4q-1.9 1.9-4-.1l-5.4-5.4q-1.8-1.9.1-3.8Z","M14.4 7.9a1.8 1.8 0 1 0 3.6 0 1.8 1.8 0 1 0-3.6 0";
    "globe" "M2.5 12C2.5-.6 21.5-.8 21.5 12s-19 12.6-19 0ZM12 2.5c-5.4 4.3-5.3 14.7 0 19 5.3-4.4 5.4-14.6 0-19ZM2.6 12h18.8";
    "new-branch" "M6 3v13m0 0c0-6 10-1.2 11-5M3.3 18.6a2.7 2.7 0 1 0 5.4 0 2.7 2.7 0 1 0-5.4 0M17 2v6m-3-3h6";
    "merge" "M12 21v-5c0-7-8-4-8-12m8 12c0-7 8-4 8-12M8 7l4-4 4 4M12 3v10";
    "rebase" "M5.5 3v13m-2.7 2.6a2.7 2.7 0 1 0 5.4 0 2.7 2.7 0 1 0-5.4 0M17 20v-9q0-4-4-4H9m3.4-3.8L8.7 7l3.7 3.6";
    "compare" "M3 8h17l-4.6-4.6M21 16H4l4.6 4.6";
    "push" "M12 21V7m-5.2 5 5.2-5.3 5.3 5.3M4 3h16";
    "pull" "M12 3v14m-5.2-5 5.2 5.3 5.3-5.3M4 21h16";
    "fetch" "M6 17c-5-.2-5.5-7.5-.6-8.9C7.2.8 18 2 18.7 8.3c4.9 1.5 4 8.4-.7 8.7M12 11v10m-3.6-3.6L12 21l3.6-3.6";
    "filter-clear" "M11 20v-6L3 5.5Q1.8 3.7 4 3.7h16q2 0 .7 1.8L15 12m1 3.5 5.4 5.3m0-5.3L16 21";
    "stash" "M2.6 12h18.8v5q0 4-4 4H6.6q-4 0-4-4ZM12 2v7M8.5 6 12 9.3 15.5 6M10 16.2h4";
    "unstash" "M2.6 12h18.8v5q0 4-4 4H6.6q-4 0-4-4ZM12 9V2M8.5 5.5 12 2l3.5 3.5M10 16.2h4";
    "fold-lines" "M6 3.6 12 9l6-5.4M6 20.4l6-5.5 6 5.5";
    "unfold-lines" "M6 9.3 12 4l6 5.3M6 14.7l6 5.3 6-5.3";
    "chevrons-up-down" "M7 3h10M7 21h10M7.5 6.5 12 10l4.5-3.5m-9 11L12 14l4.5 3.5";

    // Data and documents
    "db" "M4 6c0-4.8 16-4.8 16 0S4 10.8 4 6Zm0 0v12c0 4.8 16 4.8 16 0V6M4 12c0 4.6 16 4.6 16 0";
    "frame" "M2.6 9q0-5 4.7-5h9.4q4.7 0 4.7 5v6q0 5-4.7 5H7.3q-4.7 0-4.7-5Zm0 .5h18.8M9 10v10m-6.4-5.2h18.8";
    "inbox" "M2.1 13 5 5.4Q5.6 4 8 4h8q2.4 0 3 1.4l2.9 7.6v3q0 4.3-4.6 4.3H6.7q-4.6 0-4.6-4.3ZM2.2 13h5.5c1.3 4.2 7.3 4.2 8.6 0h5.5";
    "bucket" "M3 6c0-4.5 18-4.5 18 0S3 10.5 3 6Zm0 0 2.4 12c.7 4.1 12.4 4.1 13.2 0L21 6M7 9c0 8.4 10 8.4 10 0";
    "inspector" "M2.5 12q0-8 4-8h11q4 0 4 8t-4 8h-11q-4 0-4-8ZM9 4v16m6-16v16";
    "file" "M4 8q0-5.5 5-5.5h4.5L20 9v7q0 5.5-5 5.5H9q-5 0-5-5.5Zm9.5-5v3q0 3 3 3h3";
    "new-file" "M19.5 10V8l-5.4-5.5H9Q4 2.5 4 8v8q0 5.5 5 5.5h2.5M14 3v3q0 2.5 2.5 2.5h3M17.5 13v8m-4-4h8";
    "book-open" "M12 6C9 3.4 5.3 3.7 2 4.9v14c3.6-1.3 6.5-1.4 10 .8 3.6-2.1 6.8-2.2 10-.8v-14C18 3.4 15 3.8 12 6Zm0 0v13.6";
    "copy" "M3 14V7q0-4 4-4h7M8 14.5C8 8.5 8.5 8 14.5 8S21 8.5 21 14.5 20.5 21 14.5 21 8 20.5 8 14.5Z";
    "delete" "M3 6h18M9 5.8q0-3.4 3-3.4t3 3.4M5 6l.9 11q.3 4.4 4.8 4.4h2.6q4.4 0 4.8-4.4L19 6M10 10v6m4-6v6";
    "upload" "M12 15V3m-5.4 5.1L12 3l5.4 5.1M3 14.7c0 5.6.8 6.2 9 6.2s9-.7 9-6.2";
    "external-link" "M10 4H7.8Q3 4 3 9v7q0 5 5 5h7q5 0 5-5v-2m-9-1 10-10m-7 0h7v7";
    "undo-2" "M3 9h11c9.5 0 9.5 11 0 11H9M8.5 3.7 3 9l5.5 5.3";
    "bullets" "M10 6h11M10 12h8m-8 6h11M4 6h.7M4 12h.7M4 18h.7";
    "task" "M3 12c0-8 .5-9 9-9s9 1 9 9-.7 9-9 9-9-.8-9-9Zm4.6.1 3 3.1 5.9-6.5";
    "quote" "M9 10.5H4q-1 0-1 1v4.3q0 1.7 2 1.7h2.3q2 0 2-1.7v-5q0-4-4.6-5.7M20.7 10.5h-5q-1 0-1 1v4.3q0 1.7 2 1.7H19q2 0 2-1.7v-5q0-4-4.6-5.7";
    "code" "M8 6.5 2.5 12 8 17.5m8-11 5.5 5.5-5.5 5.5";
    "line" "M10 6h11M10 12h11M10 18h11M3 9l3 3-3 3";

    // Small controls
    "check" "m4.3 12.2 4.9 5q.7.6 1.2 0l9.4-10.8";
    "plus" "M4.2 12.1 20 12m-8-7.8V20";
    "minus" "M4.2 12.1 20 12";
    "close" "M5.7 5.8 18.4 18.3M18.3 5.7 5.7 18.4";
    "circle-x" "M2.7 12c-.1-12.4 18.5-12.6 18.6-.2.2 12.6-18.5 12.8-18.6.2Zm6.1-3.1 6.4 6.3m0-6.4-6.4 6.4";
    "first-page" "M5 5v14M18 5.2l-6.6 6.3q-.5.5 0 1L18 19";
    "arrow-left" "M20.6 12H3.5m7-7-7.1 7 7.1 7";
    "arrow-right" "M3.4 12h17.1m-7-7 7.1 7-7.1 7";
    "arrow-up" "M12 20.6V3.5m-7 7 7-7.1 7 7.1";
    "arrow-down" "M12 3.4v17.1m-7-7 7 7.1 7-7.1";
    "chevron-left" "M15.2 5.8 9.4 11.6q-.4.4 0 .8l5.8 5.8";
    "chevron-right" "M8.8 5.8l5.8 5.8q.4.4 0 .8l-5.8 5.8";
    "chevron-down" "M5.8 8.8l5.8 5.8q.4.4.8 0l5.8-5.8";
    "ellipsis" "M4.5 12h.1m7.4 0h.1m7.4 0h.1","M2.6 12a1.9 1.9 0 1 0 3.8 0 1.9 1.9 0 1 0-3.8 0m7.5 0a1.9 1.9 0 1 0 3.8 0 1.9 1.9 0 1 0-3.8 0m7.5 0a1.9 1.9 0 1 0 3.8 0 1.9 1.9 0 1 0-3.8 0";
    "ellipsis-vertical" "M12 4.5v.1m0 7.4v.1m0 7.4v.1","M12 2.6a1.9 1.9 0 1 0 0 3.8 1.9 1.9 0 1 0 0-3.8m0 7.5a1.9 1.9 0 1 0 0 3.8 1.9 1.9 0 1 0 0-3.8m0 7.5a1.9 1.9 0 1 0 0 3.8 1.9 1.9 0 1 0 0-3.8";
    "grip" "M8 4.4v1.2m8-1.2v1.2m-8 5.8v1.2m8-1.2v1.2m-8 5.8v1.2m8-1.2v1.2";
}

#[cfg(test)]
pub(super) fn check_mask(bytes: &[u8], name: &str, size: u32) {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_data(bytes, &Default::default()).unwrap();
    let mut px = tiny_skia::Pixmap::new(size, size).unwrap();
    let scale = size as f32 / 24.;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut px.as_mut(),
    );
    let coverage: u32 = px.pixels().iter().map(|p| u32::from(p.alpha())).sum();
    assert!(
        coverage > 255 * 2 && coverage < 255 * size * size / 2,
        "{name}"
    );
}

#[cfg(test)]
mod tests {
    use super::{A, CONTROLS, GitAction, Picker, action_icons, actions, check_mask, felt};
    #[test]
    fn felt_controls_render_at_toolbar_size() {
        for &path in CONTROLS {
            check_mask(felt(path).unwrap(), path, 15);
        }
        for item in actions::SHORTCUTS {
            let glyph = action_icons::command(&item.action);
            assert!(
                felt(&format!("icons/{glyph}.svg")).is_some(),
                "{}",
                item.name
            );
        }
    }

    #[test]
    fn git_log_has_its_own_silhouette_across_menus() {
        for (command, name) in [
            (A::Git(GitAction::Toggle), "git-log"),
            (A::Git(GitAction::Filter(Default::default())), "git-log"),
            (A::Pick(Picker::Branches), "branch"),
            (A::Git(GitAction::History(false)), "history"),
            (A::Git(GitAction::CommitFile), "commit"),
        ] {
            assert_eq!(action_icons::command(&command), name);
        }
        assert_ne!(felt("icons/branch.svg"), felt("icons/git-log.svg"));
    }
}
