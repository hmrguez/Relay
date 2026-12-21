use super::*;
use sessions::Chat;
use terminal::Activity;

#[derive(Clone, Copy)]
pub(super) enum Indicator {
    Working,
    Waiting,
    Result(project::SessionResult),
    Idle,
    Unknown,
    Closed,
}

impl Indicator {
    pub(super) fn for_chat(chat: &Chat, settings: &Settings, cx: &Cx) -> Self {
        let live = chat.terminal.as_ref().is_some_and(|t| !t.read(cx).ended());
        match chat.activity {
            Activity::Working if live => Self::Working,
            Activity::Blocked if live => Self::Waiting,
            _ if let Some(result) = settings.results.get(&chat.info.id) => Self::Result(*result),
            _ if !live => Self::Closed,
            Activity::Idle => Self::Idle,
            _ => Self::Unknown,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Working => "Working",
            Self::Waiting => "Waiting for input",
            Self::Result(r) => match (r.failed, r.unread) {
                (true, true) => "Error · Unread",
                (true, false) => "Error",
                (false, true) => "Finished · Unread",
                (false, false) => "Finished",
            },
            Self::Idle => "Idle",
            Self::Unknown => "Terminal open · No status reported",
            Self::Closed => "Terminal closed",
        }
    }

    pub(super) fn view(self, cx: &Cx) -> Option<Div> {
        let slot = row()
            .debug_selector(move || format!("activity-{}", self.label()))
            .size(px(14.))
            .justify_center()
            .flex_none();
        let dot = div().size(px(8.)).rounded_full();
        Some(match self {
            Self::Working => {
                let arc = icon("spinner").size(px(14.)).text_color(tone(LINK));
                if cx.global::<Preferences>().reduce_motion {
                    slot.child(arc)
                } else {
                    slot.child(arc.with_animation(
                        "working",
                        Animation::new(Duration::from_millis(900)).repeat(),
                        |arc, t| {
                            arc.with_transformation(Transformation::rotate(radians(
                                std::f32::consts::TAU * t,
                            )))
                        },
                    ))
                }
            }
            Self::Waiting => slot.child(dot.bg(tone(WARNING))),
            Self::Result(r) => {
                let color = tone(if r.failed { DANGER } else { SUCCESS });
                slot.child(if r.unread {
                    dot.bg(color)
                } else {
                    dot.border_1().border_color(color)
                })
            }
            Self::Idle | Self::Unknown | Self::Closed => return None,
        })
    }
}
