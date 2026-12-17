use crate::{scene::Sky, store, weather::Report};
use chrono::Timelike;
use serde::{Deserialize, Serialize};
mod icon;
#[cfg(windows)]
#[path = "tray/windows.rs"]
mod platform;
#[cfg(target_os = "linux")]
#[path = "tray/linux.rs"]
mod platform;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Weather,
    Temperature,
    Logo,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Toggle,
    Show,
    Refresh,
    Settings,
    Icon(Mode),
    Startup,
    CloseToTray,
    Quit,
    #[cfg(target_os = "linux")]
    Lost,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Preferences {
    mode: Mode,
    keep: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            mode: Mode::Weather,
            keep: true,
        }
    }
}
#[derive(Clone, PartialEq)]
struct Display {
    tip: String,
    glyph: icon::Glyph,
    prefs: Preferences,
    startup: bool,
}
impl Display {
    fn menu(&self) -> Vec<(Action, &'static str, Option<bool>)> {
        use Action::*;
        vec![
            (Show, "打开晴舟", None),
            (Refresh, "刷新天气", None),
            (
                Icon(Mode::Weather),
                "天气图标",
                Some(self.prefs.mode == Mode::Weather),
            ),
            (
                Icon(Mode::Temperature),
                "实时温度",
                Some(self.prefs.mode == Mode::Temperature),
            ),
            (
                Icon(Mode::Logo),
                "晴舟图标",
                Some(self.prefs.mode == Mode::Logo),
            ),
            (Startup, "登录时自动启动", Some(self.startup)),
            (CloseToTray, "关闭时最小化到托盘", Some(self.prefs.keep)),
            (Settings, "设置", None),
            (Quit, "退出晴舟", None),
        ]
    }
    fn weather(&mut self, r: &Report, cached: bool, loading: bool) {
        use icon::Glyph;
        if r.fetched == 0 || r.hours.is_empty() {
            self.glyph = Glyph::Logo;
            self.tip = if loading {
                "晴舟 · 正在获取天气"
            } else {
                "晴舟 · 暂无天气数据"
            }
            .into();
            return;
        }
        let h = &r.hours[0];
        let now = r.local_now();
        let night = crate::lighting::solar_phase(
            now.num_seconds_from_midnight() as f32 / 3600.,
            r.solar(now.date_naive()),
        ) >= 1.;
        self.glyph = match self.prefs.mode {
            Mode::Weather => Glyph::Sky(Sky::of(h.code), night),
            Mode::Temperature => Glyph::Number(h.temp),
            Mode::Logo => Glyph::Logo,
        };
        let d = &r.details;
        let mut tip = format!(
            "{} · {}  {}°C",
            r.place.name.chars().take(22).collect::<String>(),
            h.text.chars().take(10).collect::<String>(),
            h.temp
        );
        if let Some(t) = d.feels {
            tip.push_str(&format!("  体感 {t}°C"))
        }
        tip.push_str(&format!("\n今日 {}° ～ {}°", r.low, r.high));
        if let Some(v) = d.humidity {
            tip.push_str(&format!("  湿度 {v}%"))
        }
        if let Some(v) = d.scale {
            tip.push_str(&format!("\n{}{v}级", d.direction))
        }
        tip.push_str(&format!(
            "\n观测 {}{}",
            r.observed,
            if loading {
                " · 更新中"
            } else if cached {
                " · 缓存"
            } else {
                ""
            }
        ));
        while tip.encode_utf16().count() > 127 {
            tip.pop();
        }
        self.tip = tip;
    }
}
pub struct Tray {
    backend: platform::Backend,
    current: Display,
}
impl Tray {
    pub fn new(r: &Report, cached: bool) -> Option<Self> {
        let mut current = Display {
            prefs: store::load("tray.enc").ok().flatten().unwrap_or_default(),
            startup: platform::enabled(),
            glyph: icon::Glyph::Logo,
            tip: String::new(),
        };
        current.weather(r, cached, false);
        Some(Self {
            backend: platform::Backend::new(&current)?,
            current,
        })
    }
    pub fn keep(&self) -> bool {
        self.current.prefs.keep
    }
    pub fn poll(&self) -> Option<Action> {
        self.backend.poll()
    }
    pub fn sync(&mut self, r: &Report, cached: bool, loading: bool) {
        let mut next = self.current.clone();
        next.weather(r, cached, loading);
        if next != self.current {
            self.backend.update(&next);
            self.current = next;
        }
    }
    pub fn change(&mut self, a: Action) -> Result<(), &'static str> {
        let mut prefs = self.current.prefs;
        let result = match a {
            Action::Startup => {
                let result =
                    platform::startup(!self.current.startup).map_err(|_| "无法修改登录启动设置");
                self.current.startup = platform::enabled();
                result
            }
            Action::Icon(_) | Action::CloseToTray => {
                if let Action::Icon(m) = a {
                    prefs.mode = m
                } else {
                    prefs.keep = !prefs.keep
                }
                store::save("tray.enc", &prefs).map(|_| self.current.prefs = prefs)
            }
            _ => return Ok(()),
        };
        self.backend.update(&self.current);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::{icon::Glyph, *};
    #[test]
    fn tray_never_displays_demo_as_live() {
        let mut d = Display {
            tip: String::new(),
            prefs: Preferences::default(),
            startup: false,
            glyph: Glyph::Logo,
        };
        let mut r = Report::demo();
        d.weather(&r, false, false);
        assert!(d.tip.contains("暂无"));
        r.fetched = 1;
        r.hours[0].temp = -17;
        d.prefs.mode = Mode::Temperature;
        d.weather(&r, true, false);
        assert!(d.tip.contains("-17°C") && d.tip.contains("缓存"));
        assert!(d.glyph == Glyph::Number(-17));
        assert!(d.tip.encode_utf16().count() <= 127);
    }
    #[test]
    fn distinct_weather_and_temperature_icons() {
        let mut seen = std::collections::HashSet::new();
        for glyph in [
            Glyph::Logo,
            Glyph::Sky(Sky::Clear, true),
            Glyph::Sky(Sky::Cloud, true),
            Glyph::Number(-12),
            Glyph::Number(12),
            Glyph::Number(0),
        ]
        .into_iter()
        .chain(
            [
                Sky::Clear,
                Sky::Cloud,
                Sky::Snow,
                Sky::Storm,
                Sky::Rain,
                Sky::Fog,
            ]
            .map(|s| Glyph::Sky(s, false)),
        ) {
            let pixels = glyph.rgba();
            assert_eq!(pixels.len(), 4096);
            assert!(seen.insert(pixels));
        }
    }
}
