//! The colors, sizes and times that boomzip and boomrust share. `design.md` says when to use
//! which, and `tests/page.rs` checks that it has the same values.
//!
//! These are plain numbers. Each app turns them into what its version of GPUI wants.
#![no_std]
#![forbid(unsafe_code)]

use core::time::Duration;

/// Text: notes and columns, everything else, the title of a sheet or page, and one line on a
/// start screen.
pub const SMALL: f32 = 12.0;
pub const BODY: f32 = 13.0;
pub const TITLE: f32 = 16.0;
pub const HERO: f32 = 20.0;

/// Corners: check marks, what lies in a control, controls and rows, and cards.
pub const MARK_CORNER: f32 = 4.0;
pub const INNER_CORNER: f32 = 6.0;
pub const CORNER: f32 = 8.0;
pub const CARD_CORNER: f32 = 12.0;

/// Heights: everything that can be pressed, the quiet buttons that are only text, and the bar at
/// the top of a window.
pub const CONTROL: f32 = 32.0;
pub const SMALL_CONTROL: f32 = 24.0;
pub const BAR: f32 = 52.0;

/// Icons: next to small text, in controls, before a message or a tool in a list of tools, and in an
/// empty place.
pub const TINY_ICON: f32 = 12.0;
pub const ICON: f32 = 16.0;
pub const STATUS_ICON: f32 = 20.0;
pub const EMPTY_ICON: f32 = 32.0;

/// The space between and inside of things. 1 is for borders and right beside them, and 6
/// only evens out a ring.
pub const SPACES: [f32; 9] = [1.0, 2.0, 4.0, 6.0, 8.0, 12.0, 16.0, 20.0, 24.0];

/// How long a movement takes: only fading in, coming up, going to the side, and growing.
pub const FADE: Duration = Duration::from_millis(200);
pub const RISE: Duration = Duration::from_millis(240);
pub const SLIDE: Duration = Duration::from_millis(260);
pub const GROW: Duration = Duration::from_millis(600);

/// The two ends of the blue in the app icons. What is drawn on it is white.
pub const BRAND: [u32; 2] = [0x5b9bff, 0x2360e0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    /// As in `0xrrggbb`.
    pub rgb: u32,
    /// From 0, which can't be seen, to 1.
    pub alpha: f32,
}

const fn solid(rgb: u32) -> Color {
    Color { rgb, alpha: 1.0 }
}

/// What lies over something else and lets it through.
const fn veil(rgb: u32, alpha: f32) -> Color {
    Color { rgb, alpha }
}

const NOTHING: Color = veil(0, 0.0);

/// The colors of a contrast theme of Windows, each as in `0xrrggbb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    /// `COLOR_WINDOW`
    pub ground: u32,
    /// `COLOR_WINDOWTEXT`
    pub text: u32,
    /// `COLOR_HIGHLIGHT`
    pub marked: u32,
    /// `COLOR_HIGHLIGHTTEXT`
    pub on_marked: u32,
    /// `COLOR_GRAYTEXT`
    pub gray: u32,
}

impl Theme {
    const fn new([ground, text, marked, on_marked, gray]: [u32; 5]) -> Self {
        Self {
            ground,
            text,
            marked,
            on_marked,
            gray,
        }
    }

    /// The four that come with Windows 11, for tests.
    pub const AQUATIC: Self = Self::new([0x202020, 0xffffff, 0x8ee3f0, 0x263b50, 0xa6a6a6]);
    pub const DESERT: Self = Self::new([0xfffaef, 0x3d3d3d, 0x903909, 0xfff5e3, 0x676767]);
    pub const DUSK: Self = Self::new([0x2d3236, 0xffffff, 0xa1bfde, 0x212d3b, 0xa6a6a6]);
    pub const NIGHT_SKY: Self = Self::new([0x000000, 0xffffff, 0xd6b4fd, 0x2b2b2b, 0xa6a6a6]);
}

macro_rules! palette {
    ($($(#[$about:meta])* $role:ident: $light:expr, $dark:expr;)*) => {
        /// Everything a window is painted with.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Palette {
            $($(#[$about])* pub $role: Color,)*
        }

        pub const LIGHT: Palette = Palette { $($role: $light,)* };
        pub const DARK: Palette = Palette { $($role: $dark,)* };

        impl Palette {
            /// The names of all roles, in the order of `colors`.
            pub const ROLES: &[&str] = &[$(stringify!($role),)*];

            pub fn colors(&self) -> impl Iterator<Item = Color> {
                [$(self.$role,)*].into_iter()
            }
        }
    };
}

palette! {
    /// Behind the bars, and behind a picture that is edited.
    window: solid(0xf6f6f8), solid(0x1f1f23);
    /// Behind content and in text fields.
    list: solid(0xffffff), solid(0x18181b);
    /// Cards, menus, sheets and panels, which lie above the rest.
    raised: solid(0xffffff), solid(0x2a2a30);
    text: solid(0x18181b), solid(0xf4f4f6);
    quiet: solid(0x5a5a64), solid(0xb8b8c2);
    /// What an empty field says about itself.
    hint: solid(0x5a5a64), solid(0xb8b8c2);
    /// Text and icons of what can't be used now.
    disabled: veil(0x18181b, 0.4), veil(0xf4f4f6, 0.4);
    /// See-through, like `hover` and `line`, so that they look the same on all surfaces.
    control: veil(0x18181b, 0.07), veil(0xffffff, 0.10);
    hover: veil(0x18181b, 0.12), veil(0xffffff, 0.14);
    /// Between areas and around cards.
    line: veil(0x18181b, 0.12), veil(0xffffff, 0.13);
    /// Around what can be filled in, so that it is easy to see.
    edge: solid(0x8a8a96), solid(0x777784);
    /// Around what `control` fills, where that alone would be too faint.
    outline: NOTHING, NOTHING;
    /// The one of several choices that is on.
    chosen: solid(0xffffff), solid(0x63636f);
    on_chosen: solid(0x18181b), solid(0xf4f4f6);
    accent: solid(0x2563eb), solid(0x2f6feb);
    on_accent: solid(0xffffff), solid(0xffffff);
    /// The knob of a switch, on `accent` and on `edge`.
    knob: solid(0xffffff), solid(0xffffff);
    /// Around what the keyboard would press.
    focus: solid(0x2563eb), solid(0x7db0ff);
    selected: solid(0xdce8fe), solid(0x233a66);
    /// Text and icons on `selected`.
    on_selected: solid(0x18181b), solid(0xf4f4f6);
    error: solid(0xb3261e), solid(0xff8a80);
    /// For buttons that take something away.
    danger: solid(0xc62828), solid(0xc93a34);
    good: solid(0x15803d), solid(0x4ade80);
}

impl Palette {
    pub const fn of(is_dark: bool) -> Self {
        if is_dark { DARK } else { LIGHT }
    }

    /// For a contrast theme of Windows, with only its own colors.
    pub const fn of_theme(theme: Theme) -> Self {
        let Theme {
            ground,
            text,
            marked,
            on_marked,
            gray,
        } = theme;
        Self {
            window: solid(ground),
            list: solid(ground),
            raised: solid(ground),
            text: solid(text),
            quiet: solid(text),
            hint: solid(gray),
            disabled: solid(gray),
            control: veil(text, 0.10),
            hover: veil(text, 0.20),
            line: solid(text),
            edge: solid(text),
            outline: solid(text),
            chosen: solid(marked),
            on_chosen: solid(on_marked),
            accent: solid(marked),
            on_accent: solid(on_marked),
            knob: solid(ground),
            focus: solid(marked),
            selected: solid(marked),
            on_selected: solid(on_marked),
            error: solid(text),
            danger: solid(marked),
            good: solid(text),
        }
    }
}
