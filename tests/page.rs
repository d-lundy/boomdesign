//! `design.md` and the code have the same values.

use boomdesign::{self as design, Color, DARK, LIGHT, Palette, Theme};

const PAGE: &str = include_str!("../design.md");

/// The cells of the rows of the table with these headings.
fn table(headings: &str) -> Vec<Vec<&'static str>> {
    let mut lines = PAGE.lines().skip_while(|line| *line != headings).skip(2);
    let rows: Vec<Vec<_>> = lines
        .by_ref()
        .map_while(|line| line.strip_prefix('|')?.strip_suffix('|'))
        .map(|line| line.split('|').map(str::trim).collect())
        .collect();
    assert!(!rows.is_empty(), "no table with {headings}");
    rows
}

/// Reads "`2563eb`", "`18181b` at 7%", "white at 10%" and "none".
fn color(cell: &str) -> Color {
    if cell == "none" {
        return Color { rgb: 0, alpha: 0.0 };
    }
    let (rgb, percent) = cell.split_once(" at ").unwrap_or((cell, "100%"));
    let rgb = if rgb == "white" {
        "ffffff"
    } else {
        rgb.trim_matches('`')
    };
    assert_eq!(rgb.len(), 6, "{cell}");
    let percent: u8 = percent.strip_suffix('%').unwrap().parse().unwrap();
    Color {
        rgb: u32::from_str_radix(rgb, 16).unwrap(),
        alpha: f32::from(percent) / 100.0,
    }
}

#[test]
fn colors() {
    let rows = table("| Role | Light | Dark | For |");
    let roles: Vec<_> = rows.iter().map(|row| row[0].trim_matches('`')).collect();
    assert_eq!(roles, Palette::ROLES);
    for (column, palette) in [(1, LIGHT), (2, DARK)] {
        for (row, really) in rows.iter().zip(palette.colors()) {
            assert_eq!(color(row[column]), really, "{}", row[0]);
        }
    }
}

#[test]
fn contrast_themes() {
    // All differ, so that none can be mistaken for another.
    let palette = Palette::of_theme(Theme {
        ground: 1,
        text: 2,
        marked: 3,
        on_marked: 4,
        gray: 5,
    });
    let mut said = Vec::new();
    for row in table("| From the theme | Roles |") {
        let (from, alpha) = match row[0].split_once(" at ") {
            Some((from, "10%")) => (from, 0.1),
            Some((from, "20%")) => (from, 0.2),
            Some(_) => panic!("{}", row[0]),
            None => (row[0], 1.0),
        };
        let names = ["ground", "text", "marked", "on marked", "gray"];
        let rgb = 1 + names.iter().position(|name| *name == from).unwrap() as u32;
        let roles = row[1].split(", ").map(|role| role.trim_matches('`'));
        said.extend(roles.map(|role| (role, Color { rgb, alpha })));
    }
    let mut really: Vec<_> = Palette::ROLES
        .iter()
        .copied()
        .zip(palette.colors())
        .collect();
    said.sort_by_key(|(role, _)| *role);
    really.sort_by_key(|(role, _)| *role);
    assert_eq!(said, really);
}

#[test]
fn brand() {
    let [from, to] = design::BRAND;
    let said = format!("The brand gradient goes from `{from:06x}` to `{to:06x}`.");
    assert!(PAGE.contains(&said), "{said}");
}

#[test]
fn text_sizes() {
    let said: Vec<_> = table("| Name | Size | Weight | For |")
        .iter()
        .map(|row| (row[0].trim_matches('`'), row[1].parse().unwrap()))
        .collect();
    let really = [
        ("SMALL", design::SMALL),
        ("BODY", design::BODY),
        ("TITLE", design::TITLE),
        ("HERO", design::HERO),
    ];
    assert_eq!(said, really);
}

#[test]
fn sizes() {
    let rows = table("| What | Values |");
    let values = |what: &str| rows.iter().find(|row| row[0] == what).unwrap()[1];
    // Each named one is written as "`CORNER` 8 buttons, fields".
    let named = |what: &str| -> Vec<(&str, f32)> {
        let parts = values(what).split('`').skip(1).collect::<Vec<_>>();
        let pairs = parts.chunks(2);
        pairs
            .map(|pair| {
                (
                    pair[0],
                    pair[1].split_whitespace().next().unwrap().parse().unwrap(),
                )
            })
            .collect()
    };
    assert_eq!(
        named("Corners"),
        [
            ("MARK_CORNER", design::MARK_CORNER),
            ("INNER_CORNER", design::INNER_CORNER),
            ("CORNER", design::CORNER),
            ("CARD_CORNER", design::CARD_CORNER),
        ]
    );
    assert_eq!(
        named("Heights"),
        [
            ("CONTROL", design::CONTROL),
            ("SMALL_CONTROL", design::SMALL_CONTROL),
            ("BAR", design::BAR),
        ]
    );
    assert_eq!(
        named("Icons"),
        [
            ("TINY_ICON", design::TINY_ICON),
            ("ICON", design::ICON),
            ("STATUS_ICON", design::STATUS_ICON),
            ("EMPTY_ICON", design::EMPTY_ICON),
        ]
    );
    let spaces = values("Space").split_once('.').unwrap().0;
    let spaces: Vec<f32> = spaces
        .split(", ")
        .map(|size| size.parse().unwrap())
        .collect();
    assert_eq!(spaces, design::SPACES);
}

#[test]
fn times() {
    let said: Vec<_> = table("| Name | Time | For |")
        .iter()
        .map(|row| (row[0].trim_matches('`'), row[1].to_owned()))
        .collect();
    let really = [
        ("FADE", design::FADE),
        ("RISE", design::RISE),
        ("SLIDE", design::SLIDE),
        ("GROW", design::GROW),
    ]
    .map(|(name, time)| (name, format!("{} ms", time.as_millis())));
    assert_eq!(said, really);
}
