use super::*;
use serde::{Deserialize, Serialize};
use std::sync::{
    LazyLock,
    atomic::{AtomicU32, Ordering},
};

pub const PRESETS: [&str; 4] = ["Graphite", "Dusk", "Grove", "Paper"];

// Each row defines one editable color and its value in each preset.
// Keep the id independent of the visible label so renamed labels retain overrides.
macro_rules! palette {
    ($($group:literal => [$($id:ident: $name:literal,$a:literal,$b:literal,$c:literal,$d:literal;) +])+) => {
        #[allow(non_camel_case_types,clippy::upper_case_acronyms)]
        #[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)]
        pub enum Token {$($($id,)+)+}
        use Token::*;
        pub const ALL:&[Token]=&[$($($id,)+)+];
        impl Token {
            pub fn name(self)->&'static str{match self{$($($id=>$name,)+)+}}
            pub fn group(self)->&'static str{match self{$($($id=>$group,)+)+}}
            pub fn id(self)->&'static str{match self{$($($id=>stringify!($id),)+)+}}
            pub fn base(self,preset:usize)->u32{
                (match self{$($($id=>[$a,$b,$c,$d],)+)+})[preset.min(3)]
            }
        }
    }
}
palette! {
"Interface"=>[
 ACCENT:"Accent",0x5e6ad2,0x765ac7,0x267963,0x515ac2;
 ON_ACCENT:"On accent",0xffffff,0xffffff,0xffffff,0xffffff;
 FRAME:"Window",0x0b0b0d,0x10111c,0x0b1210,0xeff0f3;
 BG:"Panel",0x121212,0x171929,0x101b18,0xffffff;
 LINE:"Divider",0x212123,0x282c42,0x23312b,0xe3e4ea;
 RAISED:"Raised surface",0x1b1b1d,0x1d2032,0x192720,0xf7f8fa;
 MENU:"Menus and groups",0x222224,0x262940,0x21342c,0xffffff;
 EDGE:"Control border",0x363639,0x40435f,0x40554a,0xd7d9e1;
 HOVER:"Hover",0x252527,0x30324a,0x293d35,0xedeef3;
 SELECTED:"Selected row",0x323236,0x404161,0x324f44,0xdfe2f5;
 INK:"Text",0xe7e7e9,0xedeaff,0xe6f4ea,0x202129;
 MUTED:"Secondary text",0xa2a2a7,0xb5b3cf,0xa0bcaf,0x595c6a;
 ICON:"Icons",0xababaf,0xc0bcdc,0xb6cfc2,0x585a69;
 LINK:"Links and focus",0x9da6ff,0xc4a6ff,0x74deba,0x414cb8;
 SCRIM:"Backdrop",0x000000,0x070817,0x030907,0x363746;
 AVATAR:"Project badge",0xc56533,0x7555bb,0x277355,0xb1552f;
 SUCCESS:"Success",0x64bf94,0x97e2bd,0x81dca3,0x206a48;
 WARNING:"Warning",0xeabb69,0xf3cb8b,0xeec47c,0x895003;
 DANGER:"Error",0xf18a87,0xff91b7,0xff988b,0xb12e45;
]
"Editor"=>[
 EDITOR:"Editor background",0x121212,0x171929,0x101b18,0xffffff;
 CODE:"Plain text",0xd7d8df,0xe2e1f3,0xdde8df,0x282932;
 CARET:"Caret",0xe8e8ed,0xe3cbff,0x92eabd,0x292a37;
 SELECTION:"Text selection",0x343b68,0x454674,0x285846,0xcbd6ff;
 ACTIVE_LINE:"Active line",0x1b1b1e,0x22253a,0x1a2923,0xf2f4fb;
 NUMBER_LINE:"Line numbers",0x797980,0x8688a7,0x799486,0x777a88;
 ACTIVE_NUMBER:"Active number",0xe7e7e9,0xf0e3ff,0xe6f4ea,0x26293a;
]
"Syntax"=>[
 KEYWORD:"Keywords",0xc2a2fa,0xdba2ff,0xf0a486,0x7331ac;
 STRING:"Strings",0x99cc9d,0xb5db94,0xa5d592,0x217451;
 NUMBER:"Numbers",0xeeaf79,0xffb58f,0xecc778,0xa24908;
 COMMENT:"Comments",0x848691,0x9295b3,0x88aa96,0x62697b;
 FUNCTION:"Functions",0x88baff,0x83caff,0x76cebe,0x1759ae;
 TYPE:"Types",0x7bc7cb,0x7edace,0x99c6ff,0x09636c;
 VARIABLE:"Variables",0xdadbe2,0xe3e0f6,0xe2e6df,0x272d43;
 PROPERTY:"Properties",0xec9eba,0xf7acc7,0xf1b7a5,0xa82f64;
 OPERATOR:"Operators",0xb7bac4,0xc8bee3,0xb1c7bd,0x494f65;
 PUNCTUATION:"Punctuation",0xabadb7,0xbfb8da,0xb3cdbf,0x555c71;
 TAG:"Tags",0x72cdb8,0x7fdfc5,0x79dba5,0x0d6a64;
 CONSTANT:"Constants",0xeba2cb,0xffb3d3,0xf4c593,0xa13654;
 BOOLEAN:"Booleans",0xf0b180,0xffad98,0xe9c17b,0xa84b0e;
 CONSTRUCTOR:"Constructors",0x89b3fa,0x89c7ff,0x86cdb7,0x224dae;
 ATTRIBUTE:"Attributes",0xe4c187,0xd9c38b,0xbacef6,0x855322;
 ESCAPE:"String escapes",0xf0c78a,0xf5c580,0xe9ba7c,0xa4510d;
]
"Git"=>[
 ADDED:"Added lines",0x193027,0x203833,0x193c29,0xddf5e4;
 REMOVED:"Removed lines",0x392225,0x412739,0x422924,0xffe6e9;
 MODIFIED:"Modified lines",0x202c42,0x2a3050,0x1d3940,0xe6edff;
 LANE1:"Graph 1",0x58b2bd,0x8fc7ff,0x73c7b5,0x127e92;
 LANE2:"Graph 2",0xd69c65,0xeeb186,0xe8c26e,0x99531f;
 LANE3:"Graph 3",0xa48ad7,0xce97ec,0xb59be8,0x7653bb;
 LANE4:"Graph 4",0x7abb7a,0x94cf9f,0x95d296,0x32854e;
 LANE5:"Graph 5",0xda85a1,0xf68fbd,0xe69190,0xab4264;
]
"File icons"=>[
 REACT:"React",0x548af7,0x88b8ff,0x6dadf9,0x366acc;
 TS:"TypeScript",0x76adf5,0x8db4ff,0x7bb2ee,0x3466b9;
 JS:"JavaScript",0xe0bf71,0xf0cd91,0xdfc280,0x946810;
 CSS:"Stylesheets",0x8d99ef,0xa6a0fa,0x6ab5cc,0x365fab;
 JSON:"JSON",0xb78af2,0xc599fb,0xd8adfd,0x7443ad;
 RUST:"Rust",0xdb906d,0xf1ad88,0xe29d77,0xab5334;
 MARKUP:"HTML and Swift",0xe79273,0xf4ad91,0xe79978,0xa14931;
 WEB:"Vue and tables",0x71bf9e,0x89d7b8,0x7bcd99,0x1d785c;
 GO_LANG:"Go and containers",0x70c2ce,0x8ddcec,0x78cab7,0x1a7281;
 PYTHON:"Python",0x86b9ec,0x9cbfee,0x8ccaca,0x315e9d;
 SHELL_ICON:"Shell and tests",0x98c58a,0xade0ab,0xb5d695,0x48782f;
 DOC_ICON:"Documents",0xb2b7c5,0xbebed9,0xbad1c5,0x525b78;
 CONFIG_ICON:"Configuration",0xb5a998,0xd3c5b6,0xbcc4a1,0x76604a;
 MEDIA_ICON:"Media",0xd399c2,0xecabd3,0xe2a9bf,0x923678;
 SQLITE:"SQL and databases",0x70b0ff,0x80befe,0x78b5f6,0x2f63ad;
]
"Terminal"=>[
 TERM_BG:"Background",0x121212,0x171929,0x101b18,0xffffff;
 TERM_FG:"Text",0xd7d8df,0xe2e1f3,0xdde8df,0x282932;
 BLACK:"Black",0x26282a,0x292b43,0x263e34,0x1c1c24;
 RED:"Red",0xf56c75,0xf989ab,0xff958b,0xb62f47;
 GREEN:"Green",0x86c783,0xa1dea4,0x87d2a3,0x227647;
 YELLOW:"Yellow",0xe5c07b,0xf0cd91,0xf3ca87,0x925611;
 BLUE:"Blue",0x65a6ff,0x92bfff,0x7bb6ff,0x1f59bc;
 MAGENTA:"Magenta",0xc792ea,0xd4a0fa,0xd6a2ff,0x883bab;
 CYAN:"Cyan",0x55c4bd,0x84e3e3,0x70dbcc,0x09686f;
 WHITE:"White",0xbcbec4,0xe0ddec,0xcbded2,0x646470;
 BRIGHT_BLACK:"Bright black",0x80848c,0x9297b2,0x89a092,0x737886;
 BRIGHT_RED:"Bright red",0xff8796,0xffa4c4,0xfba69e,0xcb3147;
 BRIGHT_GREEN:"Bright green",0xa9db88,0xb7efa8,0xa5efba,0x158451;
 BRIGHT_YELLOW:"Bright yellow",0xffd787,0xffdfa9,0xffde9d,0xa66107;
 BRIGHT_BLUE:"Bright blue",0x87bfff,0xb1caff,0xa6ceff,0x2961ce;
 BRIGHT_MAGENTA:"Bright magenta",0xd7afff,0xebbbff,0xebbfff,0x9445cc;
 BRIGHT_CYAN:"Bright cyan",0x87dfdf,0xa1f2eb,0x93f1e5,0x047a85;
 BRIGHT_WHITE:"Bright white",0xeeeeee,0xf4f3ff,0xf0fff5,0x878893;
]
}
pub const ANSI: [Token; 16] = [
    BLACK,
    RED,
    GREEN,
    YELLOW,
    BLUE,
    MAGENTA,
    CYAN,
    WHITE,
    BRIGHT_BLACK,
    BRIGHT_RED,
    BRIGHT_GREEN,
    BRIGHT_YELLOW,
    BRIGHT_BLUE,
    BRIGHT_MAGENTA,
    BRIGHT_CYAN,
    BRIGHT_WHITE,
];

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
            VARIABLE=>variable,embedded,primary;
            PROPERTY=>property,label;
            TAG=>tag;
            CONSTANT=>constant,variable_special;
            BOOLEAN=>boolean;
            TYPE=>type_,enum_,variant;
            FUNCTION=>function;
            CONSTRUCTOR=>constructor;
            ATTRIBUTE=>attribute;
            OPERATOR=>operator;
            STRING=>string,string_regex,string_special,string_special_symbol,text_literal;
            ESCAPE=>string_escape;
            NUMBER=>number;
            COMMENT=>comment,comment_doc,hint,predictive;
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
