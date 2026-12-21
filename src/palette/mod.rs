mod font;
mod tokens;
use Token::*;
pub use font::register_code_fonts;
use gpui::{App, Hsla, Rgba, px, rgb};
use gpui_component::{Theme, ThemeMode};
use serde::{Deserialize, Serialize};
use std::sync::{
    LazyLock,
    atomic::{AtomicU32, Ordering},
};
use std::{collections::HashMap, sync::Arc};
pub use tokens::{ALL, ANSI, PRESETS, Token};

#[derive(Default, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Palette {
    pub preset: usize,
    pub overrides: HashMap<String, u32>,
}

// One resolved palette for the app. Terminal reader threads also need the
// current foreground and background when a program asks for them via OSC.
static ACTIVE: LazyLock<[AtomicU32; ALL.len()]> =
    LazyLock::new(|| std::array::from_fn(|i| AtomicU32::new(ALL[i].base(0))));
pub fn value(key: Token) -> u32 {
    ACTIVE[key as usize].load(Ordering::Relaxed)
}
pub fn tone(key: Token) -> Rgba {
    rgb(value(key))
}
pub fn hex(color: u32) -> String {
    format!("#{color:06X}")
}
pub fn parse(input: &str) -> Option<u32> {
    let s = input.trim().strip_prefix('#').unwrap_or(input.trim());
    (s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(s, 16).ok())
        .flatten()
}
pub fn pack(h: Hsla) -> u32 {
    let c = h.to_rgb();
    let byte = |x: f32| (x * 255.).round() as u8;
    u32::from_be_bytes([0, byte(c.r), byte(c.g), byte(c.b)])
}
pub fn harmony(color: u32, angle: f32) -> u32 {
    let mut h = Hsla::from(rgb(color));
    h.h = (h.h + angle / 360.).rem_euclid(1.);
    if h.s < 0.08 {
        h.s = 0.46;
        h.l = h.l.clamp(0.26, 0.78)
    }
    pack(h)
}
impl Palette {
    pub fn get(&self, k: Token) -> u32 {
        self.overrides
            .get(k.id())
            .copied()
            .filter(|v| *v <= 0xffffff)
            .unwrap_or_else(|| k.base(self.preset))
    }
    pub fn set(&mut self, k: Token, v: u32) {
        if v == k.base(self.preset) {
            self.overrides.remove(k.id());
        } else {
            self.overrides.insert(k.id().into(), v);
        }
    }
    pub fn apply(&self, family: &'static str, cx: &mut App) {
        for &key in ALL {
            ACTIVE[key as usize].store(self.get(key), Ordering::Relaxed)
        }
        Theme::change(
            if Hsla::from(tone(BG)).l > 0.5 {
                ThemeMode::Light
            } else {
                ThemeMode::Dark
            },
            None,
            cx,
        );
        let family = font::code_family(family, cx.text_system());
        let t = Theme::global_mut(cx);
        t.font_size = px(13.);
        t.mono_font_family = family.into();
        t.mono_font_size = px(13.);
        let c = &mut t.colors;
        macro_rules! bind {($($k:ident => $($field:ident),+;)*)=>{$($(c.$field=tone($k).into();)+)*};}
        bind! {
            BG=>background,list;
            INK=>foreground,popover_foreground,list_active_border,accent_foreground,secondary_foreground;
            MUTED=>muted_foreground,scrollbar_thumb_hover;
            EDGE=>input,border,scrollbar_thumb;
            RAISED=>muted,secondary,list_even,list_head;
            MENU=>popover;
            SELECTED=>list_active,secondary_active;
            HOVER=>list_hover,secondary_hover,accent;
            LINK=>ring,link,link_hover,link_active,info,blue;
            SELECTION=>selection;
            CARET=>caret;
            ACCENT=>primary,primary_hover,primary_active,slider_bar;
            ON_ACCENT=>primary_foreground,slider_thumb;
            SUCCESS=>success,green;
            DANGER=>danger,red;
            WARNING=>warning,yellow;
            CYAN=>cyan;
        }
        let theme = Arc::make_mut(&mut t.highlight_theme);
        let h = &mut theme.style;
        h.editor_background = Some(tone(EDITOR).into());
        h.editor_foreground = Some(tone(CODE).into());
        h.editor_active_line = Some(tone(ACTIVE_LINE).into());
        h.editor_line_number = Some(tone(NUMBER_LINE).into());
        h.editor_active_line_number = Some(tone(ACTIVE_NUMBER).into());
        h.status = Default::default();
        let style = |k| serde_json::from_value(serde_json::json!({"color":hex(value(k))})).ok();
        let s = &mut h.syntax;
        macro_rules! syntax {($($k:ident => $($field:ident),+;)*)=>{$($(s.$field=style($k);)+)*};}
        syntax! {
            KEYWORD=>keyword,preproc,tag_doctype;
            VARIABLE=>variable,embedded;
            PROPERTY=>property,label;
            TAG=>tag;
            CONSTANT=>constant,variable_special;
            BOOLEAN=>boolean;
            TYPE=>type_,enum_,variant;
            JSX_CLIENT=>primary;
            JSX_NATIVE=>hint;
            FUNCTION=>function;
            CONSTRUCTOR=>constructor;
            ATTRIBUTE=>attribute;
            OPERATOR=>operator;
            STRING=>string,string_regex,string_special,string_special_symbol,text_literal;
            ESCAPE=>string_escape;
            NUMBER=>number;
            COMMENT=>comment,comment_doc,predictive;
            PUNCTUATION=>punctuation,punctuation_bracket,punctuation_delimiter,punctuation_list_marker,punctuation_special;
            LINK=>link_text,link_uri;
            CODE=>title,emphasis,emphasis_strong;
        }
        cx.refresh_windows();
    }
}

pub fn contrast(a: u32, b: u32) -> f32 {
    fn luminance(c: u32) -> f32 {
        let channel = |x: u8| {
            let f = x as f32 / 255.;
            if f <= 0.04045 {
                f / 12.92
            } else {
                ((f + 0.055) / 1.055).powf(2.4)
            }
        };
        let [_, r, g, b] = c.to_be_bytes();
        0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
    }
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::{
        ACCENT, ALL, BG, COMMENT, EDITOR, INK, KEYWORD, Palette, STRING, contrast, harmony, hex,
        parse,
    };
    #[test]
    fn color_input_and_wheel() {
        assert_eq!(parse(" #0fAa29 "), Some(0x0faa29));
        for s in ["#invalid", "ff", "1234567", "+12345"] {
            assert_eq!(parse(s), None)
        }
        assert_eq!(harmony(0xff0000, 120.), 0x00ff00);
        assert_eq!(harmony(0xff0000, -120.), 0x0000ff);
        assert_eq!(harmony(0xff0000, 180.), 0x00ffff);
        assert!((contrast(0, 0xffffff) - 21.).abs() < 0.0001);
    }
    #[test]
    fn small_text_and_control_contrast() {
        use super::Token::*;
        for preset in 0..4 {
            let check = |a: super::Token, b: super::Token, min: f32| {
                let ratio = contrast(a.base(preset), b.base(preset));
                assert!(ratio >= min, "{a:?}/{b:?} in {preset}: {ratio}");
            };
            for bg in [EDITOR, ADDED, REMOVED, MODIFIED] {
                check(COMMENT, bg, 4.5);
            }
            for bg in [BG, SELECTED, RAISED, HOVER] {
                check(CHECK_EDGE, bg, 3.);
            }
            check(NUMBER_LINE, EDITOR, 4.5);
            check(ON_ACCENT, AVATAR, 4.5);
            check(ON_ACCENT, ACCENT, 4.5);
        }
    }
    #[test]
    fn presets_and_overrides_round_trip() {
        for preset in 0..4 {
            let mut p = Palette {
                preset,
                ..Default::default()
            };
            for &k in ALL {
                assert_eq!(parse(&hex(p.get(k))), Some(p.get(k)))
            }
            assert!(contrast(p.get(INK), p.get(BG)) >= 7.);
            for k in [KEYWORD, STRING, COMMENT] {
                assert!(
                    contrast(p.get(k), p.get(EDITOR)) >= 4.5,
                    "{k:?} in {preset}"
                )
            }
            p.set(ACCENT, 0x1457ab);
            let restored: Palette =
                serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
            assert_eq!(restored.get(ACCENT), 0x1457ab);
            p.set(ACCENT, ACCENT.base(preset));
            assert!(p.overrides.is_empty());
        }
    }
}
