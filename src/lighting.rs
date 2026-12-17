//! Continuous solar time. Hours and ephemeris are all local to the forecast place.
use crate::scene::Sky;
use crate::weather::Solar;
use chrono::{TimeDelta, Utc};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    Sunrise,
    Morning,
    Noon,
    Afternoon,
    Sunset,
    Night,
}

impl Period {
    pub const ALL: [Self; 6] = [
        Self::Sunrise,
        Self::Morning,
        Self::Noon,
        Self::Afternoon,
        Self::Sunset,
        Self::Night,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Sunrise => "日出",
            Self::Morning => "上午",
            Self::Noon => "正午",
            Self::Afternoon => "午后",
            Self::Sunset => "黄昏",
            Self::Night => "夜晚",
        }
    }
    fn phase(self) -> f32 {
        match self {
            Self::Sunrise => 0.013,
            Self::Morning => 0.24,
            Self::Noon => 0.5,
            Self::Afternoon => 0.78,
            Self::Sunset => 0.986,
            Self::Night => 1.42,
        }
    }
}

type Rgb = [f32; 3];
fn rgb(n: u32) -> Rgb {
    [
        (n >> 16) as f32 / 255.,
        ((n >> 8) & 255) as f32 / 255.,
        (n & 255) as f32 / 255.,
    ]
}
fn blend(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn ease(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// The day spans 0..1, night 1..2. The night midpoint maps to the same
// color on both sides of midnight, including dates with a late sunset.
pub(crate) fn solar_phase(hour: f32, sun: Solar) -> f32 {
    let rise = sun.rise.unwrap_or(6.);
    let set = sun.set.unwrap_or(18.);
    let duration = (set - rise).rem_euclid(24.);
    let (start, day) = if (0.01..23.99).contains(&duration) {
        (rise, duration)
    } else {
        (6., 12.)
    };
    let passed = (hour - start).rem_euclid(24.);
    if passed < day {
        let noon = sun
            .noon
            .map(|h| (h - start).rem_euclid(24.))
            .filter(|&h| h > 0. && h < day)
            .unwrap_or(day * 0.5);
        if passed < noon {
            0.5 * passed / noon
        } else {
            0.5 + 0.5 * (passed - noon) / (day - noon)
        }
    } else {
        let night = 24. - day;
        let duration = |h: Option<f32>| {
            h.map(|t| t.rem_euclid(24.))
                .filter(|&t| t > 0. && t < night * 0.5)
                .unwrap_or(night * 0.05)
        };
        let dusk = duration(sun.dusk.map(|h| h - set));
        let dawn = duration(sun.dawn.map(|h| rise - h));
        let after = passed - day;
        if after < dusk {
            1. + 0.05 * after / dusk
        } else if night - after < dawn {
            2. - 0.05 * (night - after) / dawn
        } else {
            1.05 + 0.90 * (after - dusk) / (night - dawn - dusk)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// 0..1 sunrise to sunset, 1..2 sunset to sunrise.
    pub phase: f32,
    pub day: f32,
    pub disk: f32,
    pub stars: f32,
    pub x: f32,
    pub y: f32,
    pub zenith: Rgb,
    pub horizon: Rgb,
    pub sun: Rgb,
    pub paper: Rgb,
    pub accent: Rgb,
    pub moon: f32,
}

impl Light {
    pub fn at(hour: f32, solar: Solar, preview: Option<Period>, sky: Sky) -> Self {
        let p = preview.map_or_else(|| solar_phase(hour, solar), Period::phase);
        let s = if p > 1.5 { p - 2. } else { p };
        // From midnight to midnight. Sky, horizon, sun, ink paper and annotations.
        const STOPS: [(f32, [u32; 5]); 10] = [
            (-0.5, [0x071125, 0x244766, 0xff6240, 0x101923, 0x94b8da]),
            (-0.10, [0x101931, 0x485474, 0xff6240, 0x151c28, 0x97b7d7]),
            (0.01, [0x483849, 0xffaa77, 0xff4931, 0x2c2021, 0xe2aa89]),
            (0.23, [0x235779, 0xa4dbdd, 0xfff2c8, 0x192a31, 0x95c5cc]),
            (0.50, [0x296b91, 0xd4f1ed, 0xfffdea, 0x203239, 0xa6d4d9]),
            (0.76, [0x456678, 0xffda95, 0xffe397, 0x302b23, 0xdec299]),
            (0.99, [0x44324e, 0xff804c, 0xffaa48, 0x2c1d25, 0xe3a386]),
            (1.054, [0x241f44, 0x995566, 0xff8349, 0x211d2a, 0xc29fb4]),
            (1.12, [0x0b1630, 0x2b4566, 0xff6238, 0x121a26, 0x94b8da]),
            (1.5, [0x071125, 0x244766, 0xff6240, 0x101923, 0x94b8da]),
        ];
        let i = STOPS
            .partition_point(|(t, _)| *t < s)
            .clamp(1, STOPS.len() - 1);
        let (a, from) = STOPS[i - 1];
        let (b, to) = STOPS[i];
        let t = ease((s - a) / (b - a));
        let mut colors: [Rgb; 5] = std::array::from_fn(|j| blend(rgb(from[j]), rgb(to[j]), t));
        let day = ease((s + 0.07) / 0.20) * ease((1.07 - s) / 0.20);
        let stars = ease(((s - 0.5).abs() - 0.53) / 0.09);
        let (amount, overcast) = match sky {
            Sky::Clear => (0., [0; 4]),
            Sky::Cloud => (0.48, [0x455867, 0xc3cecf, 0x20292e, 0xb0bfca]),
            Sky::Rain => (0.87, [0x223442, 0x75888c, 0x182328, 0x8bb1b9]),
            Sky::Storm => (0.96, [0x141829, 0x495675, 0x171c2a, 0x9babd0]),
            Sky::Snow => (0.94, [0x788996, 0xeaf5fa, 0x2a343e, 0xb1cfde]),
            Sky::Fog => (0.92, [0x667077, 0xc5ceca, 0x262d2f, 0xacc6c6]),
        };
        let dim = if sky == Sky::Snow { 0.51 } else { 0.32 };
        for (j, n) in [0, 1, 3, 4].into_iter().zip(overcast) {
            let power = match j {
                0 | 1 => dim + (1. - dim) * day,
                3 => 0.74 + 0.26 * day,
                _ => 1.,
            };
            colors[j] = blend(colors[j], rgb(n).map(|x| x * power), amount);
        }
        let [zenith, horizon, sun, paper, accent] = colors;
        // Synodic phase, anchored to the known 2000-01-06 new moon. Zero is
        // new moon and 0.5 is full moon, so the shader can draw the live disk.
        let epoch = chrono::NaiveDate::from_ymd_opt(2000, 1, 6).unwrap();
        // The application is intentionally China-only. Use China Standard
        // Time for the lunar phase so the visual state changes at midnight
        // in the same timezone as the almanac and weather scene.
        let date = (Utc::now() + TimeDelta::hours(8)).date_naive();
        let days = (date - epoch).num_days() as f32;
        let moon = (days / 29.53059).rem_euclid(1.);
        let arc = s.clamp(0., 1.);
        Self {
            phase: p,
            day,
            disk: ease(s.min(1. - s) / 0.009),
            stars,
            zenith,
            horizon,
            sun,
            paper,
            accent,
            moon,
            x: 0.32 + 0.36 * arc,
            y: 0.426 - 0.232 * (arc * PI).sin() + (-s).max(s - 1.).max(0.) * 1.8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sumi_orbits_progress_across_midnight() {
        let phase = |h| Light::at(h, Solar::daylight(7., 17.), None, Sky::Clear).phase;
        assert_eq!(phase(7.), 0.);
        assert_eq!(phase(12.), 0.5);
        assert_eq!(phase(17.), 1.);
        let samples = [17., 20., 23.99, 0., 3., 6.99].map(phase);
        assert!(samples.windows(2).all(|p| p[1] > p[0] && p[1] < 2.));
    }
    #[test]
    fn civil_twilight_and_solar_noon() {
        let s = Solar {
            dawn: Some(6.6),
            noon: Some(12.25),
            dusk: Some(17.6),
            ..Solar::daylight(7., 17.)
        };
        for (hour, p) in [(6.6, 1.95), (12.25, 0.5), (17.6, 1.05)] {
            assert!((solar_phase(hour, s) - p).abs() < 0.00001);
        }
    }
    #[test]
    fn city_sunrise_and_night_wrap() {
        let phase = |h, a, b| solar_phase(h, Solar::daylight(a, b));
        assert_eq!(phase(7., 7., 17.), 0.);
        assert_eq!(phase(12., 7., 17.), 0.5);
        assert_eq!(phase(17., 7., 17.), 1.);
        assert_eq!(phase(0., 7., 17.), 1.5);
        assert_eq!(phase(23., 19., 3.), 0.5);
        assert_eq!(phase(12., 0., 0.), 0.5);
        let light = |hour| Light::at(hour, Solar::daylight(7., 17.), None, Sky::Clear);
        assert!(light(7.).sun[0] > light(7.).sun[1] * 2.);
        assert!(light(12.).y < light(9.).y && light(9.).x < light(15.).x);
        assert_eq!(light(0.).stars, 1.);
        assert_eq!(light(12.).stars, 0.);
        for h in [0., 7., 17.] {
            assert!((light(h - 0.001).horizon[0] - light(h + 0.001).horizon[0]).abs() < 0.01);
        }
    }
    #[test]
    fn preview_is_independent_of_time_and_weather_affects_palette() {
        for p in Period::ALL {
            let fixed = |h, sky| Light::at(h, Solar::daylight(6., 18.), Some(p), sky);
            assert_eq!(fixed(2., Sky::Clear), fixed(9., Sky::Clear));
            assert!(fixed(9., Sky::Snow).horizon[2] > fixed(9., Sky::Storm).horizon[2]);
        }
    }
}
