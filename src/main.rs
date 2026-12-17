#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod app;
mod atmosphere;
mod background;
mod calendar;
mod dashboard;
mod landscape;
mod lighting;
mod limits;
mod palette;
mod poetry;
mod scene;
mod store;
mod tray;
mod ui;
mod weather;
use app::{App, Msg};
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
fn version() -> &'static str {
    option_env!("QINGZHOU_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
}
fn main() -> iced::Result {
    // Also works in a headless environment, before opening a window or reading the account.
    if std::env::args().nth(1).as_deref() == Some("--version") {
        let version = version();
        println!("qingzhou {version}");
        return Ok(());
    }
    iced::daemon(App::boot, App::update, App::view)
        .subscription(App::subscription)
        .title("晴舟   ·   四时江湖")
        .theme(|a: &App, _| {
            if a.palette().light {
                iced::Theme::Light
            } else {
                iced::Theme::Dark
            }
        })
        .default_font(iced::Font::with_name(if cfg!(target_os = "linux") {
            "Noto Sans CJK SC"
        } else {
            "Microsoft YaHei UI"
        }))
        .run()
}
fn window_settings() -> iced::window::Settings {
    iced::window::Settings {
        exit_on_close_request: false,
        size: if std::env::args().any(|s| s == "--verify-hd") {
            iced::Size::new(2560., 1440.)
        } else if std::env::args().any(|s| s == "--verify-sumi") {
            iced::Size::new(1920., 1080.)
        } else {
            iced::Size::new(1100., 694.)
        },
        min_size: Some(iced::Size::new(920., 560.)),
        position: iced::window::Position::Centered,
        #[cfg(target_os = "linux")]
        platform_specific: iced::window::settings::PlatformSpecific {
            application_id: "qingzhou".into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[test]
fn iced_colors_without_float16_in_float32() {
    use naga::valid::{Capabilities, ValidationFlags, Validator};
    macro_rules! shader {
        ($file:literal) => {
            include_str!(concat!("../vendor/iced_wgpu/src/shader/", $file, ".wgsl"))
        };
    }
    let color = shader!("color");
    let quad = shader!("quad");
    let vertex = shader!("vertex");
    let linear = shader!("color/linear_rgb");
    let triangle = shader!("triangle");
    let caps = Capabilities::all() - Capabilities::SHADER_FLOAT16_IN_FLOAT32;
    for parts in [
        vec![color, quad, vertex, shader!("quad/solid")],
        vec![quad, vertex, shader!("quad/gradient"), color, linear],
        vec![triangle, shader!("triangle/solid"), color],
        vec![triangle, shader!("triangle/gradient"), color, linear],
    ] {
        let source = parts.join("\n");
        let module = naga::front::wgsl::parse_str(&source).unwrap();
        Validator::new(ValidationFlags::all(), caps)
            .validate(&module)
            .unwrap();
    }
}
