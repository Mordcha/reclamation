/// WCAG 2.2 relative contrast. The test screen's text colors live here so a
/// unit test can fail the build if a tone drops under 7:1.
#[derive(Clone, Copy, Debug)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub fn parse(hex: &str) -> Option<Self> {
        let hex = hex.trim().trim_start_matches('#');
        if hex.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(Rgb { r, g, b })
    }
}

fn channel(c: u8) -> f64 {
    let c = f64::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn relative_luminance(color: Rgb) -> f64 {
    0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
}

pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let l1 = relative_luminance(a);
    let l2 = relative_luminance(b);
    let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

#[derive(Clone, Copy, Debug)]
pub struct Tone {
    pub name: &'static str,
    pub fg: &'static str,
    pub bg: &'static str,
    pub min_ratio: f64,
}

/// Locked Paper tokens from LOOK.md. These are the colors on screen.
/// The brief's starting accent, due-soon, and overdue values are darker here
/// because Face locked passing pairs. Do not substitute another palette.
pub fn test_screen_tones() -> &'static [Tone] {
    &[
        Tone {
            name: "main on page",
            fg: "#191919",
            bg: "#FFFFFF",
            min_ratio: 7.0,
        },
        Tone {
            name: "main on card",
            fg: "#191919",
            bg: "#F7F7F5",
            min_ratio: 7.0,
        },
        Tone {
            name: "main on sidebar",
            fg: "#191919",
            bg: "#F3F2EF",
            min_ratio: 7.0,
        },
        Tone {
            name: "main on strip",
            fg: "#191919",
            bg: "#EDECE8",
            min_ratio: 7.0,
        },
        Tone {
            name: "secondary on page",
            fg: "#45443F",
            bg: "#FFFFFF",
            min_ratio: 7.0,
        },
        Tone {
            name: "secondary on card",
            fg: "#45443F",
            bg: "#F7F7F5",
            min_ratio: 7.0,
        },
        Tone {
            name: "secondary on sidebar",
            fg: "#45443F",
            bg: "#F3F2EF",
            min_ratio: 7.0,
        },
        Tone {
            name: "white on accent",
            fg: "#FFFFFF",
            bg: "#124E83",
            min_ratio: 7.0,
        },
        Tone {
            name: "accent on page",
            fg: "#124E83",
            bg: "#FFFFFF",
            min_ratio: 7.0,
        },
        Tone {
            name: "accent on card",
            fg: "#124E83",
            bg: "#F7F7F5",
            min_ratio: 7.0,
        },
        Tone {
            name: "due on card",
            fg: "#6B4600",
            bg: "#F7F7F5",
            min_ratio: 7.0,
        },
        Tone {
            name: "overdue on card",
            fg: "#8E2A17",
            bg: "#F7F7F5",
            min_ratio: 7.0,
        },
        Tone {
            name: "done on card",
            fg: "#1D5C33",
            bg: "#F7F7F5",
            min_ratio: 7.0,
        },
        Tone {
            name: "done on sidebar",
            fg: "#1D5C33",
            bg: "#F3F2EF",
            min_ratio: 7.0,
        },
    ]
}

pub const MIN_TAP_PX: u32 = 48;
pub const BODY_FONT_PX: u32 = 17;

// Referenced by the test screen CSS. Kept here so the numbers have one source.
const _: u32 = MIN_TAP_PX;
const _: u32 = BODY_FONT_PX;

pub fn palette_failures() -> Vec<String> {
    let mut failures = Vec::new();
    for tone in test_screen_tones() {
        let fg = Rgb::parse(tone.fg).expect("fg hex");
        let bg = Rgb::parse(tone.bg).expect("bg hex");
        let ratio = contrast_ratio(fg, bg);
        if ratio < tone.min_ratio {
            failures.push(format!(
                "{} {} on {} is {:.2}:1, need {:.1}:1",
                tone.name, tone.fg, tone.bg, ratio, tone.min_ratio
            ));
        }
    }
    failures
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screen_text_is_at_least_7_to_1() {
        let failures = palette_failures();
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn brief_starting_accents_are_under_7_and_recorded() {
        // Documents why the test screen does not use the brief's raw accents.
        let white = Rgb::parse("#FFFFFF").unwrap();
        let accent = contrast_ratio(Rgb::parse("#155E9C").unwrap(), white);
        let due = contrast_ratio(Rgb::parse("#8A5A00").unwrap(), white);
        let overdue = contrast_ratio(Rgb::parse("#A3341F").unwrap(), white);
        assert!(accent < 7.0 && due < 7.0 && overdue < 7.0);
        assert!(accent > 4.5 && overdue > 4.5);
    }
}
