//! "Recordar mis datos": the saved ULatina ID and password, so an expired session
//! renews itself and the login card comes pre-filled.
//! Windows: encrypted with DPAPI, so only this Windows user account can read it.
//! Linux: a file only this user can read (0600), next to the session token.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Creds {
    pub user: String,
    /// empty = only the ID is remembered
    #[serde(default)]
    pub pass: String,
}

fn file() -> PathBuf {
    crate::engine::config_dir().join("credentials")
}

pub fn load() -> Option<Creds> {
    let raw = std::fs::read(file()).ok()?;
    let plain = unprotect(&raw)?;
    serde_json::from_slice::<Creds>(&plain).ok().filter(|c| !c.user.trim().is_empty())
}

pub fn save(c: &Creds) {
    let Ok(json) = serde_json::to_vec(c) else { return };
    let Some(data) = protect(&json) else { return };
    let _ = std::fs::create_dir_all(crate::engine::config_dir());
    let _ = std::fs::write(file(), data);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(file(), std::fs::Permissions::from_mode(0o600));
    }
}

/// Keep the ID (so the card stays pre-filled) but drop the password.
pub fn forget_password() {
    if let Some(mut c) = load() {
        c.pass.clear();
        save(&c);
    }
}

#[cfg(not(windows))]
fn protect(data: &[u8]) -> Option<Vec<u8>> {
    Some(data.to_vec())
}

#[cfg(not(windows))]
fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
    Some(data.to_vec())
}

#[cfg(windows)]
fn protect(data: &[u8]) -> Option<Vec<u8>> {
    dpapi(data, true)
}

#[cfg(windows)]
fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
    dpapi(data, false)
}

#[cfg(windows)]
fn dpapi(data: &[u8], encrypt: bool) -> Option<Vec<u8>> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };
    let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: null_mut() };
    // SAFETY: `input` points at `data`, which outlives the call; DPAPI allocates `out`
    // with LocalAlloc, and we copy it out before freeing it exactly once.
    unsafe {
        let ok = if encrypt {
            CryptProtectData(&input, null(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        } else {
            CryptUnprotectData(&input, null_mut(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        };
        if ok == 0 || out.pbData.is_null() {
            return None;
        }
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData as _);
        Some(v)
    }
}
