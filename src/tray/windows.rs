use super::{Action, Display};
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};
use winreg::{RegKey, enums::HKEY_CURRENT_USER};
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub(super) fn enabled() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(RUN)
        .and_then(|k| k.get_value::<String, _>("Qingzhou"))
        .is_ok()
}
pub(super) fn startup(on: bool) -> std::io::Result<()> {
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN)?;
    if on {
        key.set_value(
            "Qingzhou",
            &format!(r#""{}" --tray"#, std::env::current_exe()?.display()),
        )
    } else {
        key.delete_value("Qingzhou")
    }
}

pub(super) struct Backend {
    tray: TrayIcon,
    items: Vec<(Action, Option<CheckMenuItem>)>,
}
fn icon(d: &Display) -> Option<Icon> {
    Icon::from_rgba(d.glyph.rgba(), 32, 32).ok()
}
impl Backend {
    pub(super) fn new(d: &Display) -> Option<Self> {
        let menu = Menu::new();
        let mut items = Vec::new();
        for (i, (action, label, checked)) in d.menu().into_iter().enumerate() {
            if matches!(i, 2 | 5 | 7) {
                menu.append(&PredefinedMenuItem::separator()).ok()?;
            }
            let id = i.to_string();
            let check = if let Some(value) = checked {
                let item = CheckMenuItem::with_id(id, label, true, value, None);
                menu.append(&item).ok()?;
                Some(item)
            } else {
                menu.append(&MenuItem::with_id(id, label, true, None))
                    .ok()?;
                None
            };
            items.push((action, check));
        }
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip(&d.tip)
            .with_icon(icon(d)?)
            .build()
            .ok()?;
        Some(Self { tray, items })
    }
    pub(super) fn update(&self, d: &Display) {
        let _ = self.tray.set_tooltip(Some(&d.tip));
        if let Some(i) = icon(d) {
            let _ = self.tray.set_icon(Some(i));
        }
        for ((_, item), (_, _, checked)) in self.items.iter().zip(d.menu()) {
            if let (Some(item), Some(v)) = (item, checked) {
                item.set_checked(v)
            }
        }
    }
    pub(super) fn poll(&self) -> Option<Action> {
        if let Ok(e) = MenuEvent::receiver().try_recv() {
            return Some(self.items.get(e.id.0.parse::<usize>().ok()?)?.0);
        }
        while let Ok(e) = TrayIconEvent::receiver().try_recv() {
            if matches!(
                e,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                return Some(Action::Toggle);
            }
        }
        None
    }
}
