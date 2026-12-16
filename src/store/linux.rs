//! Private XDG directories and an independent, local AES-256-GCM key.
use super::Result;
use openssl::{
    rand::rand_bytes,
    symm::{Cipher, decrypt_aead, encrypt_aead},
};
use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};
use zeroize::Zeroizing;

pub const KEY_LABEL: &str = "API Key  ·  本地加密，密钥文件仅当前用户可读";
pub const ACCOUNT: &str = "account.enc";
pub const CACHE: &str = "forecast.enc";
pub const USAGE: &str = "requests.enc";
pub const BACKGROUND: &str = "background.enc";

const PERMISSION: &str = "请检查晴舟数据目录的所有者和权限（0700）";
const KEY_ERROR: &str = "无法读取本机密钥，请检查密钥文件及权限（0600）";
const RANDOM_ERROR: &str = "系统无法生成加密随机数";
const HEADER: &[u8] = b"QZ01";
const NONCE_LEN: usize = 12;
const TAG_LEN: usize = 16;

#[cfg(not(test))]
fn root(var: &str, fallback: &str) -> Result<PathBuf> {
    let absolute = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    absolute(var)
        .or_else(|| absolute("HOME").map(|p| p.join(fallback)))
        .map(|p| p.join("qingzhou"))
        .ok_or("找不到 Linux 用户目录")
}

#[cfg(test)]
fn root(var: &str, _: &str) -> Result<PathBuf> {
    Ok(std::env::temp_dir().join(format!("qingzhou-{}-{var}", std::process::id())))
}

fn private_dir(path: PathBuf) -> Result<PathBuf> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&path)
        .map_err(|_| PERMISSION)?;
    let meta = path.symlink_metadata().map_err(|_| PERMISSION)?;
    // SAFETY: geteuid has no arguments or preconditions.
    if !meta.is_dir() || meta.uid() != unsafe { libc::geteuid() } || meta.mode() & 0o077 != 0 {
        return Err(PERMISSION);
    }
    Ok(path)
}
pub fn dir() -> Result<PathBuf> {
    private_dir(root("XDG_DATA_HOME", ".local/share")?)
}
fn key_path() -> Result<PathBuf> {
    Ok(private_dir(root("XDG_CONFIG_HOME", ".config")?)?.join("master.key"))
}

pub fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut f = File::options()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)
        .map_err(|_| "无法创建私有文件")?;
    if f.write_all(bytes).and_then(|_| f.sync_all()).is_err() {
        let _ = fs::remove_file(path);
        return Err("无法写入私有文件");
    }
    Ok(())
}
pub fn replace(temp: &Path, path: &Path) -> Result<()> {
    fs::rename(temp, path).map_err(|_| {
        let _ = fs::remove_file(temp);
        "无法替换加密文件"
    })
}

fn key(create: bool) -> Result<Zeroizing<[u8; 32]>> {
    let path = key_path()?;
    let mut bytes = Zeroizing::new([0; 32]);
    let open = || {
        File::options()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(&path)
    };
    let mut file = match open() {
        Ok(f) => f,
        Err(e) if create && e.kind() == ErrorKind::NotFound => {
            rand_bytes(bytes.as_mut()).map_err(|_| RANDOM_ERROR)?;
            let tmp = path.with_extension(format!("{:016x}.tmp", fastrand::u64(..)));
            write_private(&tmp, bytes.as_ref())?;
            // Publish only a complete key. If a second window won the race, use its key.
            let linked = fs::hard_link(&tmp, &path);
            let _ = fs::remove_file(&tmp);
            match linked {
                Ok(()) => return Ok(bytes),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => open().map_err(|_| KEY_ERROR)?,
                Err(_) => return Err("无法创建本地密钥"),
            }
        }
        Err(_) => return Err(KEY_ERROR),
    };
    let meta = file.metadata().map_err(|_| KEY_ERROR)?;
    // SAFETY: geteuid has no arguments or preconditions.
    if !meta.is_file()
        || meta.uid() != unsafe { libc::geteuid() }
        || meta.mode() & 0o077 != 0
        || meta.len() != 32
    {
        return Err(KEY_ERROR);
    }
    file.read_exact(bytes.as_mut()).map_err(|_| KEY_ERROR)?;
    Ok(bytes)
}

pub fn remove_key() -> Result<()> {
    match fs::remove_file(key_path()?) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err("无法清除本地密钥"),
        _ => Ok(()),
    }
}

pub fn transform(file: &str, input: &[u8], encrypt: bool) -> Result<Zeroizing<Vec<u8>>> {
    let cipher = Cipher::aes_256_gcm();
    let overhead = HEADER.len() + NONCE_LEN + TAG_LEN;
    if input.is_empty() || input.len() > 2_000_000 + if encrypt { 0 } else { overhead } {
        return Err("本地数据长度异常");
    }
    let key = key(encrypt)?;
    if encrypt {
        let mut nonce = [0; NONCE_LEN];
        rand_bytes(&mut nonce).map_err(|_| RANDOM_ERROR)?;
        let mut tag = [0; TAG_LEN];
        let data = encrypt_aead(
            cipher,
            key.as_ref(),
            Some(&nonce),
            file.as_bytes(),
            input,
            &mut tag,
        )
        .map_err(|_| "本地加密失败")?;
        Ok(Zeroizing::new([HEADER, &nonce, &tag, &data].concat()))
    } else {
        if input.len() <= overhead || !input.starts_with(HEADER) {
            return Err("加密文件格式错误");
        }
        let (nonce, rest) = input[HEADER.len()..].split_at(NONCE_LEN);
        let (tag, data) = rest.split_at(TAG_LEN);
        decrypt_aead(
            cipher,
            key.as_ref(),
            Some(nonce),
            file.as_bytes(),
            data,
            tag,
        )
        .map(Zeroizing::new)
        .map_err(|_| "本地数据校验失败，请检查密钥或重新配置")
    }
}

#[test]
fn files_are_private_and_bound_to_their_purpose() {
    let sealed = transform(CACHE, b"test report", true).unwrap();
    assert!(transform(ACCOUNT, &sealed, false).is_err());
    assert!(transform(CACHE, &sealed[..15], false).is_err());
    assert_eq!(dir().unwrap().metadata().unwrap().mode() & 0o777, 0o700);
    assert_eq!(
        key_path().unwrap().metadata().unwrap().mode() & 0o777,
        0o600
    );
}
