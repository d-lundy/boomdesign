//! Everything can be seen, as WCAG AA asks: a contrast of 4.5 for text, and 3 for what shows where
//! something is.

use boomdesign::{Color, DARK, LIGHT};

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
    for (look, c) in [("light", LIGHT), ("dark", DARK)] {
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
            check("error", c.error, surface, 4.5);
            check("good", c.good, surface, 3.0);
            check("edge", c.edge, surface, 3.0);
        }
        for (name, top, below, least) in [
            ("text on selected", c.text, c.selected, 4.5),
            ("quiet on selected", c.quiet, c.selected, 4.5),
            ("text on chosen", c.text, c.chosen, 4.5),
            ("on_accent on accent", c.on_accent, c.accent, 4.5),
            ("on_accent on danger", c.on_accent, c.danger, 4.5),
            ("knob on accent", c.knob, c.accent, 3.0),
            ("knob on edge", c.knob, c.edge, 3.0),
        ] {
            check(name, top, over(below, [0.0; 3]), least);
        }
    }
}
