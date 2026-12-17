use super::{Action, Display};
use ksni::{
    Icon, MenuItem, ToolTip,
    blocking::TrayMethods,
    menu::{CheckmarkItem, StandardItem},
};
use std::{
    env, fs, io,
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
};

fn entry() -> io::Result<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
        .ok_or_else(|| io::Error::other("HOME"))?;
    Ok(base.join("autostart/qingzhou.desktop"))
}
pub(super) fn enabled() -> bool {
    entry().is_ok_and(|p| p.is_file())
}
pub(super) fn startup(on: bool) -> io::Result<()> {
    let file = entry()?;
    if !on {
        return fs::remove_file(file);
    }
    let exe = env::current_exe()?;
    let path = exe
        .to_str()
        .filter(|p| !p.contains(['\n', '\r']))
        .ok_or_else(|| io::Error::other("invalid path"))?;
    let path = path
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('$', "\\$")
        .replace('`', "\\`")
        .replace('%', "%%")
        .replace('\\', "\\\\");
    fs::create_dir_all(file.parent().unwrap())?;
    fs::write(
        file,
        format!(
            "[Desktop Entry]\nType=Application\nName=晴舟\nExec=\"{path}\" --tray\nIcon=qingzhou\nTerminal=false\n"
        ),
    )
}

struct Item {
    display: Display,
    tx: Sender<Action>,
}
impl ksni::Tray for Item {
    fn id(&self) -> String {
        "qingzhou".into()
    }
    fn title(&self) -> String {
        self.display.tip.lines().next().unwrap_or("晴舟").into()
    }
    fn icon_pixmap(&self) -> Vec<Icon> {
        let mut data = self.display.glyph.rgba();
        for pixel in data.chunks_exact_mut(4) {
            pixel.rotate_right(1)
        }
        vec![Icon {
            width: 32,
            height: 32,
            data,
        }]
    }
    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: self.title(),
            description: self
                .display
                .tip
                .lines()
                .skip(1)
                .collect::<Vec<_>>()
                .join("\n"),
            ..Default::default()
        }
    }
    fn activate(&mut self, _: i32, _: i32) {
        let _ = self.tx.send(Action::Toggle);
    }
    fn watcher_offline(&self, _: ksni::OfflineReason) -> bool {
        let _ = self.tx.send(Action::Lost);
        false
    }
    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut items = vec![];
        for (i, (a, label, check)) in self.display.menu().into_iter().enumerate() {
            if matches!(i, 2 | 5 | 7) {
                items.push(MenuItem::Separator)
            }
            let activate = Box::new(move |item: &mut Item| {
                let _ = item.tx.send(a);
            });
            items.push(if let Some(checked) = check {
                CheckmarkItem {
                    label: label.into(),
                    checked,
                    activate,
                    ..Default::default()
                }
                .into()
            } else {
                StandardItem {
                    label: label.into(),
                    activate,
                    ..Default::default()
                }
                .into()
            });
        }
        items
    }
}
// Keep blocking D-Bus calls outside iced's Tokio runtime.
pub(super) struct Backend {
    events: Receiver<Action>,
    updates: Sender<Display>,
}
impl Backend {
    pub(super) fn new(d: &Display) -> Option<Self> {
        let (tx, events) = mpsc::channel();
        let (updates, rx) = mpsc::channel();
        let (ready, wait) = mpsc::channel();
        let item = Item {
            display: d.clone(),
            tx,
        };
        std::thread::spawn(move || {
            let Ok(handle) = item.spawn() else { return };
            if ready.send(()).is_err() {
                return;
            }
            while !handle.is_closed() {
                match rx.recv_timeout(std::time::Duration::from_secs(1)) {
                    Ok(d) => {
                        if handle.update(move |i| i.display = d).is_none() {
                            break;
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(_) => break,
                }
            }
        });
        wait.recv_timeout(std::time::Duration::from_secs(3)).ok()?;
        Some(Self { events, updates })
    }
    pub(super) fn update(&self, d: &Display) {
        let _ = self.updates.send(d.clone());
    }
    pub(super) fn poll(&self) -> Option<Action> {
        match self.events.try_recv() {
            Ok(a) => Some(a),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(_) => Some(Action::Lost),
        }
    }
}
