//! Self-install: the first time someone opens the downloaded file, the app copies
//! itself to a permanent place and creates its shortcuts (desktop + app menu /
//! Start Menu). Opening a newer download later updates the installed copy.

use std::path::{Path, PathBuf};

pub const APP: &str = "Burden Over";
const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

pub enum Outcome {
    /// Running from the installed copy, nothing to do.
    Installed,
    /// Just installed for the first time.
    Fresh { desktop: bool },
    /// Replaced an older installed copy.
    Updated,
    /// Running from a dev build or install disabled.
    Skipped,
    Failed(String),
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

fn same_bytes(a: &Path, b: &Path) -> bool {
    match (std::fs::metadata(a), std::fs::metadata(b)) {
        (Ok(x), Ok(y)) if x.len() == y.len() => std::fs::read(a).ok() == std::fs::read(b).ok(),
        _ => false,
    }
}

/// Copy via a temp file + rename, so it works even if the target is running.
fn put(src: &Path, dst: &Path) -> std::io::Result<()> {
    if let Some(d) = dst.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = dst.with_extension("new");
    std::fs::copy(src, &tmp)?;
    std::fs::rename(&tmp, dst)
}

fn write_if_changed(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if std::fs::read(path).ok().as_deref() == Some(bytes) {
        return Ok(());
    }
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(path, bytes)
}

pub fn ensure_installed() -> Outcome {
    let Ok(exe) = std::env::current_exe() else { return Outcome::Skipped };
    let force = std::env::var("BO_FORCE_INSTALL").is_ok();
    let dev = exe.components().any(|c| c.as_os_str() == "target");
    if !force && (dev || std::env::var("BO_NO_INSTALL").is_ok() || std::env::var("BO_SHOT").is_ok()) {
        return Outcome::Skipped;
    }
    let target = installed_exe();
    if same_file(&exe, &target) {
        // keep shortcuts in place even if the app was started from its installed copy
        let _ = shortcuts(&target, false);
        return Outcome::Installed;
    }
    let existed = target.exists();
    if !(existed && same_bytes(&exe, &target)) {
        if let Err(e) = put(&exe, &target) {
            return Outcome::Failed(format!("No se pudo instalar: {e}"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755));
        }
    }
    match shortcuts(&target, !existed) {
        Ok(desktop) if !existed => Outcome::Fresh { desktop },
        Ok(_) => Outcome::Updated,
        Err(e) => Outcome::Failed(format!("No se pudieron crear los accesos directos: {e}")),
    }
}

// ------------------------------------------------------------------ Linux / other Unix

#[cfg(not(windows))]
pub fn installed_exe() -> PathBuf {
    dirs::executable_dir()
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".local/bin"))
        .join("burden-over")
}

#[cfg(not(windows))]
fn icon_path() -> PathBuf {
    dirs::data_dir().unwrap_or_default().join("icons/hicolor/256x256/apps/burden-over.png")
}

#[cfg(not(windows))]
fn menu_entry() -> PathBuf {
    dirs::data_dir().unwrap_or_default().join("applications/burden-over.desktop")
}

#[cfg(not(windows))]
fn desktop_entry() -> Option<PathBuf> {
    let home = dirs::home_dir().unwrap_or_default();
    [dirs::desktop_dir(), Some(home.join("Desktop")), Some(home.join("Escritorio"))]
        .into_iter()
        .flatten()
        .find(|d| d.is_dir())
        .map(|d| d.join("burden-over.desktop"))
}

/// Returns whether a desktop shortcut exists afterwards.
#[cfg(not(windows))]
fn shortcuts(exe: &Path, fresh: bool) -> std::io::Result<bool> {
    use std::os::unix::fs::PermissionsExt;
    write_if_changed(&icon_path(), ICON_PNG)?;
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName={APP}\nComment=Envía tus encuestas pendientes de Moodle ULatina en un solo paso\nExec=\"{}\"\nIcon={}\nStartupWMClass=burden-over\nTerminal=false\nCategories=Education;Utility;\n",
        exe.display(),
        icon_path().display()
    );
    write_if_changed(&menu_entry(), entry.as_bytes())?;
    let _ = std::process::Command::new("update-desktop-database").arg(menu_entry().parent().unwrap()).output();
    let Some(desk) = desktop_entry() else { return Ok(false) };
    // only create the desktop icon on first install; if they deleted it, respect that
    if fresh || desk.exists() {
        write_if_changed(&desk, entry.as_bytes())?;
        std::fs::set_permissions(&desk, std::fs::Permissions::from_mode(0o755))?;
        // GNOME/Nautilus wants launchers marked trusted before they run on double-click
        let _ = std::process::Command::new("gio").args(["set"]).arg(&desk).args(["metadata::trusted", "true"]).output();
    }
    Ok(desk.exists())
}

#[cfg(not(windows))]
pub fn uninstall() -> Result<(), String> {
    for p in [Some(menu_entry()), desktop_entry(), Some(icon_path()), Some(installed_exe())].into_iter().flatten() {
        let _ = std::fs::remove_file(p);
    }
    let _ = std::fs::remove_dir_all(crate::engine::config_dir());
    let _ = std::process::Command::new("update-desktop-database").arg(menu_entry().parent().unwrap()).output();
    Ok(())
}

// ------------------------------------------------------------------ Windows

#[cfg(windows)]
fn install_dir() -> PathBuf {
    dirs::data_local_dir().unwrap_or_default().join("Programs").join(APP)
}

#[cfg(windows)]
pub fn installed_exe() -> PathBuf {
    install_dir().join(format!("{APP}.exe"))
}

#[cfg(windows)]
fn start_menu_link() -> PathBuf {
    dirs::data_dir().unwrap_or_default().join(r"Microsoft\Windows\Start Menu\Programs").join(format!("{APP}.lnk"))
}

#[cfg(windows)]
fn desktop_link() -> Option<PathBuf> {
    dirs::desktop_dir().filter(|d| d.is_dir()).map(|d| d.join(format!("{APP}.lnk")))
}

#[cfg(windows)]
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\BurdenOver";

#[cfg(windows)]
fn make_link(exe: &Path, at: &Path) -> std::io::Result<()> {
    let mut l = mslnk::ShellLink::new(exe).map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    l.set_working_dir(Some(install_dir().display().to_string()));
    l.set_icon_location(Some(exe.display().to_string()));
    l.set_name(Some("Envía tus encuestas pendientes de Moodle ULatina".into()));
    if let Some(d) = at.parent() {
        std::fs::create_dir_all(d)?;
    }
    l.create_lnk(at).map_err(|e| std::io::Error::other(format!("{e:?}")))
}

#[cfg(windows)]
fn shortcuts(exe: &Path, fresh: bool) -> std::io::Result<bool> {
    let _ = ICON_PNG;
    let _ = write_if_changed;
    if !start_menu_link().exists() || fresh {
        make_link(exe, &start_menu_link())?;
    }
    let desk = desktop_link();
    if let Some(d) = &desk {
        if fresh {
            make_link(exe, d)?;
        }
    }
    // "Apps & features" entry, so it can be removed like any program
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    if let Ok((k, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(UNINSTALL_KEY) {
        let _ = k.set_value("DisplayName", &APP);
        let _ = k.set_value("DisplayIcon", &exe.display().to_string());
        let _ = k.set_value("DisplayVersion", &env!("CARGO_PKG_VERSION"));
        let _ = k.set_value("Publisher", &APP);
        let _ = k.set_value("InstallLocation", &install_dir().display().to_string());
        let _ = k.set_value("UninstallString", &format!("\"{}\" --uninstall", exe.display()));
        let _ = k.set_value("NoModify", &1u32);
        let _ = k.set_value("NoRepair", &1u32);
    }
    Ok(desk.is_some_and(|d| d.exists()))
}

#[cfg(windows)]
pub fn uninstall() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let _ = std::fs::remove_file(start_menu_link());
    if let Some(d) = desktop_link() {
        let _ = std::fs::remove_file(d);
    }
    let _ = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).delete_subkey_all(UNINSTALL_KEY);
    let _ = std::fs::remove_dir_all(crate::engine::config_dir());
    // a running .exe can't delete itself: let a hidden cmd do it once we've exited
    let dir = install_dir();
    let _ = std::process::Command::new("cmd")
        .args(["/C", &format!("timeout /t 2 /nobreak > NUL & rmdir /s /q \"{}\"", dir.display())])
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .spawn();
    Ok(())
}
