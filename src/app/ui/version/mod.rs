use super::*;
use git::Operation as Op;
pub(in crate::app) mod branches;
mod commit;
mod diff;
mod log;
fn text_field(f: &Field) -> Div {
    row()
        .h(px(31.))
        .rounded(px(7.))
        .px(px(6.))
        .gap(px(6.))
        .border_1()
        .border_color(tone(EDGE))
        .child(icon("search").size(px(14.)))
        .child(
            div().min_w_0().flex_1().child(
                Input::new(f)
                    .appearance(false)
                    .p_0()
                    .bordered(false)
                    .text_size(px(13.)),
            ),
        )
}
fn color(code: &str) -> Token {
    match code.trim() {
        "D" => MUTED,
        "A" => SUCCESS,
        "??" => DANGER,
        _ => LINK,
    }
}
impl Ide {
    pub(in crate::app::ui) fn git_menu(&self, pos: Point<Pixels>, w: &Window, cx: &Cx) -> Div {
        let size = w.viewport_size();
        let mut menu = col()
            .absolute()
            .left(pos.x.min(size.width - px(300.)).max(px(0.)))
            .top(pos.y.min(size.height - px(275.)).max(px(0.)))
            .w(px(288.))
            .bg(tone(MENU))
            .border_1()
            .border_color(tone(EDGE))
            .rounded(px(12.))
            .shadow_lg()
            .p(px(5.))
            .on_mouse_down_out(
                cx.listener(|v, _, w, cx| v.act(A::Git(GitAction::CloseMenu), w, cx)),
            )
            .child(
                strip()
                    .h(px(31.))
                    .gap(px(6.))
                    .child(icon("branch"))
                    .child(heading("Git"))
                    .child(spacer())
                    .child(dim(hint(&A::Git(GitAction::Menu(None)), cx))),
            );
        for (i, (label, a)) in self.vcs.menu_items().into_iter().enumerate() {
            menu = menu.child(
                list_item(("git-item", i), a, cx)
                    .h(px(31.))
                    .px(px(9.))
                    .gap(px(9.))
                    .when(i == self.vcs.menu_index, |d| d.bg(tone(SELECTED)))
                    .child(icon(
                        [
                            "commit", "review", "history", "history", "user", "branch", "tag",
                        ][i],
                    ))
                    .child(label),
            );
        }
        div()
            .absolute()
            .inset_0()
            .occlude()
            .child(menu.with_animation(
                "git-menu",
                Animation::new(motion(cx, 115)).with_easing(ease_out_quint()),
                |d, t| d.opacity(0.35 + 0.65 * t),
            ))
    }
}
