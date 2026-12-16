//! Updates from GitHub Releases: on start-up (or from the menu's "Buscar actualizaciones"),
//! ask which release is the latest; if it's newer, the top bar offers it with its notes,
//! and "Actualizar ahora" downloads it over the installed copy and restarts the app.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const REPO: &str = "abrahandejesusaparicio-code/burden-over";

/// The release file this platform updates itself from: the same one people download.
#[cfg(windows)]
const ASSET: &str = "BurdenOver-Windows.exe";
#[cfg(not(windows))]
const ASSET: &str = "BurdenOver-Linux.zip";
/// The program inside the Linux zip.
#[cfg(not(windows))]
const ZIPPED: &str = "BurdenOver";

#[derive(Clone, PartialEq, Debug)]
pub enum State {
    /// Up to date, dismissed, or the check couldn't run: nothing to show.
    Idle,
    /// A check the student asked for is running.
    Checking,
    Available(String),
    /// 0.0–1.0 (or < 0 when the size is unknown)
    Downloading(f32),
    Restarting,
    /// (what went wrong, the version to retry)
    Failed(String, String),
}

#[derive(Clone)]
pub struct Updater {
    state: Arc<Mutex<State>>,
    /// what's new in the available version, from its release notes
    notes: Arc<Mutex<String>>,
    /// one-off answer to a manual check ("Ya tienes la última versión")
    message: Arc<Mutex<Option<String>>>,
    ctx: eframe::egui::Context,
}

fn agent(redirects: u32) -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig};
    ureq::Agent::config_builder()
        .tls_config(TlsConfig::builder().root_certs(RootCerts::WebPki).build())
        .timeout_connect(Some(Duration::from_secs(15)))
        .max_redirects(redirects)
        .http_status_as_error(false)
        .user_agent(concat!("burden-over/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

fn parse(v: &str) -> Option<(u64, u64, u64)> {
    let mut it = v.trim().trim_start_matches('v').split('.').map(|n| n.parse::<u64>().ok());
    Some((it.next()??, it.next()??, it.next().flatten().unwrap_or(0)))
}

pub fn current() -> String {
    std::env::var("BO_FAKE_VERSION").unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string())
}

/// The tag of the latest release ("v1.2.0"). Uses the web redirect, not the API, so a
/// classroom behind one IP doesn't hit GitHub's API rate limit.
fn latest_tag() -> Option<String> {
    let r = agent(0).get(format!("https://github.com/{REPO}/releases/latest")).call().ok()?;
    let loc = r.headers().get("location")?.to_str().ok()?;
    let tag = loc.trim_end_matches('/').rsplit('/').next()?.to_string();
    parse(&tag).map(|_| tag)
}

/// The "Nuevo" part of a release's notes as plain lines (best effort; "" if unavailable).
fn notes_for(tag: &str) -> String {
    let url = format!("https://api.github.com/repos/{REPO}/releases/tags/{tag}");
    let Ok(mut r) = agent(5).get(&url).header("Accept", "application/vnd.github+json").call() else { return String::new() };
    if r.status() != 200 {
        return String::new();
    }
    let body = r.body_mut().read_to_string().ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    clean_notes(body.as_ref().and_then(|v| v["body"].as_str()).unwrap_or(""))
}

/// Markdown release notes → a few short plain lines: top-level points only (first
/// sentence each), no headings, tables, emoji (the app's font has none) or downloads part.
fn clean_notes(md: &str) -> String {
    let is_emoji = |c: char| matches!(c as u32, 0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2B00..=0x2BFF | 0xFE0F | 0x200D);
    md.lines()
        .take_while(|l| !l.trim().to_lowercase().starts_with("### descargas"))
        // sub-points are indented: skip them
        .filter(|l| !l.starts_with([' ', '\t']))
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with('|'))
        .map(|l| {
            let bullet = l.starts_with("- ") || l.starts_with("* ");
            let text: String = l.trim_start_matches(['-', '*', ' ']).replace("**", "").replace(['`', '*'], "").chars().filter(|c| !is_emoji(*c)).collect();
            let text = text.trim();
            let first = match text.find(". ") {
                Some(i) => &text[..=i],
                None => text,
            };
            if bullet { format!("•  {first}") } else { first.to_string() }
        })
        .take(4)
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_are_short_and_plain() {
        let md = "## 🌅 Burden Over 1.1.0\n\n### Nuevo\n- 🔐 **Recordar mis datos**: entras una vez y listo. Si expira, entra sola.\n  - En Windows va cifrada.\n- 🔄 **Se actualiza sola**: un clic.\n\n### Descargas\n| a | b |\nOtra cosa.";
        assert_eq!(clean_notes(md), "•  Recordar mis datos: entras una vez y listo.\n•  Se actualiza sola: un clic.");
    }

    /// Uses the zip package.sh builds, when there is one.
    #[cfg(not(windows))]
    #[test]
    fn unzips_the_linux_release() {
        let Ok(zip) = std::fs::read("dist/BurdenOver-Linux.zip") else { return };
        let exe = unzip_one(&zip, ZIPPED).expect("BurdenOver inside the zip");
        assert!(exe.starts_with(b"\x7fELF"));
        assert!(unzip_one(&zip, "nope").is_none());
        assert!(unzip_one(&zip[..zip.len() - 30], ZIPPED).is_none());
    }

    #[test]
    fn versions_compare_numerically() {
        assert!(parse("v1.10.0") > parse("1.9.9"));
        assert!(parse("v1.1.0") == parse("1.1"));
        assert!(parse("releases").is_none());
    }
}

/// Where the update goes: the installed copy (what the shortcuts open).
fn target() -> PathBuf {
    std::env::var_os("BO_UPDATE_TARGET").map(PathBuf::from).unwrap_or_else(crate::install::installed_exe)
}

/// Updates only make sense for the installed app, not a dev build or demo.
pub fn enabled(demo: bool) -> bool {
    if std::env::var("BO_FORCE_UPDATE").is_ok() {
        return true;
    }
    let dev = std::env::current_exe().is_ok_and(|e| e.components().any(|c| c.as_os_str() == "target"));
    !demo && !dev && std::env::var("BO_NO_UPDATE").is_err()
}

/// Leftover from replacing a running .exe on Windows (see `swap`).
pub fn cleanup() {
    let _ = std::fs::remove_file(target().with_extension("old"));
}

impl Updater {
    pub fn new(ctx: eframe::egui::Context, check: bool) -> Self {
        let u = Self {
            state: Arc::new(Mutex::new(State::Idle)),
            notes: Arc::default(),
            message: Arc::default(),
            ctx,
        };
        if check {
            u.check(false);
        } else if std::env::var("BO_MANUAL_CHECK").is_ok() {
            // test hook: as if "Buscar actualizaciones" was clicked
            u.check(true);
        }
        u
    }

    /// `manual`: the student asked, so show "Buscando…" and always answer.
    pub fn check(&self, manual: bool) {
        if !matches!(self.state(), State::Idle | State::Failed(..)) {
            return;
        }
        if manual {
            self.set(State::Checking);
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let tag = latest_tag();
            match &tag {
                Some(t) if parse(t) > parse(&current()) => {
                    *me.notes.lock().unwrap() = notes_for(t);
                    me.set(State::Available(t.trim_start_matches('v').to_string()));
                    // test hook: press "Actualizar" by itself
                    if std::env::var("BO_AUTOUPDATE").is_ok() {
                        me.install();
                    }
                    return;
                }
                Some(_) if manual => me.say(format!("Ya tienes la última versión ({}).", current())),
                None if manual => me.say("No pude buscar actualizaciones. ¿Hay internet?".into()),
                _ => {}
            }
            if me.state() == State::Checking {
                me.set(State::Idle);
            }
        });
    }

    fn say(&self, m: String) {
        *self.message.lock().unwrap() = Some(m);
        self.ctx.request_repaint();
    }

    /// The answer to a manual check, once.
    pub fn take_message(&self) -> Option<String> {
        self.message.lock().unwrap().take()
    }

    pub fn notes(&self) -> String {
        self.notes.lock().unwrap().clone()
    }

    /// "Más tarde": hide the offer until the next start (or the next manual check).
    pub fn dismiss(&self) {
        if matches!(self.state(), State::Available(_) | State::Failed(..)) {
            self.set(State::Idle);
        }
    }

    pub fn state(&self) -> State {
        self.state.lock().unwrap().clone()
    }

    fn set(&self, s: State) {
        *self.state.lock().unwrap() = s;
        self.ctx.request_repaint();
    }

    /// Download, swap in, restart. Runs in the background.
    pub fn install(&self) {
        let (State::Available(ver) | State::Failed(_, ver)) = self.state() else { return };
        self.set(State::Downloading(0.0));
        let me = self.clone();
        std::thread::spawn(move || match me.download_and_swap(&ver) {
            Ok(exe) => {
                me.set(State::Restarting);
                let started = std::process::Command::new(&exe)
                    .args(std::env::args_os().skip(1))
                    .env("BO_NOTE", format!("Burden Over se actualizó a la versión {ver}."))
                    // test hooks must not make the new copy update itself again
                    .env_remove("BO_AUTOUPDATE")
                    .env_remove("BO_FAKE_VERSION")
                    .spawn();
                match started {
                    Ok(_) => me.ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Close),
                    Err(_) => me.set(State::Failed("Ya está actualizada: ábrela de nuevo.".into(), ver)),
                }
            }
            Err(e) => me.set(State::Failed(e, ver)),
        });
    }

    fn download_and_swap(&self, ver: &str) -> Result<PathBuf, String> {
        let url = format!("https://github.com/{REPO}/releases/download/v{ver}/{ASSET}");
        let mut resp = agent(10).get(&url).call().map_err(|_| "No pude descargarla.".to_string())?;
        if resp.status() != 200 {
            return Err("No encontré la descarga.".into());
        }
        let total = resp.body().content_length();
        let mut reader = resp.body_mut().with_config().limit(300 * 1024 * 1024).reader();
        let mut data = Vec::with_capacity(total.unwrap_or(0) as usize);
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = reader.read(&mut buf).map_err(|_| "Se cortó la descarga.".to_string())?;
            if n == 0 {
                break;
            }
            data.extend_from_slice(&buf[..n]);
            self.set(State::Downloading(total.map_or(-1.0, |t| data.len() as f32 / t.max(1) as f32)));
        }
        if total.is_some_and(|t| t != data.len() as u64) {
            return Err("Se cortó la descarga.".into());
        }
        #[cfg(not(windows))]
        let data = unzip_one(&data, ZIPPED).ok_or_else(|| "La descarga no es válida.".to_string())?;
        // a real program for this platform, not an error page
        let magic: &[u8] = if cfg!(windows) { b"MZ" } else { b"\x7fELF" };
        if data.len() < 1024 * 1024 || !data.starts_with(magic) {
            return Err("La descarga no es válida.".into());
        }
        let exe = target();
        swap(&exe, &data).map_err(|e| format!("No pude reemplazarla ({e})."))?;
        Ok(exe)
    }
}

/// The bytes of the file `name` inside a .zip (stored or deflated), read through the
/// zip's central directory. None if it's missing or the archive is damaged.
#[cfg(not(windows))]
fn unzip_one(zip: &[u8], name: &str) -> Option<Vec<u8>> {
    let u16_at = |i: usize| Some(u16::from_le_bytes(zip.get(i..i + 2)?.try_into().ok()?) as usize);
    let u32_at = |i: usize| Some(u32::from_le_bytes(zip.get(i..i + 4)?.try_into().ok()?) as usize);
    // the end-of-central-directory record sits in the last 22 bytes, before an optional comment
    let last = zip.len().checked_sub(22)?;
    let eocd = (0..=last).rev().take(66_000).find(|&i| u32_at(i) == Some(0x0605_4b50))?;
    let entries = u16_at(eocd + 10)?;
    let mut p = u32_at(eocd + 16)?;
    for _ in 0..entries {
        if u32_at(p)? != 0x0201_4b50 {
            return None;
        }
        let (method, packed, size) = (u16_at(p + 10)?, u32_at(p + 20)?, u32_at(p + 24)?);
        let (n, e, c) = (u16_at(p + 28)?, u16_at(p + 30)?, u16_at(p + 32)?);
        let local = u32_at(p + 42)?;
        if zip.get(p + 46..p + 46 + n)? == name.as_bytes() {
            if u32_at(local)? != 0x0403_4b50 {
                return None;
            }
            let start = local + 30 + u16_at(local + 26)? + u16_at(local + 28)?;
            let raw = zip.get(start..start.checked_add(packed)?)?;
            let out = match method {
                0 => raw.to_vec(),
                8 => miniz_oxide::inflate::decompress_to_vec_with_limit(raw, size).ok()?,
                _ => return None,
            };
            return (out.len() == size).then_some(out);
        }
        p += 46 + n + e + c;
    }
    None
}

/// Put `data` at `exe`, even while `exe` is the program running right now.
fn swap(exe: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(d) = exe.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = exe.with_extension("download");
    std::fs::write(&tmp, data)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))?;
    }
    // Windows won't overwrite a running .exe but lets it be renamed: move it aside first
    #[cfg(windows)]
    let old = exe.with_extension("old");
    #[cfg(windows)]
    {
        let _ = std::fs::remove_file(&old);
        if exe.exists() {
            std::fs::rename(exe, &old)?;
        }
    }
    let r = std::fs::rename(&tmp, exe);
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
        #[cfg(windows)]
        let _ = std::fs::rename(&old, exe);
    }
    r
}
