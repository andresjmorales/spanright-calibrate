//! Overlay colors. The user picks two line colors and a background; everything
//! else (frames, labels, instructions) is shaded from the background so it stays
//! readable whatever they pick. Shared by the Windows and Linux overlays.

use serde::Serialize;

pub type Rgb = [u8; 3];

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct OverlayColors {
    pub line1: Rgb,
    pub line2: Rgb,
    /// Background of the two monitors being calibrated.
    pub background: Rgb,
    /// Background of every other monitor.
    pub inactive: Rgb,
    pub frame: Rgb,
    /// Monitor name in the middle of the screen; dim so it doesn't distract.
    pub label: Rgb,
    /// Instructions.
    pub text: Rgb,
}

impl OverlayColors {
    pub fn new([line1, line2]: [Rgb; 2], background: Rgb) -> Self {
        let dark = contrast(background, WHITE) >= contrast(background, BLACK);
        let ink = if dark { WHITE } else { BLACK };
        Self {
            line1,
            line2,
            background,
            inactive: mix(background, BLACK, if dark { 0.5 } else { 0.15 }),
            frame: shade(background, ink, 1.6),
            label: shade(background, ink, 2.4),
            text: shade(background, ink, 7.0),
        }
    }
}

const BLACK: Rgb = [0; 3];
const WHITE: Rgb = [255; 3];

/// The color closest to `from`, on the way to `ink`, that reaches `target`
/// contrast against `from`. Plain `ink` if nothing does.
fn shade(from: Rgb, ink: Rgb, target: f64) -> Rgb {
    (1..=100)
        .map(|i| mix(from, ink, i as f64 / 100.0))
        .find(|&c| contrast(from, c) >= target)
        .unwrap_or(ink)
}

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    std::array::from_fn(|i| (a[i] as f64 + (b[i] as f64 - a[i] as f64) * t).round() as u8)
}

/// WCAG contrast ratio, from 1 (same luminance) to 21 (black on white).
fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn luminance(c: Rgb) -> f64 {
    let [r, g, b] = c.map(|v| {
        let v = v as f64 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_readable_on_any_background() {
        for r in (0..=255).step_by(51) {
            for g in (0..=255).step_by(51) {
                for b in (0..=255).step_by(51) {
                    let bg = [r as u8, g as u8, b as u8];
                    let c = OverlayColors::new([BLACK, WHITE], bg);
                    assert!(contrast(bg, c.text) >= 4.5, "text on {bg:?}: {:?}", c.text);
                    assert!(contrast(bg, c.label) >= 2.4, "label on {bg:?}: {:?}", c.label);
                    assert!(contrast(bg, c.frame) >= 1.6, "frame on {bg:?}: {:?}", c.frame);
                }
            }
        }
    }

    #[test]
    fn keeps_the_chosen_colors() {
        let c = OverlayColors::new([[1, 2, 3], [4, 5, 6]], [22, 25, 32]);
        assert_eq!((c.line1, c.line2, c.background), ([1, 2, 3], [4, 5, 6], [22, 25, 32]));
        assert_eq!(c.inactive, [11, 13, 16]);
    }
}
