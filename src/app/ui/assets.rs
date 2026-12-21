use super::*;
use std::borrow::Cow;
pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if let Some(svg) = file_icons::asset(path) {
            return Ok(Some(Cow::Borrowed(svg)));
        }
        let body = match path {
            "icons/spinner.svg" => r#"<path stroke-width="3" d="M12 3a9 9 0 1 1-9 9"/>"#,
            "icons/play.svg" => {
                r#"<path fill="black" d="M6 4.8Q6 3.2 7.5 4L20 11.2Q21.3 12 20 12.8L7.5 20Q6 20.8 6 19.2Z"/>"#
            }
            "icons/stop.svg" => r#"<rect x="5" y="5" width="14" height="14" rx="2" fill="black"/>"#,
            "icons/grip.svg" => {
                r#"<path stroke-width="3" d="M8 5h.1M16 5h.1M8 12h.1M16 12h.1M8 19h.1M16 19h.1"/>"#
            }
            "icons/upload.svg" => {
                r#"<path d="M12 16V3m-6 6 6-6 6 6M3 16v3q0 2 2 2h14q2 0 2-2v-3"/>"#
            }
            "icons/compose.svg" => {
                r#"<path d="M12 4H6a3 3 0 0 0-3 3v11a3 3 0 0 0 3 3h11a3 3 0 0 0 3-3v-6"/><path d="m11 10 8-8 3 3-8 8-4 1z"/>"#
            }
            "icons/agents.svg" => {
                r#"<path d="M6 4h12a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3h-7l-6 4v-4a3 3 0 0 1-2-3V7a3 3 0 0 1 3-3z"/><path d="m8 8 3 3-3 3m5 0h3"/>"#
            }
            "icons/keyboard.svg" => {
                r#"<rect x="2" y="5" width="20" height="14" rx="3"/><path d="M6 9h.2M10 9h.2M14 9h.2M18 9h.2M6 12h.2M10 12h.2M14 12h.2M18 12h.2M9 15h6"/>"#
            }
            "icons/commit.svg" => r#"<circle cx="12" cy="12" r="4"/><path d="M1 12h7m8 0h7"/>"#,
            "icons/refresh.svg" => {
                r#"<path d="M2 12a9 9 0 0 1 16-6l2 3m0-6v6h-6m8 3a9 9 0 0 1-16 6l-2-3m0 6v-6h6"/>"#
            }
            "icons/first-page.svg" => r#"<path d="M5 5v14M18 5l-7 7 7 7"/>"#,
            "icons/history.svg" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 6v6l4 2"/>"#,
            "icons/tag.svg" => {
                r#"<path d="M2 13 13 2h9v9L11 22z"/><circle cx="17" cy="7" r="1.5"/>"#
            }
            "icons/db.svg" => {
                r#"<ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v14a8 3 0 0 0 16 0V5M4 12a8 3 0 0 0 16 0"/>"#
            }
            "icons/branch.svg" => {
                r#"<circle cx="6" cy="5" r="3"/><circle cx="18" cy="8" r="3"/><path d="M6 8v14m0-4c0-6 12 0 12-7"/>"#
            }
            "icons/claude.svg" => {
                r#"<path stroke-width="2.1" d="M12 2v20M2 12h20M5 5l14 14M5 19L19 5M8 3l8 18M3 16l18-8M3 8l18 8M8 21l8-18"/>"#
            }
            "icons/codex.svg" => {
                r#"<path d="M12 3a5 5 0 0 1 8 5 5 5 0 0 1 0 8 5 5 0 0 1-8 5 5 5 0 0 1-8-5 5 5 0 0 1 0-8 5 5 0 0 1 8-5ZM8 10l4-2 4 2v5l-4 2-4-2zM8 10V6l5-3m3 7 4-2m-4 7 4 1m-8 1v4m-4-6-4 1m8-8V3"/>"#
            }
            "icons/target.svg" => {
                r#"<circle cx="12" cy="12" r="9"/><path d="M12 0v7m0 10v7M0 12h7m10 0h7"/>"#
            }
            "icons/review.svg" => r#"<path d="M3 15h15l-5 5m5-5-5-5M21 7H6l5-5M6 7l5 5"/>"#,
            "icons/fold-lines.svg" => r#"<path d="M6 4l6 5 6-5M6 20l6-5 6 5"/>"#,
            "icons/unfold-lines.svg" => r#"<path d="M6 9l6-5 6 5M6 15l6 5 6-5"/>"#,
            "icons/unified.svg" => {
                r#"<rect x="3" y="3" width="18" height="18" rx="3"/><path d="M7 8h10M7 12h10M7 16h6"/>"#
            }
            "icons/restore-pane.svg" => r#"<path d="M9 3v6H3M15 3v6h6M3 15h6v6M21 15h-6v6"/>"#,
            "icons/split.svg" => {
                r#"<rect x="2" y="4" width="20" height="16" rx="2"/><path d="M12 4v16"/>"#
            }
            _ => return gpui_component_assets::Assets.load(path),
        };
        Ok(Some(Cow::Owned(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#).into_bytes())))
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        gpui_component_assets::Assets.list(path)
    }
}
