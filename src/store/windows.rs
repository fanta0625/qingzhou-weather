use super::Result;
use std::{
    fs,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::LocalFree, Security::Cryptography::*, Storage::FileSystem::*,
};
use zeroize::{Zeroize, Zeroizing};
pub const KEY_LABEL: &str = "API Key  ·  Windows 当前用户加密保存";
pub const ACCOUNT: &str = "account.dpapi";
pub const CACHE: &str = "forecast.dpapi";
pub const USAGE: &str = "requests.dpapi";
pub const BACKGROUND: &str = "background.dpapi";

pub fn dir() -> Result<PathBuf> {
    #[cfg(not(test))]
    let path = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("未找到 Windows 用户目录")?)
        .join("Qingzhou");
    #[cfg(test)]
    let path = PathBuf::from("target").join(format!("test-profile-{}", std::process::id()));
    fs::create_dir_all(&path).map_err(|_| "无法创建应用数据目录")?;
    Ok(path)
}
pub fn transform(_file: &str, input: &[u8], encrypt: bool) -> Result<Zeroizing<Vec<u8>>> {
    if input.is_empty() || input.len() > 2_000_000 {
        return Err("本地数据长度异常");
    }
    let src = CRYPT_INTEGER_BLOB {
        cbData: input.len() as u32,
        pbData: input.as_ptr().cast_mut(),
    };
    let mut dst = CRYPT_INTEGER_BLOB::default();
    // SAFETY: DPAPI reads src during this call and returns a LocalAlloc buffer.
    // No LOCAL_MACHINE flag: only the signed-in Windows user's profile is used.
    unsafe {
        let ok = if encrypt {
            CryptProtectData(
                &src,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut dst,
            )
        } else {
            CryptUnprotectData(
                &src,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut dst,
            )
        };
        if ok == 0 || dst.pbData.is_null() {
            return Err("Windows 无法加解密，请用原账户登录或重新配置");
        }
        let bytes = std::slice::from_raw_parts_mut(dst.pbData, dst.cbData as usize);
        let copy = Zeroizing::new(bytes.to_vec());
        bytes.zeroize();
        LocalFree(dst.pbData.cast());
        Ok(copy)
    }
}
pub fn replace(temp: &Path, path: &Path) -> Result<()> {
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<u16>>();
    // Both paths are NUL-terminated UTF-16 and live until the call returns.
    if unsafe {
        MoveFileExW(
            wide(temp).as_ptr(),
            wide(path).as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    } == 0
    {
        let _ = fs::remove_file(temp);
        return Err("无法替换加密文件");
    }
    Ok(())
}
