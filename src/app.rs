use crate::lighting::{Light, Period};
use crate::limits::interval;
use crate::tray::{Action, Tray};
use crate::{
    atmosphere::{Atmosphere, Weather, Wind},
    scene::World,
    store,
    weather::{self, Account, Report},
};
use crate::{
    background::{Choice, Season, Site, Theme},
    calendar::{Almanac, local_date},
};
use chrono::{Timelike, Utc};
use iced::{Subscription, Task, keyboard, window};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use zeroize::{Zeroize, Zeroizing};

#[derive(Clone)]
pub enum Msg {
    Tick(Instant),
    CheckWindow,
    PollTray,
    CloseWindow(window::Id),
    Minimized(bool),
    Resize(f32, f32),
    Open,
    About,
    CopyRepository,
    Close,
    OpenMeteo(bool),
    Auto(bool),
    Hourly(bool),
    City(String),
    Host(String),
    Key(String),
    Save,
    Reset,
    Forget,
    Refresh,
    Loaded(std::result::Result<Arc<Report>, &'static str>),
    Toggle,
    Escape,
    Menu,
    Art(Choice),
    Day(usize),
    Hour(usize),
    Page,
    Select(Option<Weather>),
    Wind(Option<Wind>),
    Time(Option<Period>),
    Live,
    Shuffle,
    FetchPoem,
    PoemResult(Instant, Option<crate::poetry::Poem>),
    Touch(f32, f32, bool),
    Snapshot(window::Screenshot),
}
// Prevent developer tools / errors from printing input events or credentials.
impl std::fmt::Debug for Msg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("WeatherEvent")
    }
}
#[derive(Default)]
pub struct Form {
    pub open_meteo: bool,
    pub saved_key: bool,
    pub hourly: bool,
    pub host: Zeroizing<String>,
    pub key: Zeroizing<String>,
    pub auto: bool,
    pub city: String,
    pub warning: &'static str,
    pub confirm: bool,
    pub about: bool,
    pub copied: bool,
}
pub struct App {
    pub choice: Choice,
    pub calendar: Almanac,
    pub local_time: String,
    pub page: usize,
    pub day: usize,
    pub hour: usize,
    pub drawing: iced::widget::canvas::Cache,
    pub world: World,
    pub poems: crate::poetry::Poems,
    pub report: Arc<Report>,
    pub sun: weather::Solar,
    pub settings: Option<Form>,
    pub configured: bool,
    pub preview: Option<Weather>,
    pub wind_preview: Option<Wind>,
    pub period: Option<Period>,
    pub menu: bool,
    pub loading: bool,
    pub notice: &'static str,
    pub cached: bool,
    pub size: (f32, f32),
    minimized: bool,
    last: Instant,
    next: i64,
    hourly: bool,
    tray: Option<Tray>,
    window: Option<window::Id>,
    verification: bool,
    verify_sumi: bool,
    hd: bool,
    shots: u8,
    frames: u8,
}
impl App {
    pub fn boot() -> (Self, Task<Msg>) {
        let hd = std::env::args().any(|s| s == "--verify-hd");
        let sumi = std::env::args().any(|s| s == "--verify-sumi");
        let verification = hd || sumi || std::env::args().any(|s| s == "--verify-ui");
        let account = if verification {
            Ok(None)
        } else {
            Account::load()
        };
        let configured = matches!(account, Ok(Some(_)));
        let prefs = account.as_ref().ok().and_then(Option::as_ref);
        let hourly = prefs.is_some_and(|a| a.hourly);
        let cache = if let Some(a) = prefs {
            store::load::<Report>(store::CACHE)
                .ok()
                .flatten()
                .filter(|r| r.matches(a))
        } else {
            None
        };
        let now = Utc::now().timestamp();
        let remaining = cache
            .as_ref()
            .map_or(0, |r| r.remaining(now, interval(hourly)));
        let cached = cache.is_some() && remaining == 0;
        let mut choice = if verification {
            Choice {
                season: Some(Season::Winter),
                dark: std::env::args().any(|s| s == "--verify-dark"),
                ..Default::default()
            }
        } else {
            store::load::<Choice>(store::BACKGROUND)
                .ok()
                .flatten()
                .unwrap_or_default()
        };
        if !Theme::AVAILABLE.contains(&choice.theme) {
            choice.theme = Theme::Canal
        }
        let mut app = Self {
            choice,
            local_time: String::new(),
            calendar: Almanac::new(local_date(28800)),
            page: 0,
            day: 0,
            hour: 0,
            drawing: Default::default(),
            world: World::default(),
            poems: crate::poetry::Poems::new(verification),
            report: Arc::new(cache.unwrap_or_else(Report::demo)),
            sun: Default::default(),
            configured,
            settings: None,
            loading: false,
            preview: None,
            wind_preview: None,
            period: None,
            menu: false,
            cached,
            notice: account.err().unwrap_or(""),
            size: (1100., 694.),
            minimized: false,
            last: Instant::now(),
            next: now + remaining,
            hourly,
            tray: None,
            window: None,
            verification,
            verify_sumi: sumi,
            hd,
            shots: if sumi { 38 } else { 0 },
            frames: 0,
        };
        app.apply();
        app.world.paper_light = app.world.bright as u8 as f32;
        let task = if configured && remaining == 0 {
            app.refresh(false, false)
        } else {
            Task::none()
        };
        if !verification {
            app.tray = Tray::new(&app.report, app.cached);
        }
        if app.tray.is_some() && std::env::args().any(|a| a == "--tray") {
            app.minimized = true;
            (app, task)
        } else {
            let open = app.show();
            (app, Task::batch([open, task]))
        }
    }
    fn show(&mut self) -> Task<Msg> {
        self.minimized = false;
        if let Some(id) = self.window {
            return window::minimize(id, false).chain(window::gain_focus(id));
        }
        self.update_date();
        self.update_light();
        let (id, open) = window::open(crate::window_settings());
        self.window = Some(id);
        open.discard()
    }
    fn hide(&mut self) -> Task<Msg> {
        self.minimized = true;
        self.window
            .take()
            .map(window::close)
            .unwrap_or_else(Task::none)
    }
    fn tray_action(&mut self, a: Action) -> Task<Msg> {
        match a {
            Action::Toggle if self.window.is_some() && !self.minimized => self.hide(),
            Action::Show | Action::Toggle => self.show(),
            Action::Refresh if self.configured => self.update(Msg::Refresh),
            Action::Settings | Action::Refresh => {
                let open = self.show();
                if self.settings.is_some() {
                    open
                } else {
                    Task::batch([open, self.update(Msg::Open)])
                }
            }
            Action::Quit => iced::exit(),
            #[cfg(target_os = "linux")]
            Action::Lost => {
                self.tray = None;
                if self.window.is_none() {
                    self.show()
                } else {
                    Task::none()
                }
            }
            _ => {
                if let Some(t) = &mut self.tray {
                    if let Err(e) = t.change(a) {
                        self.notice = e;
                    }
                    t.sync(&self.report, self.cached, self.loading);
                }
                Task::none()
            }
        }
    }
    pub fn subscription(&self) -> Subscription<Msg> {
        let mut list = vec![
            iced::event::listen_with(|e, _, _| match e {
                iced::Event::Window(
                    window::Event::Resized(s) | window::Event::Opened { size: s, .. },
                ) => Some(Msg::Resize(s.width, s.height)),
                iced::Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                }) => Some(Msg::Escape),
                iced::Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Space),
                    repeat: false,
                    ..
                }) => Some(Msg::Toggle),
                _ => None,
            }),
            iced::time::every(Duration::from_secs(2)).map(|_| Msg::CheckWindow),
        ];
        list.push(window::close_requests().map(Msg::CloseWindow));
        if self.tray.is_some() {
            list.push(iced::time::every(Duration::from_millis(150)).map(|_| Msg::PollTray));
        }
        if !self.minimized && (self.settings.is_none() || self.verification) {
            list.push(iced::time::every(Duration::from_millis(33)).map(Msg::Tick))
        }
        Subscription::batch(list)
    }
    fn apply(&mut self) {
        self.update_date();
        let r = &self.report;
        let current = &r.hours[0];
        self.world.air = Atmosphere::resolve(r, self.preview, self.wind_preview);
        self.world.sky = self.world.air.weather.sky();
        self.world.temp = current.temp;
        self.update_light();
    }
    pub fn previewing(&self) -> bool {
        self.preview.is_some() || self.period.is_some() || self.wind_preview.is_some()
    }
    pub fn palette(&self) -> crate::palette::Palette {
        if self.choice.theme == Theme::Sumi {
            return crate::palette::Palette::sumi_fade(
                self.world.light,
                self.world.sky,
                self.world.paper_light,
            );
        }
        if !self.choice.dark {
            crate::palette::Palette::celadon(self.world.light, self.world.sky)
        } else {
            crate::palette::Palette::dark(self.world.light, self.world.sky)
        }
    }
    fn update_light(&mut self) {
        self.world.bright = !self.choice.dark;
        let r = &self.report;
        let now = r.local_now();
        let hour = if self.verification {
            21.
        } else {
            now.num_seconds_from_midnight() as f32 / 3600.
        };
        let sun = r.solar(now.date_naive());
        if sun != self.sun {
            self.sun = sun;
            self.drawing.clear();
        }
        let next = Light::at(hour, sun, self.period, self.world.sky);
        let previous = self.palette();
        let twilight = (next.stars > 0.) != (self.world.light.stars > 0.);
        self.world.light = next;
        if self.poems.sync(&self.world) || twilight || self.palette() != previous {
            self.drawing.clear();
        }
    }
    fn update_date(&mut self) {
        let now = self.report.local_now();
        self.world
            .set_scene(self.choice.resolve(now.offset().local_minus_utc()));
        let time = if self.report.fetched == 0 {
            self.report.hours[0].label.clone()
        } else {
            now.format("%H:%M").to_string()
        };
        if self.local_time != time {
            self.local_time = time;
            self.drawing.clear();
        }
        let date = now.date_naive();
        if date != self.calendar.date {
            self.calendar = Almanac::new(date);
            self.day = 0;
            self.drawing.clear()
        }
    }
    pub fn forecast_day(&self, index: usize) -> Option<&weather::Day> {
        self.report
            .details
            .day_on(self.calendar.days.get(index)?.date, self.calendar.date)
    }
    fn refresh(&mut self, relocate: bool, manual: bool) -> Task<Msg> {
        if !self.configured {
            return self.update(Msg::Open);
        }
        if self.loading {
            return Task::none();
        }
        self.loading = true;
        self.notice = "";
        self.next = Utc::now().timestamp() + interval(self.hourly);
        Task::perform(weather::fetch(relocate, manual), |r| {
            Msg::Loaded(r.map(Arc::new))
        })
    }
    fn save(form: &Form) -> store::Result<bool> {
        let _lock = store::refresh_lock()?;
        let old = Account::load().ok().flatten();

        let city = form.city.trim();
        if !form.auto && (city.is_empty() || city.len() > 120) {
            return Err("请填写城市名称，例如苏州");
        }
        // Switching to Open-Meteo keeps previously saved credentials local.
        let (host, key) = if form.open_meteo {
            old.as_ref()
                .map(|a| (a.host.clone(), a.key.clone()))
                .unwrap_or_default()
        } else {
            let host = weather::host(&form.host)?;
            let key = if form.key.trim().is_empty() {
                let old = old
                    .as_ref()
                    .filter(|a| !a.key.is_empty())
                    .ok_or("请输入和风天气 API Key")?;
                if old.host != host {
                    return Err("更换 Host 时请重新输入 API Key");
                }
                old.key.clone()
            } else {
                form.key.trim().into()
            };
            (host, key)
        };
        let a = Account {
            open_meteo: form.open_meteo,
            host,
            key,
            auto: form.auto,
            city: city.into(),
            hourly: form.hourly,
        };
        if !a.open_meteo
            && (a.key.is_empty()
                || a.key.len() > 256
                || !a.key.bytes().all(|b| b.is_ascii_graphic()))
        {
            return Err("请检查 API Key 格式");
        }
        let changed =
            old.is_none_or(|o| o.query() != a.query() || o.host != a.host || o.key != a.key);
        if changed {
            store::remove(store::CACHE)?;
        }
        store::save(store::ACCOUNT, &a)?;
        Ok(changed)
    }
    pub fn update(&mut self, msg: Msg) -> Task<Msg> {
        if self.verification
            && !matches!(
                msg,
                Msg::Tick(_) | Msg::Snapshot(_) | Msg::Resize(_, _) | Msg::Select(_)
            )
        {
            return Task::none();
        }
        if !matches!(
            msg,
            Msg::PollTray | Msg::Tick(_) | Msg::Touch(..) | Msg::CheckWindow | Msg::Minimized(_)
        ) {
            self.drawing.clear()
        }
        match msg {
            Msg::Tick(t) => {
                let old_light = self.world.paper_light;
                let dt = t
                    .saturating_duration_since(self.last)
                    .as_secs_f32()
                    .min(0.10);
                self.last = t;
                if self.verification && self.shots == 21 {
                    self.world.clock = 0.48;
                } else if self.verification && self.shots == 15 {
                    self.world.clock = 1.64;
                } else if self.verification && self.shots == 16 {
                    self.world.clock = 2.04;
                } else {
                    self.world.tick(dt);
                }
                if self.world.scene.theme == Theme::Sumi && self.world.paper_light != old_light {
                    self.drawing.clear();
                }
                if self.verification {
                    self.frames += 1;
                    if self.frames == 12 {
                        return window::latest()
                            .and_then(window::screenshot)
                            .map(Msg::Snapshot);
                    }
                }
            }
            Msg::Snapshot(s) => {
                if self.verification {
                    image::save_buffer(
                        format!(
                            "target/{}-{}.png",
                            match (self.hd, self.choice.dark) {
                                (true, true) => "dark-hd",
                                (false, true) => "dark",
                                (true, false) => "hd",
                                _ => "ui",
                            },
                            self.shots
                        ),
                        &s.rgba,
                        s.size.width,
                        s.size.height,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                    self.shots = if self.hd {
                        match self.shots {
                            0 => 14,
                            14 => 15,
                            15 => 23,
                            _ => self.shots + 1,
                        }
                    } else {
                        self.shots + 1
                    };
                    self.frames = 0;
                    match self.shots {
                        1 => {
                            let _ = self.update(Msg::Select(Some(Weather::HeavySnow)));
                            for _ in 0..300 {
                                self.world.tick(0.05)
                            }
                            self.world.touch(0.33, 0.99, false);
                        }
                        2 => {
                            let _ = self.update(Msg::Select(Some(Weather::Rain)));

                            for _ in 0..180 {
                                self.world.tick(0.05)
                            }
                            self.world.touch(0.16, 0.72, false);
                        }
                        3 => {
                            self.settings = Some(Form {
                                auto: true,
                                ..Form::default()
                            });
                            self.world.disabled = true;
                        }
                        4..=7 => {
                            self.settings = None;
                            self.world.disabled = false;
                            self.preview = (self.shots != 7).then_some(Weather::Cloud);
                            self.choice.site = Site::Gu;
                            self.choice.season = Some(Season::ALL[self.shots as usize - 4]);
                            self.apply();
                            for _ in 0..240 {
                                self.world.tick(0.08)
                            }
                        }
                        8 => {
                            self.choice.theme = Theme::Village;
                            self.choice.site = Site::Huang;
                            self.apply()
                        }
                        9 => {
                            self.menu = true;
                        }
                        10..=20 => {
                            self.menu = false;
                            self.choice.theme = Theme::Ink;
                            self.choice.site = Site::Lu;
                            self.choice.season = Some(Season::Winter);
                            self.preview = Some(match self.shots {
                                16 => Weather::Storm,
                                17 => Weather::HeavySnow,
                                18 => Weather::Rain,
                                19 => Weather::Fog,
                                20 => Weather::Cloud,
                                _ => Weather::Clear,
                            });
                            self.period = Some(
                                Period::ALL
                                    .get((self.shots - 10) as usize)
                                    .copied()
                                    .unwrap_or(Period::Noon),
                            );
                            self.world = World::default();
                            self.apply();
                        }
                        21 => {
                            self.world = World::default();
                            self.period = Some(Period::Night);
                            self.preview = Some(Weather::Clear);
                            self.apply();
                            self.world.touch(0.39, 0.19, false);
                        }
                        22 => {
                            self.poems.shuffle();
                            self.menu = true;
                        }
                        23..=25 => {
                            self.menu = false;
                            self.world = World::default();
                            self.world.clear_view = true;
                            self.choice.theme = match self.shots {
                                24 => Theme::Village,
                                25 if cfg!(feature = "illustrations") => Theme::Canal,
                                _ => Theme::Ink,
                            };
                            self.choice.season = Some(
                                [Season::Spring, Season::Summer, Season::Autumn]
                                    [self.shots as usize - 23],
                            );
                            self.preview = Some(Weather::Clear);
                            self.period = Some(
                                [Period::Sunrise, Period::Morning, Period::Sunset]
                                    [self.shots as usize - 23],
                            );
                            self.apply()
                        }
                        26..=38 if !self.hd => {
                            let (weather, wind) = [
                                (Weather::Clear, Wind::Gentle),
                                (Weather::Clear, Wind::Moderate),
                                (Weather::Clear, Wind::Gale),
                                (Weather::Sandstorm, Wind::Gale),
                                (Weather::Hail, Wind::Strong),
                                (Weather::Sleet, Wind::Moderate),
                                (Weather::Fog, Wind::Calm),
                                (Weather::Downpour, Wind::Strong),
                                (Weather::Blizzard, Wind::Gale),
                                (Weather::Heat, Wind::Calm),
                                (Weather::Cold, Wind::Gentle),
                                (Weather::IceRain, Wind::Moderate),
                                (Weather::Clear, Wind::Strong),
                            ][usize::from(self.shots - 26)];
                            self.world = World::default();
                            self.world.clear_view = self.shots != 38;
                            self.menu = self.shots == 38;
                            self.choice.season = Some(if self.shots == 35 {
                                Season::Summer
                            } else if matches!(self.shots, 26..=29 | 38) {
                                Season::Autumn
                            } else {
                                Season::Winter
                            });
                            self.preview = Some(weather);
                            self.wind_preview = Some(wind);
                            self.period = Some(Period::Morning);
                            self.apply();
                            for _ in 0..100 {
                                self.world.tick(0.05);
                            }
                        }
                        39..=73 if !self.hd && (self.shots <= 42 || self.verify_sumi) => {
                            self.menu = false;
                            self.world = World::default();
                            self.world.clear_view = self.shots >= 42;
                            self.choice.theme = Theme::Sumi;
                            self.choice.site = Site::Lu;
                            self.choice.season = Some(match self.shots {
                                43 => Season::Spring,
                                44 => Season::Summer,
                                45 => Season::Autumn,
                                47..=73 => Season::ALL[usize::from(self.shots - 47) % 4],
                                _ => Season::Winter,
                            });
                            self.period = Some(match self.shots {
                                41 => Period::Night,
                                42 => Period::Sunrise,
                                43 => Period::Noon,
                                45 => Period::Sunset,
                                _ => Period::Morning,
                            });
                            self.preview = Some(match self.shots {
                                40 | 46 => Weather::HeavySnow,
                                44 => Weather::Storm,
                                47..=73 => Weather::ALL[usize::from(self.shots - 47)],
                                _ => Weather::Clear,
                            });
                            self.wind_preview = Some(Wind::Gentle);
                            self.apply();
                            self.world.paper_light = self.world.bright as u8 as f32;
                            for _ in 0..80 {
                                self.world.tick(0.05)
                            }
                        }
                        _ => return iced::exit(),
                    }
                }
            }
            Msg::Resize(w, h) => self.size = (w, h),
            Msg::PollTray => {
                if let Some(a) = self.tray.as_ref().and_then(Tray::poll) {
                    return self.tray_action(a);
                }
            }
            Msg::CloseWindow(id) if Some(id) == self.window => {
                return if self.tray.as_ref().is_some_and(Tray::keep) {
                    self.hide()
                } else {
                    iced::exit()
                };
            }
            Msg::CloseWindow(_) => {}
            Msg::CheckWindow => {
                if let Some(t) = &mut self.tray {
                    t.sync(&self.report, self.cached, self.loading);
                }
                if self.configured && Utc::now().timestamp() >= self.next {
                    return self.refresh(false, false);
                }
                if let Some(id) = self.window {
                    return window::is_minimized(id).map(|b| Msg::Minimized(b.unwrap_or(false)));
                }
            }
            Msg::Minimized(b) => {
                self.minimized = b || self.window.is_none();
                if !self.minimized {
                    self.update_date();
                    self.update_light();
                }
            }
            Msg::Refresh => {
                self.menu = false;
                self.preview = None;
                self.wind_preview = None;
                self.period = None;
                self.apply();
                return self.refresh(false, true);
            }
            Msg::Loaded(result) => {
                self.loading = false;
                match result {
                    Ok(r) => {
                        self.day = 0;
                        self.hour = 0;
                        self.page = 0;
                        self.notice = "";
                        let now = Utc::now().timestamp();
                        self.next = now + r.remaining(now, interval(self.hourly)).max(60);
                        self.report = r;
                        self.cached = false;
                        self.apply();
                    }
                    Err(s) => {
                        self.cached = self.report.fetched != 0;
                        self.notice = s
                    }
                }
            }
            Msg::Open => {
                self.menu = false;
                let mut form = Form {
                    open_meteo: true,
                    hourly: true,
                    auto: true,
                    city: "苏州".into(),
                    ..Form::default()
                };
                if !self.verification
                    && let Ok(Some(mut a)) = Account::load()
                {
                    form.saved_key = !a.key.is_empty();
                    form.open_meteo = a.open_meteo;
                    form.host = Zeroizing::new(std::mem::take(&mut a.host));
                    form.city = a.city.clone();
                    form.auto = a.auto;
                    form.hourly = a.hourly;
                }
                self.settings = Some(form);
                self.world.disabled = true;
            }
            Msg::Save if !self.loading => {
                if let Some(form) = self.settings.as_mut() {
                    match Self::save(form) {
                        Ok(changed) => {
                            self.hourly = form.hourly;
                            if changed {
                                self.report = Arc::new(Report::demo());
                                self.cached = false
                            }
                            self.configured = true;
                            self.settings = None;
                            self.world.disabled = false;
                            self.preview = None;
                            self.wind_preview = None;
                            self.period = None;
                            self.apply();
                            return self.refresh(changed, true);
                        }
                        Err(e) => form.warning = e,
                    }
                }
            }
            Msg::CopyRepository => {
                if let Some(f) = self.settings.as_mut().filter(|f| f.about) {
                    f.copied = true;
                    return iced::clipboard::write(crate::REPOSITORY.to_owned());
                }
            }
            Msg::About | Msg::Escape if self.settings.as_ref().is_some_and(|f| f.about) => {
                if let Some(f) = &mut self.settings {
                    f.about = false;
                }
            }
            Msg::About => {
                if let Some(f) = &mut self.settings {
                    f.about = true;
                    f.copied = false;
                    f.confirm = false;
                }
            }
            Msg::Close | Msg::Escape => {
                self.menu = false;
                self.settings = None;
                self.world.disabled = false;
                self.world.clear_view = false;
            }
            Msg::Toggle if self.settings.is_none() => {
                self.menu = false;
                self.world.clear_view = !self.world.clear_view
            }
            Msg::Menu => self.menu = !self.menu,
            Msg::Art(choice) => {
                self.choice = choice;
                self.update_date();
                self.update_light();
                if let Err(e) = store::save(store::BACKGROUND, &choice) {
                    self.notice = e
                }
            }
            Msg::Page => {
                self.page = if self.page == 0 {
                    self.report.hours.len().saturating_sub(8)
                } else {
                    0
                };
                self.hour = self.page;
            }
            Msg::Day(i) => self.day = i,
            Msg::Hour(i) => self.hour = i,
            Msg::Shuffle => self.poems.shuffle(),
            Msg::FetchPoem => {
                if let Some((mood, id)) = self.poems.request() {
                    return Task::perform(crate::poetry::online(mood), move |result| {
                        Msg::PoemResult(id, result)
                    });
                }
            }
            Msg::PoemResult(id, result) => self.poems.receive(id, result),
            Msg::Live => {
                self.period = None;
                self.preview = None;
                self.wind_preview = None;
                self.menu = false;
                self.apply()
            }
            Msg::Time(p) => {
                self.period = p;
                self.apply()
            }
            Msg::Wind(wind) => {
                self.wind_preview = wind;
                self.apply()
            }
            Msg::Select(s) => {
                self.preview = s;
                self.apply()
            }
            Msg::Touch(x, y, d) => {
                if self.menu {
                    self.menu = false
                } else {
                    self.world.touch(x, y, d)
                }
            }
            other => {
                if let Some(f) = self.settings.as_mut() {
                    f.warning = "";
                    match other {
                        Msg::OpenMeteo(b) => f.open_meteo = b,
                        Msg::Host(s) => {
                            f.host.zeroize();
                            *f.host = s
                        }
                        Msg::Key(s) => {
                            f.key.zeroize();
                            *f.key = s
                        }
                        Msg::City(s) => f.city = s,
                        Msg::Auto(b) => f.auto = b,
                        Msg::Hourly(b) => f.hourly = b,
                        Msg::Reset => f.confirm = !f.confirm,
                        Msg::Forget if !self.loading && f.confirm => {
                            if let Err(e) = store::refresh_lock().and_then(|_lock| store::clear()) {
                                f.warning = e
                            } else {
                                self.configured = true;
                                self.choice = Choice::default();
                                self.day = 0;
                                self.hour = 0;
                                self.page = 0;
                                self.hourly = true;
                                self.settings = None;
                                self.world.disabled = false;
                                self.report = Arc::new(Report::demo());
                                self.preview = None;
                                self.wind_preview = None;
                                self.period = None;
                                self.cached = false;
                                self.notice = "";
                                self.apply();
                                return self.refresh(true, false);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        Task::none()
    }
}
