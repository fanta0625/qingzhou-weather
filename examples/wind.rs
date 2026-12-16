//! Capture three fixed-step runs of the actual scene shader at 24 fps.
#![allow(dead_code)]
#[path = "../src/atmosphere.rs"]
mod atmosphere;
#[path = "../src/background.rs"]
mod background;
#[path = "../src/landscape.rs"]
mod landscape;
#[path = "../src/lighting.rs"]
mod lighting;
#[path = "../src/limits.rs"]
mod limits;
#[path = "../src/scene.rs"]
mod scene;
#[path = "../src/store.rs"]
mod store;
#[path = "../src/weather.rs"]
mod weather;

use atmosphere::{Atmosphere, Weather, Wind};
use background::{Season, Site, Theme};
use iced::{
    Element, Fill, Task,
    widget::{column, container, shader, text},
    window,
};
use image::RgbaImage;
use scene::World;
const WINDS: [Wind; 3] = [Wind::Gentle, Wind::Moderate, Wind::Strong];
const FRAMES: usize = 144;
#[derive(Debug, Clone)]
enum Msg {
    Touch(f32, f32, bool),
    Next,
    Frame(window::Screenshot),
}
struct Capture {
    worlds: [World; 3],
    index: usize,
    waiting: bool,
    frame: RgbaImage,
}
impl Default for Capture {
    fn default() -> Self {
        std::fs::create_dir_all("target/wind").unwrap();
        let worlds = WINDS.map(|wind| {
            let mut w = World::default();
            w.scene.season = Season::Autumn;
            w.scene.theme = Theme::Ink;
            w.scene.site = Site::Huang;
            w.air = Atmosphere::resolve(&weather::Report::demo(), Some(Weather::Clear), Some(wind));
            w.sky = w.air.weather.sky();
            w.clear_view = true;
            w.disabled = true;
            w.bright = true;
            w.light = lighting::Light::at(
                9.,
                weather::Solar::daylight(6., 18.),
                Some(lighting::Period::Morning),
                w.sky,
            );
            for _ in 0..48 {
                w.tick(1. / 24.)
            }
            w
        });
        Self {
            worlds,
            index: 0,
            waiting: false,
            frame: RgbaImage::default(),
        }
    }
}
impl Capture {
    fn view(&self) -> Element<'_, Msg> {
        let i = self.index % 3;
        let label = format!(
            "{}    ·    {:.1} m/s",
            WINDS[i].name(),
            self.worlds[i].air.speed
        );
        column![
            container(text(label).size(21)).center_x(Fill).center_y(58),
            shader(&self.worlds[i]).width(Fill).height(Fill)
        ]
        .into()
    }
    fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::Next if !self.waiting => {
                self.waiting = true;
                return window::latest()
                    .and_then(window::screenshot)
                    .map(Msg::Frame);
            }
            Msg::Frame(s) => {
                let i = self.index % 3;
                let (w, h) = (s.size.width, s.size.height);
                let frame = RgbaImage::from_raw(w, h, s.rgba.to_vec()).unwrap();
                if i == 0 {
                    self.frame = RgbaImage::new(w * 3, h)
                }
                image::imageops::replace(&mut self.frame, &frame, i as i64 * w as i64, 0);
                if i == 2 {
                    self.frame
                        .save(format!("target/wind/frame_{:04}.png", self.index / 3))
                        .unwrap();
                }
                self.worlds[i].tick(1. / 24.);
                self.index += 1;
                if self.index == FRAMES * 3 {
                    return iced::exit();
                }
                self.waiting = false;
            }
            _ => {}
        }
        Task::none()
    }
}
fn main() -> iced::Result {
    iced::application(Capture::default, Capture::update, Capture::view)
        .title("晴舟 · 秋日风力对比")
        .theme(|_: &Capture| iced::Theme::Light)
        .default_font(iced::Font::with_name(if cfg!(windows) {
            "KaiTi"
        } else {
            "AR PL UKai CN"
        }))
        .window(window::Settings {
            size: iced::Size::new(384., 640.),
            resizable: false,
            ..Default::default()
        })
        .subscription(|_| {
            iced::time::every(std::time::Duration::from_millis(32)).map(|_| Msg::Next)
        })
        .run()
}
