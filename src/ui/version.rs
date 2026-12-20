use super::*;
use git::Operation as Op;
fn check(on: bool) -> Div {
    row()
        .justify_center()
        .size(px(15.))
        .flex_none()
        .rounded(px(5.))
        .border_1()
        .border_color(tone(EDGE))
        .bg(tone(if on { ACCENT } else { LINE }))
        .when(on, |d| {
            d.child(icon("check").size(px(13.)).text_color(tone(ON_ACCENT)))
        })
}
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
    pub(super) fn commit_panel(&self, top: f32, cx: &Cx) -> Div {
        let h = extent(self.settings.commit_height, 225., 120., top - 155.);
        let g = &self.vcs;
        let mut list = col().id("changes").overflow_y_scroll().flex_1().px(px(7.));
        for new in [false, true] {
            let files: Vec<_> = g
                .repo
                .changes
                .iter()
                .enumerate()
                .filter(|(_, r)| (r.code == "??") == new)
                .collect();
            if new && files.is_empty() {
                continue;
            }
            let folded = g.folded[new as usize];
            let checked = files.iter().all(|(_, r)| g.checked.contains(&r.path));
            let label = if new { "Untracked" } else { "Changes" };
            list = list.child(
                click(label, A::Git(GitAction::Fold(new)), cx)
                    .gap(px(4.))
                    .h(px(28.))
                    .flex_none()
                    .bg(tone(RAISED))
                    .px(px(6.))
                    .gap(px(7.))
                    .child(
                        icon(if folded {
                            "chevron-right"
                        } else {
                            "chevron-down"
                        })
                        .size(px(14.))
                        .when(files.is_empty(), |d| d.invisible()),
                    )
                    .when(!files.is_empty(), |d| {
                        d.child(
                            click(
                                if new { "new-check" } else { "tracked-check" },
                                A::Git(GitAction::Group(new)),
                                cx,
                            )
                            .child(check(checked)),
                        )
                    })
                    .child(heading(label))
                    .when(!files.is_empty(), |d| d.child(dim(files.len().to_string()))),
            );
            if folded {
                continue;
            }
            for (i, c) in files {
                let p = Path::new(&c.path);
                let active =
                    g.diff.path == c.path && self.page == Page::Review && g.revision.is_none();
                let op = if c.code.starts_with(' ') || new {
                    Op::Stage(c.path.clone())
                } else {
                    Op::Unstage(c.path.clone())
                };
                let title = op.label();
                list = list.child(
                    click(
                        ("change", i),
                        A::Git(GitAction::Diff(c.path.clone(), None)),
                        cx,
                    )
                    .h(px(29.))
                    .flex_none()
                    .pl(px(17.))
                    .gap(px(5.))
                    .group("change")
                    .when(active, |d| d.bg(tone(SELECTED)))
                    .child(
                        click(("check", i), A::Git(GitAction::Check(c.path.clone())), cx)
                            .child(check(g.checked.contains(&c.path))),
                    )
                    .child(file_icon(p))
                    .child(
                        div()
                            .truncate()
                            .text_color(tone(color(&c.code)))
                            .child(name(p)),
                    )
                    .child(dim(p.parent().unwrap_or(Path::new("")).display().to_string()).flex_1())
                    .child(
                        click(("stage", i), A::Git(GitAction::Execute(op)), cx)
                            .child(icon(if c.code.starts_with(' ') || new {
                                "plus"
                            } else {
                                "minus"
                            }))
                            .invisible()
                            .group_hover("change", |d| d.visible())
                            .tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx)),
                    ),
                );
            }
        }
        let mut tools = strip().px(px(8.)).gap(px(2.)).border_0().child(tool(
            "refresh",
            "Refresh Changes",
            A::Git(GitAction::Refresh),
            cx,
        ));
        if let Some(c) = g.repo.changes.iter().find(|c| {
            self.page == Page::Review
                && g.revision.is_none()
                && c.path == g.diff.path
                && c.code != "??"
                && !c.code.contains('A')
        }) {
            tools = tools.child(tool(
                "undo-2",
                "Rollback File…",
                A::Git(GitAction::Run(Op::Restore(c.path.clone()))),
                cx,
            ));
        } else {
            tools = tools.child(div().px(px(4.)).child(icon("undo-2").opacity(0.35)))
        }
        let enabled = !g.busy
            && (g.amend || !g.checked.is_empty())
            && !g.message.read(cx).value().trim().is_empty();
        panel()
            .child(
                strip()
                    .px(px(13.))
                    .child(icon("commit"))
                    .child(heading("Commit"))
                    .child(spacer())
                    .child(tool(
                        "panel-left-close",
                        "Hide Commit",
                        A::Panel(Panel::Commit),
                        cx,
                    )),
            )
            .child(
                tools
                    .child(tool("review", "Show Diff", A::Review, cx))
                    .child(tool(
                        "branch",
                        "Git Branches",
                        A::Pick(Picker::Branches),
                        cx,
                    ))
                    .child(tool(
                        "eye",
                        "Open Git Log",
                        A::Git(GitAction::Filter(Default::default())),
                        cx,
                    ))
                    .child(tool("target", "Select Opened File", A::Reveal, cx))
                    .child(tool(
                        "chevrons-up-down",
                        "Collapse Changes",
                        A::Git(GitAction::Fold(false)),
                        cx,
                    )),
            )
            .when(!g.error.is_empty(), |d| {
                d.child(dim(g.error.clone()).px(px(10.)))
            })
            .child(list)
            .child(divider(Pane::Commit, h, cx))
            .child(
                col()
                    .h(px(h))
                    .flex_none()
                    .border_t_1()
                    .border_color(tone(LINE))
                    .px(px(7.))
                    .child(
                        row()
                            .h(px(30.))
                            .gap(px(5.))
                            .flex_none()
                            .child(
                                click("amend", A::Git(GitAction::Amend), cx)
                                    .gap(px(7.))
                                    .child(check(g.amend))
                                    .child("Amend"),
                            )
                            .child(
                                click("last", A::Git(GitAction::Message(g.repo.last.clone())), cx)
                                    .text_color(tone(LINK))
                                    .child("last commit")
                                    .child(down()),
                            )
                            .child(tool(
                                "history",
                                "Commit Message History",
                                A::Pick(Picker::Messages),
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .rounded(px(7.))
                            .border_1()
                            .border_color(tone(EDGE))
                            .p(px(6.))
                            .child(code(&g.message, cx).line_height(px(19.))),
                    )
                    .child(
                        row()
                            .h(px(46.))
                            .gap(px(6.))
                            .flex_none()
                            .child(
                                button(
                                    "commit",
                                    if g.amend { "Amend" } else { "Commit" },
                                    A::Git(GitAction::Commit(false)),
                                    cx,
                                )
                                .px(px(13.))
                                .when(enabled, |d| d.bg(tone(ACCENT)).text_color(tone(ON_ACCENT)))
                                .when(!enabled, |d| d.opacity(0.5)),
                            )
                            .child(tool(
                                "arrow-up",
                                "Commit and Push…",
                                A::Git(GitAction::Commit(true)),
                                cx,
                            ))
                            .child(spacer())
                            .child(tool(
                                "settings",
                                "Git Actions",
                                A::Pick(Picker::Branches),
                                cx,
                            )),
                    ),
            )
    }
    pub(super) fn git_menu(&self, pos: Point<Pixels>, w: &Window, cx: &Cx) -> Div {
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
    pub(super) fn diff_view(&self, cx: &Cx) -> Div {
        let g = &self.vcs;
        let diff = g.diff.clone();
        let unified = g.unified;
        let expanded = g.expanded;
        let path = diff.path.clone();
        let header = |rev: &str| {
            row()
                .flex_1()
                .gap(px(7.))
                .overflow_hidden()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(rev.to_owned()),
                )
                .child(dim(path.clone()))
        };
        let mut view = panel()
            .flex_1()
            .child(
                strip()
                    .px(px(8.))
                    .gap(px(1.))
                    .child(tool(
                        "arrow-up",
                        "Previous Difference",
                        A::Git(GitAction::Next(false)),
                        cx,
                    ))
                    .child(tool(
                        "arrow-down",
                        "Next Difference",
                        A::Git(GitAction::Next(true)),
                        cx,
                    ))
                    .when(!path.is_empty() && self.root.join(&path).is_file(), |d| {
                        d.child(tool(
                            "external-link",
                            "Open File",
                            A::Open(self.root.join(&path), None),
                            cx,
                        ))
                    })
                    .child(spacer())
                    .child(dim(format!(
                        "{} / {}",
                        (g.hunk + 1).min(diff.hunks.len()),
                        diff.hunks.len()
                    )))
                    .child(spacer())
                    .child(tool(
                        if unified { "unified" } else { "split" },
                        if unified {
                            "Switch to Side by Side"
                        } else {
                            "Switch to Unified"
                        },
                        A::Git(GitAction::ToggleDiff(!unified)),
                        cx,
                    ))
                    .child(tool(
                        if expanded {
                            "fold-lines"
                        } else {
                            "unfold-lines"
                        },
                        if expanded {
                            "Collapse Unchanged Lines"
                        } else {
                            "Expand Unchanged Lines"
                        },
                        A::Git(GitAction::Expand),
                        cx,
                    ))
                    .child(tool("close", "Close Diff", A::Back, cx)),
            )
            .child(
                strip()
                    .h(px(33.))
                    .bg(tone(RAISED))
                    .child(header(&diff.left))
                    .child(header(&diff.right)),
            );
        if !diff.message.is_empty() {
            view = view.child(dim(diff.message.clone()).p(px(14.)))
        }
        let count = if !expanded {
            if unified {
                diff.compact_unified.len()
            } else {
                diff.compact.len()
            }
        } else if unified {
            diff.unified.len()
        } else {
            diff.rows.len()
        };
        let x = g.x;
        let weak = cx.weak_entity();
        let list = uniform_list("diff-rows", count, move |range, _, _| {
            range
                .map(|index| {
                    let (index, hidden) = if expanded {
                        (index, 0)
                    } else if unified {
                        diff.compact_unified[index]
                    } else {
                        diff.compact[index]
                    };
                    if hidden > 0 {
                        let weak = weak.clone();
                        return row().w_full().h(px(22.)).child(
                            row()
                                .id(("fold", index))
                                .size_full()
                                .justify_center()
                                .text_color(tone(MUTED))
                                .text_size(px(11.))
                                .gap(px(7.))
                                .cursor_pointer()
                                .hover(|d| d.bg(tone(HOVER)))
                                .child(fold_seam())
                                .child(icon("unfold-lines").size(px(13.)))
                                .child(format!("{hidden} unchanged lines"))
                                .child(fold_seam())
                                .on_click(move |_, w, cx| {
                                    let _ = weak.update(cx, |v, cx| {
                                        v.act(A::Git(GitAction::Expand), w, cx)
                                    });
                                }),
                        );
                    }
                    let (i, left) = if unified {
                        diff.unified[index]
                    } else {
                        (index, false)
                    };
                    let l = &diff.rows[i];
                    let cell = |left: bool| {
                        let v = if left { &l.a } else { &l.b };
                        let bg = if !l.changed {
                            EDITOR
                        } else if v.is_none() {
                            RAISED
                        } else if !unified && l.a.is_some() && l.b.is_some() {
                            MODIFIED
                        } else if left {
                            REMOVED
                        } else {
                            ADDED
                        };
                        let mut line = row()
                            .w(relative(if unified { 1. } else { 0.5 }))
                            .flex_none()
                            .h(px(22.))
                            .bg(tone(bg))
                            .overflow_hidden()
                            .border_r_1()
                            .border_color(tone(HOVER));
                        if let Some(line_data) = v {
                            let text = StyledText::new(line_data.text.clone())
                                .with_highlights(line_data.styles.clone());
                            line = line
                                .child(
                                    dim(line_data.number.to_string())
                                        .w(px(43.))
                                        .pr(px(6.))
                                        .text_right()
                                        .flex_none(),
                                )
                                .when(unified, |d| {
                                    d.child(if !l.changed {
                                        " "
                                    } else if left {
                                        "−"
                                    } else {
                                        "+"
                                    })
                                })
                                .child(
                                    div()
                                        .relative()
                                        .flex_1()
                                        .min_w_0()
                                        .h_full()
                                        .overflow_hidden()
                                        .child(
                                            div()
                                                .absolute()
                                                .left(px(5. - x))
                                                .w(px((line_data.text.len() as f32 * 14.).max(50.)))
                                                .child(text),
                                        ),
                                );
                        }
                        line
                    };
                    row()
                        .w_full()
                        .h(px(22.))
                        .child(cell(!unified || left))
                        .when(!unified, |d| d.child(cell(false)))
                })
                .collect()
        })
        .track_scroll(g.scroll.clone())
        .w_full()
        .flex_1();
        view.child(
            col()
                .flex_1()
                .font_family(Theme::global(cx).mono_font_family.clone())
                .text_color(tone(CODE))
                .on_scroll_wheel(cx.listener(|v, e: &ScrollWheelEvent, _, cx| {
                    let dx = f32::from(e.delta.pixel_delta(px(22.)).x);
                    if dx != 0. {
                        v.vcs.pan_horizontal(-dx);
                        cx.notify()
                    }
                }))
                .child(list),
        )
    }
}
fn fold_seam() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |b, _, w, _| {
            let half_waves = (f32::from(b.size.width) / 8.).round().max(1.) as usize;
            let step = b.size.width / half_waves as f32;
            let start = b.origin + point(px(0.), b.size.height / 2.);
            let mut path = PathBuilder::stroke(px(1.));
            path.move_to(start);
            for i in 0..half_waves {
                let y = if i % 2 == 0 { px(-3.) } else { px(3.) };
                path.curve_to(
                    start + point(step * (i + 1) as f32, px(0.)),
                    start + point(step * (i as f32 + 0.5), y),
                );
            }
            if let Ok(path) = path.build() {
                w.paint_path(path, Hsla::from(tone(MUTED)).opacity(0.42));
            }
        },
    )
    .flex_1()
    .h(px(8.))
}
fn graph(row: &git::Commit, lanes: &mut Vec<String>) -> Div {
    let lane = lanes
        .iter()
        .position(|v| v == &row.hash)
        .unwrap_or(lanes.len());
    let mut connections = vec![];
    for i in 0..lanes.len() {
        connections.push((i, 0, i, 12))
    }
    if lane < lanes.len() {
        lanes.remove(lane);
    }
    let mut inserted = 0;
    for parent in &row.parents {
        if !lanes.contains(parent) {
            lanes.insert(lane + inserted, parent.clone());
            inserted += 1;
        }
    }
    for (i, p) in lanes.iter().enumerate() {
        if row.parents.contains(p) {
            connections.push((lane, 12, i, 24));
        }
        if i < lane || i >= lane + inserted {
            connections.push((if i < lane { i } else { i - inserted + 1 }, 12, i, 24))
        }
    }
    let colors = [LANE1, LANE2, LANE3, LANE4, LANE5];
    let x = |lane: usize| px((lane * 13 + 11) as f32);
    let dot = if row.refs.is_empty() { 7. } else { 12. };
    div()
        .relative()
        .flex_none()
        .w(x(lanes.len().max(lane + 1)))
        .h(px(24.))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, w, _| {
                    for (a, y, b, z) in connections {
                        let mut path = PathBuilder::stroke(px(1.));
                        path.move_to(bounds.origin + point(x(a), px(y as f32)));
                        path.line_to(bounds.origin + point(x(b), px(z as f32)));
                        if let Ok(p) = path.build() {
                            w.paint_path(p, tone(colors[b % 5]));
                        }
                    }
                },
            )
            .size_full(),
        )
        .child(
            div()
                .absolute()
                .left(x(lane) - px(dot / 2.))
                .top(px(12. - dot / 2.))
                .size(px(dot))
                .rounded_full()
                .bg(tone(colors[lane % 5]))
                .when(dot > 8., |d| {
                    d.border_2()
                        .border_color(tone(colors[lane % 5]))
                        .bg(tone(BG))
                        .p(px(2.))
                        .child(div().size_full().rounded_full().bg(tone(colors[lane % 5])))
                }),
        )
}
impl Ide {
    pub(super) fn log_panel(&self, height: f32, branch_fraction: f32, w: &Window, cx: &Cx) -> Div {
        let g = &self.vcs;
        let f = &g.filter;
        let width = f32::from(w.viewport_size().width);
        let mut head = strip()
            .pl(px(13.))
            .gap(px(7.))
            .child(heading("Git"))
            .child(div().w(px(5.)));
        for (tab, on) in [("Log", false), ("Console", true)] {
            head = head.child(
                click(tab, A::Git(GitAction::Console(on)), cx)
                    .px(px(9.))
                    .h(px(27.))
                    .rounded_full()
                    .bg(tone(RAISED))
                    .when(g.console == on, |d| d.bg(tone(SELECTED)))
                    .child(tab),
            )
        }
        head = head
            .child(tool("plus", "New Branch", A::Pick(Picker::NewBranch), cx))
            .when(f != &Default::default(), |d| {
                d.child(
                    click(
                        "reset-log",
                        A::Git(GitAction::Filter(Default::default())),
                        cx,
                    )
                    .gap(px(5.))
                    .max_w(px(350.))
                    .child(dim(format!(
                        "{} {} {} {} {}",
                        f.branch,
                        f.author,
                        f.since,
                        f.file.as_deref().unwrap_or(""),
                        f.lines.map(|(a, b)| format!("{a}–{b}")).unwrap_or_default()
                    )))
                    .child(icon("close")),
                )
            })
            .child(spacer())
            .child(tool(
                "ellipsis-vertical",
                "Repository Actions",
                A::Pick(Picker::Branches),
                cx,
            ))
            .child(tool("minus", "Hide Git", A::Git(GitAction::Toggle), cx));
        let panel = panel()
            .h(px(height))
            .flex_none()
            .track_focus(&g.log_focus)
            .child(head);
        if g.console {
            return panel.child(
                col()
                    .id("git-console")
                    .overflow_scroll()
                    .flex_1()
                    .p(px(9.))
                    .font_family(Theme::global(cx).mono_font_family.clone())
                    .children(
                        g.output
                            .lines()
                            .map(|l| div().flex_none().child(l.to_owned())),
                    ),
            );
        }
        let rail = col()
            .h_full()
            .items_center()
            .flex_none()
            .w(px(34.))
            .pt(px(3.))
            .gap(px(3.))
            .border_r_1()
            .border_color(tone(LINE))
            .child(tool(
                if g.branches {
                    "chevron-left"
                } else {
                    "chevron-right"
                },
                "Toggle Branches",
                A::Git(GitAction::Branches),
                cx,
            ))
            .child(tool(
                "plus",
                "Create Branch",
                A::Pick(Picker::NewBranch),
                cx,
            ))
            .child(tool(
                "arrow-down",
                "Pull…",
                A::Git(GitAction::Run(Op::Pull)),
                cx,
            ))
            .child(tool(
                "arrow-up",
                "Push…",
                A::Git(GitAction::Run(Op::Push)),
                cx,
            ))
            .child(tool(
                "refresh",
                "Fetch",
                A::Git(GitAction::Execute(Op::Fetch)),
                cx,
            ))
            .child(tool(
                "target",
                "Reset Filters",
                A::Git(GitAction::Filter(Default::default())),
                cx,
            ));
        let mut body = row().flex_1().min_h_0().child(rail);
        let branch_width = if branch_fraction > 0. {
            extent(
                self.settings.branches_width,
                width * 0.21,
                144.,
                width - 620.,
            )
        } else {
            0.
        };
        let detail_width = extent(
            self.settings.details_width,
            width * 0.2,
            170.,
            width - branch_width - 450.,
        );
        if branch_fraction > 0. {
            let q = g.branch_search.read(cx).value().to_lowercase();
            let mut list = col()
                .id("branches-list")
                .flex_1()
                .overflow_y_scroll()
                .py(px(6.))
                .px(px(8.))
                .child(
                    click(
                        "head-branch",
                        A::Git(GitAction::Filter(git::Filter {
                            branch: "HEAD".into(),
                            ..Default::default()
                        })),
                        cx,
                    )
                    .pl(px(22.))
                    .h(px(29.))
                    .flex_none()
                    .child(if branch_width < 202. {
                        "HEAD"
                    } else {
                        "HEAD (Current Branch)"
                    }),
                );
            let mut branches = g.repo.branches.clone();
            branches.sort_by_key(|b| *b != g.repo.branch);
            for (group, items) in [
                ("Local", &g.repo.locals),
                ("Remote", &g.repo.remotes),
                ("Tags", &g.repo.tags),
            ] {
                if items.is_empty() {
                    continue;
                }
                list = list.child(
                    row()
                        .h(px(22.))
                        .gap(px(6.))
                        .flex_none()
                        .child(icon("chevron-down"))
                        .child(group),
                );
                for b in branches
                    .iter()
                    .filter(|b| items.contains(*b) && b.to_lowercase().contains(&q))
                {
                    let branch = b.clone();
                    list = list.child(
                        click(
                            SharedString::from(format!("{group}-{b}")),
                            A::Git(GitAction::Filter(git::Filter {
                                branch: b.clone(),
                                ..Default::default()
                            })),
                            cx,
                        )
                        .flex_none()
                        .h(px(22.))
                        .pl(px(40.))
                        .gap(px(4.))
                        .when(f.branch == *b, |d| d.bg(tone(SELECTED)))
                        .child(
                            icon("tag")
                                .size(px(14.))
                                .text_color(tone(if self.branch == *b { WARNING } else { LINK })),
                        )
                        .child(div().truncate().child(b.clone()))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |v, _, w, cx| {
                                v.pointer_action(
                                    A::Pick(Picker::BranchActions(branch.clone())),
                                    w,
                                    cx,
                                )
                            }),
                        ),
                    );
                }
            }
            body = body
                .child(layout::clip(
                    col()
                        .h_full()
                        .flex_none()
                        .w(px(branch_width))
                        .border_r_1()
                        .border_color(tone(LINE))
                        .child(div().p(px(3.)).child(text_field(&g.branch_search)))
                        .child(list),
                    Pane::Branches,
                    branch_width,
                    branch_fraction,
                ))
                .child(layout::gutter(
                    Pane::Branches,
                    branch_width,
                    branch_fraction,
                    cx,
                ))
        }
        let mut tools = strip()
            .px(px(3.))
            .gap(px(5.))
            .child(text_field(&g.search).w(px(185.)).min_w(px(90.)));
        for label in ["Branch", "User", "Date"] {
            tools = tools.child(
                click(label, A::Pick(Picker::GitFilter(label)), cx)
                    .flex_none()
                    .gap(px(3.))
                    .child(dim(label))
                    .child(down()),
            )
        }
        tools = tools
            .child(spacer())
            .child(tool(
                "refresh",
                "Refresh Log",
                A::Git(GitAction::Refresh),
                cx,
            ))
            .when(width - branch_width - detail_width > 570., |d| {
                d.child(tool(
                    "branch",
                    "Filter Branches",
                    A::Git(GitAction::Branches),
                    cx,
                ))
                .child(tool(
                    "eye",
                    "Clear Log Filters",
                    A::Git(GitAction::Filter(Default::default())),
                    cx,
                ))
            });
        let mut list = col()
            .id("log-list")
            .track_scroll(&g.log_scroll)
            .flex_1()
            .overflow_y_scroll()
            .px(px(4.))
            .bg(tone(BG));
        let mut lanes = vec![];
        let matches = g.matching(cx);
        if matches.is_empty() {
            list = list.child(
                dim(if g.error.is_empty() {
                    "No commits".into()
                } else {
                    g.error.clone()
                })
                .p(px(10.)),
            )
        }
        for i in matches {
            let r = &g.log[i];
            let hash = r.hash.clone();
            let msg = format!("{}  {}", hash, r.subject);
            let graph = graph(r, &mut lanes);
            list = list.child(
                list_item(("commit-row", i), A::Git(GitAction::Select(i)), cx)
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |v, _, w, cx| {
                            v.pointer_action(A::Pick(Picker::GitRevision(hash.clone())), w, cx)
                        }),
                    )
                    .h(px(24.))
                    .gap(px(3.))
                    .flex_none()
                    .when(g.selected == Some(i), |d| d.bg(tone(SELECTED)))
                    .child(graph)
                    .child(div().flex_1().truncate().child(r.subject.clone()))
                    .when(!r.refs.is_empty(), |d| {
                        d.child(icon("tag").size(px(13.)).text_color(tone(WARNING)))
                            .child(dim(r.refs.clone()).text_size(px(11.)).max_w(px(95.)))
                    })
                    .child(div().truncate().w(px(68.)).child(r.author.clone()))
                    .when(width - branch_width - detail_width > 570., |d| {
                        d.child(div().w(px(129.)).truncate().child(r.date.clone()))
                    })
                    .tooltip(move |w, cx| Tooltip::new(msg.clone()).build(w, cx)),
            );
        }
        if g.log.len() >= f.limit.max(500) {
            list = list.child(
                click("older", A::Git(GitAction::More), cx)
                    .h(px(31.))
                    .flex_none()
                    .child("Load Older Commits…"),
            )
        }
        body = body.child(
            col()
                .flex_1()
                .h_full()
                .overflow_hidden()
                .child(tools)
                .child(list),
        );
        let mut details = col()
            .w(px(detail_width))
            .h_full()
            .flex_none()
            .border_l_1()
            .border_color(tone(LINE));
        if let Some(r) = g.current() {
            let mut files = col().id("log-files").overflow_y_scroll().flex_1().p(px(6.));
            let mut folder = String::new();
            for (i, c) in g.files.iter().enumerate() {
                let p = Path::new(&c.path);
                let dir = p.parent().unwrap_or(Path::new("")).display().to_string();
                if folder != dir {
                    folder = dir;
                    files = files.child(
                        row()
                            .h(px(22.))
                            .flex_none()
                            .gap(px(4.))
                            .child(icon("chevron-down"))
                            .child(icon("folder"))
                            .child(folder.clone()),
                    )
                }
                files = files.child(
                    click(
                        ("logfile", i),
                        A::Git(GitAction::Diff(c.path.clone(), Some(r.hash.clone()))),
                        cx,
                    )
                    .h(px(22.))
                    .pl(px(if folder.is_empty() { 14. } else { 37. }))
                    .flex_none()
                    .gap(px(5.))
                    .when(self.page == Page::Review && g.diff.path == c.path, |d| {
                        d.bg(tone(HOVER))
                    })
                    .child(file_icon(p))
                    .child(
                        div()
                            .truncate()
                            .text_color(tone(color(&c.code)))
                            .child(name(p)),
                    ),
                );
            }
            details = details
                .child(
                    strip()
                        .border_0()
                        .when_some(g.files.first(), |d, c| {
                            d.child(tool(
                                "review",
                                "Show Repository Diff",
                                A::Git(GitAction::Diff(c.path.clone(), Some(r.hash.clone()))),
                                cx,
                            ))
                        })
                        .child(tool(
                            "copy",
                            "Copy Revision Number",
                            A::Git(GitAction::Copy(r.hash.clone())),
                            cx,
                        ))
                        .child(tool(
                            "history",
                            "History Up to Here",
                            A::Git(GitAction::Filter(git::Filter {
                                branch: r.hash.clone(),
                                ..Default::default()
                            })),
                            cx,
                        )),
                )
                .child(files)
                .child(
                    col()
                        .id("log-detail")
                        .overflow_y_scroll()
                        .h(relative(0.31))
                        .border_t_1()
                        .border_color(tone(LINE))
                        .p(px(12.))
                        .whitespace_normal()
                        .gap(px(7.))
                        .child(
                            div()
                                .font_family(Theme::global(cx).mono_font_family.clone())
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(r.subject.clone()),
                        )
                        .child(
                            div()
                                .text_color(tone(ICON))
                                .child(format!("{} {}", &r.hash[..8], r.author))
                                .flex_none(),
                        )
                        .child(r.date.clone())
                        .child(r.body.clone()),
                )
        } else {
            details = details
                .child(
                    col().flex_1().justify_center().items_center().child(
                        div()
                            .text_color(tone(MUTED))
                            .text_size(px(12.))
                            .px(px(10.))
                            .whitespace_normal()
                            .text_center()
                            .child("Select a commit"),
                    ),
                )
                .child(
                    dim("Commit details")
                        .h(relative(0.31))
                        .border_t_1()
                        .border_color(tone(LINE))
                        .p(px(12.)),
                )
        }
        panel.child(
            body.child(divider(Pane::Details, detail_width, cx))
                .child(details),
        )
    }
}
