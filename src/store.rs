//! Per-user encrypted settings, weather cache and request accounting.
use serde::{Serialize, de::DeserializeOwned};
use std::fs;
use zeroize::Zeroizing;

#[cfg(windows)]
#[path = "store/windows.rs"]
mod platform;
#[cfg(target_os = "linux")]
#[path = "store/linux.rs"]
mod platform;
pub use platform::{ACCOUNT, BACKGROUND, CACHE, USAGE};
pub const KEY_LABEL: &str = platform::KEY_LABEL;
use platform::{dir, transform};

pub type Result<T> = std::result::Result<T, &'static str>;

// The OS releases this cross-process lock on exit.
pub fn refresh_lock() -> Result<fs::File> {
    let mut options = fs::File::options();
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    let file = options
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir()?.join("refresh.lock"))
        .map_err(|_| "无法打开本机刷新锁")?;
    file.try_lock()
        .map_err(|_| "另一个晴舟窗口正在更新，请稍候")?;
    Ok(file)
}

pub fn save<T: Serialize>(file: &str, value: &T) -> Result<()> {
    let bytes = Zeroizing::new(serde_json::to_vec(value).map_err(|_| "无法编码配置")?);
    let sealed = transform(file, &bytes, true)?;
    let path = dir()?.join(file);
    let temp = path.with_extension(format!("{:016x}.tmp", fastrand::u64(..)));
    #[cfg(windows)]
    fs::write(&temp, &sealed).map_err(|_| "无法写入加密文件")?;
    #[cfg(target_os = "linux")]
    platform::write_private(&temp, &sealed)?;
    platform::replace(&temp, &path)
}
pub fn load<T: DeserializeOwned>(file: &str) -> Result<Option<T>> {
    let path = dir()?.join(file);
    match fs::read(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err("无法读取本地配置"),
        Ok(bytes) => serde_json::from_slice(&transform(file, &bytes, false)?)
            .map(Some)
            .map_err(|_| "配置格式错误，请重新设置"),
    }
}
pub fn remove(file: &str) -> Result<()> {
    match fs::remove_file(dir()?.join(file)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err("无法清除本地数据"),
        _ => Ok(()),
    }
}
pub fn clear() -> Result<()> {
    for file in [CACHE, ACCOUNT, BACKGROUND, USAGE, "tray.enc"] {
        remove(file)?;
    }
    #[cfg(target_os = "linux")]
    platform::remove_key()?;
    Ok(())
}
#[test]
fn randomized_authenticated_encryption() {
    let a = b"test-only-credential";
    let mut x = transform(ACCOUNT, a, true).unwrap();
    assert_ne!(
        x.as_slice(),
        transform(ACCOUNT, a, true).unwrap().as_slice()
    );
    assert!(!x.windows(a.len()).any(|b| b == a));
    assert_eq!(transform(ACCOUNT, &x, false).unwrap().as_slice(), a);
    let i = x.len() / 2;
    x[i] ^= 1;
    assert!(transform(ACCOUNT, &x, false).is_err());
}

#[test]
fn encrypted_file_roundtrip() {
    use crate::weather::Account;
    let mut data = Account {
        open_meteo: false,
        host: "test.xy.qweatherapi.com".into(),
        key: "simulated-key-only".into(),
        auto: false,
        city: "杭州".into(),
        hourly: false,
    };
    save(ACCOUNT, &data).unwrap();
    let raw = fs::read(dir().unwrap().join(ACCOUNT)).unwrap();
    for text in [&data.host, &data.key, &data.city] {
        assert!(!raw.windows(text.len()).any(|a| a == text.as_bytes()));
    }
    let read = load::<Account>(ACCOUNT).unwrap().unwrap();
    assert!(read.city == data.city && read.key == data.key && read.host == data.host);
    data.city = "厦门".into();
    save(ACCOUNT, &data).unwrap();
    assert_eq!(load::<Account>(ACCOUNT).unwrap().unwrap().city, "厦门");
    remove(ACCOUNT).unwrap();
    assert!(load::<Account>(ACCOUNT).unwrap().is_none());
}
