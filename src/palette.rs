//! Dashboard colors derived from the same light as the landscape.
//! Quantize at the display boundary so unchanged frames reuse the canvas cache.
use crate::{lighting::Light, scene::Sky};
use iced::Color;

fn rgb([r, g, b]: [f32; 3]) -> Color {
    let byte = |x: f32| (x * 255.).round() as u8;
    Color::from_rgb8(byte(r), byte(g), byte(b))
}
fn hex(n: u32) -> Color {
    Color::from_rgb8((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let f = |x: f32, y: f32| x + (y - x) * t.clamp(0., 1.);
    rgb([f(a.r, b.r), f(a.g, b.g), f(a.b, b.b)])
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Palette {
    pub paper: Color,
    pub wash: Color,
    pub panel: Color,
    pub selected: Color,
    pub rule: Color,
    pub ink: Color,
    pub secondary: Color,
    pub focus: Color,
    pub curve: Color,
    pub reflection: Color,
    pub light: bool,
}

impl Palette {
    // Keep lettering readable while the sheet changes colour.
    pub fn sumi_fade(l: Light, sky: Sky, t: f32) -> Self {
        let day = Self::sumi(l, sky, true);
        let night = Self::sumi(l, sky, false);
        if t <= 0. {
            return night;
        }
        if t >= 1. {
            return day;
        }
        let b = |a, c| mix(a, c, t);
        let mut p = if t > 0.43 { day } else { night };
        p.paper = b(night.paper, day.paper);
        p.wash = b(night.wash, day.wash);
        p.panel = b(night.panel, day.panel);
        p.selected = b(night.selected, day.selected);
        p.rule = b(night.rule, day.rule);
        let ink = if p.light { Color::BLACK } else { Color::WHITE };
        let k = ((0.38 - (0.43 - t).abs()) / 0.32).clamp(0., 1.);
        for fg in [
            &mut p.ink,
            &mut p.secondary,
            &mut p.focus,
            &mut p.reflection,
            &mut p.curve,
        ] {
            *fg = mix(*fg, ink, k);
        }
        p
    }
    pub fn sumi(l: Light, sky: Sky, light: bool) -> Self {
        let atmosphere = match sky {
            Sky::Snow => hex(0xb1c6ce),
            Sky::Rain | Sky::Storm => hex(0x698588),
            Sky::Fog => hex(0x979386),
            _ => rgb(l.horizon),
        };
        let (paper, ink, red, curve) = if light {
            (0xf8f4e9, 0x232622, 0xa32f21, 0x665849)
        } else {
            (0x15191b, 0xf4eddf, 0xff8067, 0xe1d7c6)
        };
        let night_paper = if light { 0xbac9d4 } else { 0x090f1c };
        let paper = mix(mix(hex(night_paper), hex(paper), l.day), atmosphere, 0.025);
        let red = if light && l.day < 0.6 { 0x782319 } else { red };
        let ink = hex(ink);
        Self {
            paper,
            ink,
            light,
            focus: hex(red),
            wash: mix(paper, atmosphere, 0.055),
            panel: mix(paper, ink, 0.03),
            selected: mix(paper, hex(red), 0.08),
            rule: mix(paper, ink, 0.17),
            curve: hex(curve),
            reflection: mix(ink, atmosphere, 0.16),
            secondary: mix(ink, paper, 0.18),
        }
    }
    /// Pale porcelain, blue-green ink and a cinnabar seal, even after sunset.
    pub fn celadon(l: Light, sky: Sky) -> Self {
        let warm = ((l.horizon[0] - l.horizon[2]) * 1.65).clamp(0., 1.);
        let (wash, curve) = match sky {
            Sky::Snow => (hex(0xdbeaf1), hex(0x326a81)),
            Sky::Storm => (hex(0xe4e4f0), hex(0x545e8b)),
            Sky::Rain => (hex(0xd5e7e6), hex(0x326573)),
            Sky::Fog => (hex(0xe3e9de), hex(0x506d5b)),
            Sky::Clear | Sky::Cloud => (
                mix(
                    mix(hex(0xd3eae3), hex(0xdce5f2), l.stars),
                    hex(0xf8e5d1),
                    warm,
                ),
                mix(
                    mix(hex(0x136d65), hex(0x3d6085), l.stars),
                    hex(0x965129),
                    warm,
                ),
            ),
        };
        let paper = mix(hex(0xfffdf6), wash, 0.13);
        let ink = hex(0x183934);
        Self {
            paper,
            wash,
            ink,
            curve,
            panel: hex(0xfffef9),
            selected: mix(paper, curve, 0.11),
            rule: mix(paper, curve, 0.32),
            secondary: mix(ink, curve, 0.53),
            focus: hex(0xa13322),
            reflection: mix(curve, ink, 0.43),
            light: true,
        }
    }

    pub fn dark(l: Light, sky: Sky) -> Self {
        let horizon = rgb(l.horizon);
        let zenith = rgb(l.zenith);
        let base = rgb(l.paper);
        let reflection = rgb(l.accent);
        let paper = mix(base, zenith, 0.32 - 0.16 * l.day);
        let wash = mix(paper, horizon, 0.18 - 0.07 * l.day);
        let ink = mix(hex(0xfffcf4), reflection, 0.21);
        let secondary = mix(reflection, ink, 0.38);
        let (focus, curve) = match sky {
            Sky::Storm => (hex(0xd7c8ff), hex(0xabaeff)),
            Sky::Rain => (hex(0x9de6e0), hex(0x7ab9c4)),
            Sky::Snow => (hex(0xd6f1ff), hex(0xa9d1eb)),
            Sky::Fog => (hex(0xe1e9da), hex(0xa4c4c2)),
            _ => {
                let dusk = ((l.horizon[0] - l.horizon[2]) * 3.).clamp(0., 1.);
                (
                    mix(hex(0xffd992), hex(0xffb57e), dusk),
                    mix(hex(0x8abfe8), hex(0xff9166), dusk),
                )
            }
        };
        Self {
            paper,
            wash,
            ink,
            secondary,
            focus,
            curve,
            reflection,
            light: false,
            rule: mix(paper, secondary, 0.34),
            panel: mix(paper, reflection, 0.085),
            selected: mix(paper, curve, 0.17),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lighting::Period, weather::Solar};
    fn contrast(a: Color, b: Color) -> f32 {
        let luminance = |c: Color| {
            let [r, g, b, _] = c.into_linear();
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (u, v) = (luminance(a), luminance(b));
        (u.max(v) + 0.05) / (u.min(v) + 0.05)
    }
    #[test]
    fn readable_forecast_across_the_day() {
        for sky in [
            Sky::Clear,
            Sky::Cloud,
            Sky::Rain,
            Sky::Storm,
            Sky::Fog,
            Sky::Snow,
        ] {
            for minute in 0..1440 {
                let l = Light::at(minute as f32 / 60., Solar::daylight(6., 18.), None, sky);
                let bright = Palette::celadon(l, sky);
                assert!(bright.light);
                for p in [Palette::dark(l, sky), bright] {
                    for bg in [p.paper, p.panel, p.selected, p.wash] {
                        for fg in [p.ink, p.secondary, p.focus] {
                            let ratio = contrast(fg, bg);
                            assert!(ratio >= 4.5, "{sky:?} {minute} {fg:?} {bg:?} {ratio}");
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn sumi_preserves_contrast() {
        for sky in [
            Sky::Clear,
            Sky::Cloud,
            Sky::Rain,
            Sky::Storm,
            Sky::Fog,
            Sky::Snow,
        ] {
            for period in Period::ALL {
                let light = Light::at(12., Solar::daylight(6., 18.), Some(period), sky);
                for bright in [false, true] {
                    let p = Palette::sumi(light, sky, bright);
                    for bg in [p.paper, p.panel, p.wash, p.selected] {
                        for fg in [p.focus, p.ink, p.secondary, p.reflection] {
                            assert!(contrast(bg, fg) >= 4.5, "{sky:?} {period:?} {fg:?} {bg:?}");
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn preview_swatches_distinguish_time_and_weather() {
        let palette = |period, sky| {
            Palette::dark(
                Light::at(12., Solar::daylight(6., 18.), Some(period), sky),
                sky,
            )
        };
        let mut colors = vec![];
        for period in Period::ALL {
            let c = palette(period, Sky::Clear).paper;
            assert!(!colors.contains(&c));
            colors.push(c);
        }
        assert!(!palette(Period::Noon, Sky::Snow).light);
        assert!(!palette(Period::Noon, Sky::Storm).light);
        assert!(!palette(Period::Night, Sky::Clear).light);
    }
}
