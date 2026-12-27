//! Everything can be seen, as WCAG AA asks: a contrast of 4.5 for text, and 3 for what shows where
//! something is.

use boomdesign::{Color, DARK, LIGHT, Palette, Theme};

type Rgb = [f64; 3];

fn over(top: Color, below: Rgb) -> Rgb {
    let alpha = f64::from(top.alpha);
    let [_, parts @ ..] = top.rgb.to_be_bytes();
    std::array::from_fn(|i| f64::from(parts[i]) / 255.0 * alpha + below[i] * (1.0 - alpha))
}

fn contrast(one: Rgb, other: Rgb) -> f64 {
    let light = |color: Rgb| {
        let [r, g, b] = color.map(|part| match part <= 0.04045 {
            true => part / 12.92,
            false => ((part + 0.055) / 1.055).powf(2.4),
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
    };
    let (one, other) = (light(one), light(other));
    one.max(other) / one.min(other)
}

#[test]
fn contrast_is_what_wcag_says() {
    assert_eq!(contrast([0.0; 3], [1.0; 3]).round(), 21.0);
    // The lightest gray that is enough on white.
    let gray = Color {
        rgb: 0x767676,
        alpha: 1.0,
    };
    let seen = contrast(over(gray, [0.0; 3]), [1.0; 3]);
    assert!((4.54..4.55).contains(&seen), "{seen}");
}

#[test]
fn everything_can_be_seen() {
    const NOTHING: Color = Color { rgb: 0, alpha: 0.0 };
    for (look, c) in [
        ("light", LIGHT),
        ("dark", DARK),
        ("Aquatic", Palette::of_theme(Theme::AQUATIC)),
        ("Desert", Palette::of_theme(Theme::DESERT)),
        ("Dusk", Palette::of_theme(Theme::DUSK)),
        ("Night sky", Palette::of_theme(Theme::NIGHT_SKY)),
    ] {
        let check = |name: &str, top: Color, below: Rgb, least: f64| {
            let seen = contrast(over(top, below), below);
            assert!(seen >= least, "{name}, {look}: {seen}");
        };
        for surface in [c.window, c.list, c.raised] {
            let surface = over(surface, [0.0; 3]);
            for fill in [NOTHING, c.control, c.hover] {
                let below = over(fill, surface);
                check("text", c.text, below, 4.5);
                check("quiet", c.quiet, below, 4.5);
                check("focus", c.focus, below, 3.0);
            }
            if look != "light" && look != "dark" {
                // A place where files can be dropped.
                let drop = Color {
                    alpha: 0.25,
                    ..c.selected
                };
                check("text on drop", c.text, over(drop, surface), 4.5);
                // Where something is, and where someone is.
                check("outline", c.outline, surface, 3.0);
                check("disabled", c.disabled, surface, 4.5);
                for (name, fill) in [
                    ("selected", c.selected),
                    ("chosen", c.chosen),
                    ("accent", c.accent),
                    ("danger", c.danger),
                ] {
                    check(name, fill, surface, 3.0);
                }
                check("chosen on control", c.chosen, over(c.control, surface), 3.0);
            }
            check("hint", c.hint, surface, 4.5);
            check("error", c.error, surface, 4.5);
            check("good", c.good, surface, 3.0);
            check("edge", c.edge, surface, 3.0);
        }
        for (name, top, below, least) in [
            ("on_selected on selected", c.on_selected, c.selected, 4.5),
            ("on_chosen on chosen", c.on_chosen, c.chosen, 4.5),
            ("on_accent on accent", c.on_accent, c.accent, 4.5),
            ("on_accent on danger", c.on_accent, c.danger, 4.5),
            ("knob on accent", c.knob, c.accent, 3.0),
            ("knob on edge", c.knob, c.edge, 3.0),
        ] {
            check(name, top, over(below, [0.0; 3]), least);
        }
    }
    for (c, look) in [(LIGHT, "light"), (DARK, "dark")] {
        let seen = contrast(over(c.quiet, [0.0; 3]), over(c.selected, [0.0; 3]));
        assert!(seen >= 4.5, "quiet on selected, {look}: {seen}");
    }
}
