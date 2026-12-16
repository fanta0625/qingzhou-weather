//! Weather observations and preview presets share the same rendering path.
use crate::{scene::Sky, weather::Report};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wind {
    Calm,
    Gentle,
    Moderate,
    Strong,
    Gale,
}
impl Wind {
    pub const ALL: [Self; 5] = [
        Self::Calm,
        Self::Gentle,
        Self::Moderate,
        Self::Strong,
        Self::Gale,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Calm => "无风",
            Self::Gentle => "微风",
            Self::Moderate => "中等风",
            Self::Strong => "强风",
            Self::Gale => "大风",
        }
    }
    fn speed(self) -> f32 {
        match self {
            Self::Calm => 0.,
            Self::Gentle => 3.6,
            Self::Moderate => 7.5,
            Self::Strong => 12.5,
            Self::Gale => 19.,
        }
    }
}

// Representative QWeather codes are also the shader's effect identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Weather {
    Clear = 100,
    Few = 102,
    Cloud = 101,
    Overcast = 104,
    Heat = 900,
    Cold = 901,
    Drizzle = 309,
    LightRain = 305,
    Rain = 306,
    HeavyRain = 307,
    Downpour = 310,
    Shower = 300,
    Storm = 302,
    Hail = 304,
    IceRain = 313,
    Sleet = 404,
    LightSnow = 400,
    Snow = 401,
    HeavySnow = 402,
    Blizzard = 403,
    Flurry = 407,
    Mist = 500,
    Fog = 509,
    Haze = 502,
    Dust = 504,
    Sand = 503,
    Sandstorm = 507,
}
impl Weather {
    pub const ALL: [Self; 27] = {
        use Weather::*;
        [
            Clear, Few, Cloud, Overcast, Heat, Cold, Drizzle, LightRain, Rain, HeavyRain, Downpour,
            Shower, Storm, Hail, IceRain, Sleet, LightSnow, Snow, HeavySnow, Blizzard, Flurry,
            Mist, Fog, Haze, Dust, Sand, Sandstorm,
        ]
    };
    pub fn name(self) -> &'static str {
        use Weather::*;
        match self {
            Clear => "晴",
            Few => "少云",
            Cloud => "多云",
            Overcast => "阴",
            Heat => "酷热",
            Cold => "严寒",
            Drizzle => "细雨",
            LightRain => "小雨",
            Rain => "中雨",
            HeavyRain => "大雨",
            Downpour => "暴雨",
            Shower => "阵雨",
            Storm => "雷雨",
            Hail => "冰雹",
            IceRain => "冻雨",
            Sleet => "雨夹雪",
            LightSnow => "小雪",
            Snow => "中雪",
            HeavySnow => "大雪",
            Blizzard => "暴雪",
            Flurry => "阵雪",
            Mist => "薄雾",
            Fog => "浓雾",
            Haze => "霾",
            Dust => "浮尘",
            Sand => "扬沙",
            Sandstorm => "沙尘暴",
        }
    }
    pub fn of(code: u16) -> Self {
        use Weather::*;
        match code {
            100 | 150 => Clear,
            102 | 103 | 152 | 153 => Few,
            104 => Overcast,
            300 | 301 | 350 | 351 => Shower,
            302 | 303 => Storm,
            304 => Hail,
            305 | 314 => LightRain,
            307 | 315 | 316 => HeavyRain,
            308 | 310..=312 | 317 | 318 => Downpour,
            309 => Drizzle,
            313 => IceRain,
            300..=399 => Rain,
            400 | 408 => LightSnow,
            402 | 409 => HeavySnow,
            403 | 410 => Blizzard,
            404..=406 | 456 => Sleet,
            407 | 457 => Flurry,
            400..=499 => Snow,
            500 => Mist,
            502 | 511..=513 => Haze,
            503 => Sand,
            504 => Dust,
            507 | 508 => Sandstorm,
            501 | 509 | 510 | 514 | 515 => Fog,
            900 => Heat,
            901 => Cold,
            _ => Cloud,
        }
    }
    pub fn sky(self) -> Sky {
        use Weather::*;
        match self {
            Clear | Heat | Cold => Sky::Clear,
            Few | Cloud | Overcast => Sky::Cloud,
            Drizzle | LightRain | Rain | HeavyRain | Downpour | Shower | IceRain => Sky::Rain,
            Storm | Hail => Sky::Storm,
            Sleet | LightSnow | Snow | HeavySnow | Blizzard | Flurry => Sky::Snow,
            Mist | Fog | Haze | Dust | Sand | Sandstorm => Sky::Fog,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Atmosphere {
    pub weather: Weather,
    pub density: f32,
    pub clouds: f32,
    pub veil: f32,
    // Signed crosswind and total speed (m/s). North/south winds still generate waves.
    pub cross: f32,
    pub speed: f32,
    pub gust: f32,
}
impl Default for Atmosphere {
    fn default() -> Self {
        Self {
            weather: Weather::Cloud,
            density: 1.,
            clouds: 0.55,
            veil: 0.,
            cross: 0.,
            speed: 0.,
            gust: 0.,
        }
    }
}
impl Atmosphere {
    pub fn resolve(r: &Report, preview: Option<Weather>, wind: Option<Wind>) -> Self {
        use Weather::*;
        let d = &r.details;
        let live = preview.is_none();
        let code = preview.map_or(r.hours[0].code, |w| w as u16);
        let weather = Weather::of(code);
        let mut density: f32 = match code {
            309 => 0.16,
            305 | 400 => 0.29,
            314 | 408 => 0.43,
            306 | 401 => 0.55,
            307 | 402 => 0.84,
            315 | 409 => 0.7,
            300 | 350 | 407 | 457 => 0.67,
            302 => 0.78,
            311 | 317 => 1.2,
            308 | 312 | 318 => 1.45,
            313 | 399 | 499 | 404..=406 | 456 => 0.60,
            _ => 1.,
        };
        if let Some(rate) = d.precipitation.filter(|v| live && *v > 0.) {
            density = (density * 0.65 + 0.35 * (rate / 12.).sqrt().min(1.45)).clamp(0.12, 1.45);
        }
        let clouds = d
            .cloud_cover
            .filter(|_| live)
            .unwrap_or(match weather {
                Clear | Heat | Cold => 0.08,
                Few => 0.26,
                Cloud => 0.54,
                Overcast => 1.,
                Shower | Flurry => 0.68,
                _ => 0.87,
            })
            .clamp(0., 1.);
        let base_veil: f32 = match code {
            500 => 0.27,
            501 | 502 | 504 => 0.43,
            503 | 511 | 514 => 0.58,
            509 | 507 | 512 => 0.74,
            510 | 513 => 0.85,
            508 | 515 => 0.95,
            _ => 0.,
        };
        let veil = if live && let Some(km) = d.visibility {
            let poor = (1. - km as f32 / 10.).clamp(0., 1.);
            if weather.sky() == Sky::Fog {
                (base_veil * 0.67 + poor * 0.33).min(0.95)
            } else {
                poor * 0.18
            }
        } else {
            base_veil
        };
        let speed = wind.map_or(r.wind, Wind::speed).clamp(0., 26.);
        let peak = if wind.is_some() {
            speed * 1.32
        } else {
            d.gust.unwrap_or(speed * 1.15)
        };
        let gust = (peak - speed).clamp(0., 12.);
        let cross = if wind.is_some() || d.direction.is_empty() {
            speed
        } else {
            -speed * r.angle.to_radians().sin()
        };
        Self {
            weather,
            density,
            clouds,
            veil,
            cross,
            speed,
            gust,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_presets_round_trip_and_unknown_is_neutral() {
        for w in Weather::ALL {
            assert_eq!(Weather::of(w as u16), w);
        }
        assert_eq!(Weather::of(999), Weather::Cloud);
        assert_eq!(Weather::of(406), Weather::Sleet);
        assert_eq!(Weather::of(508), Weather::Sandstorm);
        assert_eq!(Weather::of(512), Weather::Haze);
    }
    #[test]
    fn local_weather_preview_ignores_live_rain_and_visibility_but_keeps_wind() {
        let mut r = Report::demo();
        r.hours[0].code = 305;
        r.details.precipitation = Some(12.);
        r.details.visibility = Some(1.);
        r.details.cloud_cover = Some(0.97);
        let live = Atmosphere::resolve(&r, None, None);
        let preview = Atmosphere::resolve(&r, Some(Weather::LightRain), None);
        assert_eq!(live.cross, preview.cross);
        assert!(live.density > preview.density);
        assert!(live.clouds > preview.clouds);
        assert!(live.veil > preview.veil);
        let calm = Atmosphere::resolve(&r, None, Some(Wind::Calm));
        assert_eq!(calm.density, live.density);
        assert_eq!(calm.veil, live.veil);
    }
    #[test]
    fn wind_and_weather_are_independent() {
        let mut r = Report::demo();
        r.wind = 12.;
        r.angle = 0.;
        r.details.gust = Some(19.);
        let a = Atmosphere::resolve(&r, None, None);
        assert_eq!((a.cross, a.speed, a.gust), (0., 12., 7.));
        r.angle = 90.;
        assert!(Atmosphere::resolve(&r, None, None).cross < 0.);
        for w in Weather::ALL {
            let a = Atmosphere::resolve(&r, Some(w), Some(Wind::Calm));
            assert_eq!((a.speed, a.gust, a.weather), (0., 0., w));
        }
        assert!(Wind::ALL.windows(2).all(|v| v[0].speed() < v[1].speed()));
    }
}
