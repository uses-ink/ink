use std::collections::BTreeMap;

use model::{Look, Tint};
use strum::VariantArray;

use super::Sheets;

/// The colours a look declares by hand, by variable. Those of the browser, which `plain` uses, it has chosen to
/// be read; a mix with one of them is not known here.
type Colours = BTreeMap<String, [f64; 3]>;

fn colours(root: &str) -> Colours {
    let declared = root.split(['{', ';']).filter_map(|line| line.trim().strip_prefix("--")?.split_once(':'));
    let hex = |text: &str| {
        let digits = text.trim().strip_prefix('#').filter(|digits| digits.len() == 6)?;
        let part = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok().map(|part| f64::from(part) / 255.0);
        Some([part(0)?, part(2)?, part(4)?])
    };
    declared.filter_map(|(name, value)| Some((name.trim().to_owned(), hex(value)?))).collect()
}

/// The colours of a look in light, then in dark, which only says what differs.
fn schemes(look: Look) -> [Colours; 2] {
    let sheet = Sheets::own(look);
    let mut roots = sheet.split(":root").skip(1).map(|rest| colours(&rest[..rest.find('}').unwrap()]));
    let light = roots.next().unwrap();
    let mut dark = light.clone();
    dark.extend(roots.next().unwrap_or_default());
    [light, dark]
}

/// The contrast of two colours as WCAG 2 defines it, from 1 to 21.
fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
    let light = |colour: [f64; 3]| {
        let linear = colour.map(|part| if part <= 0.04045 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) });
        0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2] + 0.05
    };
    let (a, b) = (light(a), light(b));
    a.max(b) / a.min(b)
}

#[test]
fn every_text_of_every_look_can_be_read() {
    let mut checked = 0;
    let mut faint = Vec::new();
    for look in Look::VARIANTS {
        for (scheme, colours) in ["light", "dark"].into_iter().zip(schemes(*look)) {
            let texts = colours.iter().filter(|(name, _)| {
                name.starts_with("code-") && *name != "code-bg" || ["fg", "muted", "link"].contains(&name.as_str())
            });
            for (name, text) in texts {
                for ground in ["bg", "code-bg"] {
                    // Words in code are only ever on the ground of code.
                    if ground == "bg" && name.starts_with("code-") {
                        continue;
                    }
                    let Some(behind) = colours.get(ground) else { continue };
                    let found = contrast(*text, *behind);
                    checked += 1;
                    if found < 4.5 {
                        faint.push(format!("{look} {scheme}: --{name} on --{ground} is {found:.2}, under 4.5"));
                    }
                }
            }
        }
    }
    assert!(faint.is_empty(), "{}", faint.join("\n"));
    assert!(checked > 60, "only {checked} pairs were found in the sheets");
}

#[test]
fn contrast_is_what_wcag_says() {
    assert!((contrast([0.0; 3], [1.0; 3]) - 21.0).abs() < 1e-9);
    let grey = colours("--a: #777777; --b: #ffffff");
    assert!(contrast(grey["a"], grey["b"]) < 4.5, "the well-known grey that just fails");
}

#[test]
fn the_words_for_a_picture_can_be_read_in_its_box() {
    let share = 0.3;
    assert_eq!(
        Sheets::structure().matches("30%,var(--bg)").count(),
        Tint::VARIANTS.len(),
        "the share of the tint moved"
    );
    for look in Look::VARIANTS {
        for colours in schemes(*look) {
            let Some((text, ground)) = colours.get("fg").zip(colours.get("bg")) else { continue };
            for tint in Tint::VARIANTS {
                let tinted = tint.rgb().map(|part| f64::from(part) / 255.0);
                let mixed = [0, 1, 2].map(|at| tinted[at] * share + ground[at] * (1.0 - share));
                let found = contrast(*text, mixed);
                assert!(found >= 4.5, "{look}: --fg on {tint} is {found:.2}, under 4.5");
            }
        }
    }
}
