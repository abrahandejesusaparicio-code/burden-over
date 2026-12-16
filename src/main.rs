// No console window on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]
// egui 0.38 deprecates Id::new in favour of salts; plain hashed ids are what we want here.
#![allow(deprecated)]

mod app;
mod bot;
mod creds;
mod draw;
mod engine;
mod install;
mod moodle;
mod update;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

fn fonts() -> FontDefinitions {
    let mut f = FontDefinitions::default();
    let faces: [(&str, &'static [u8]); 5] = [
        ("inter", include_bytes!("../assets/inter-latin-400-normal.ttf")),
        ("inter-m", include_bytes!("../assets/inter-latin-500-normal.ttf")),
        ("inter-sb", include_bytes!("../assets/inter-latin-600-normal.ttf")),
        ("serif", include_bytes!("../assets/newsreader-latin-500-normal.ttf")),
        ("serif-i", include_bytes!("../assets/newsreader-latin-500-italic.ttf")),
    ];
    let fallback: Vec<String> = f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (name, bytes) in faces {
        f.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
        let mut fam = vec![name.to_string()];
        fam.extend(fallback.iter().cloned());
        f.families.insert(FontFamily::Name(name.into()), fam);
    }
    f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "inter".into());
    f
}

fn main() -> eframe::Result {
    if std::env::args().any(|a| a == "--uninstall") {
        let _ = install::uninstall();
        return Ok(());
    }
    let demo = std::env::args().any(|a| a == "--demo");
    update::cleanup();
    let menu = if cfg!(windows) { "el menú Inicio" } else { "el menú de aplicaciones" };
    let note = match if demo { install::Outcome::Skipped } else { install::ensure_installed() } {
        install::Outcome::Fresh { desktop: true } => Some(format!("Listo: te dejé un acceso directo en el escritorio y en {menu}.")),
        install::Outcome::Fresh { desktop: false } => Some(format!("Listo: Burden Over ya está en {menu}.")),
        install::Outcome::Updated => Some("Burden Over se actualizó a la versión nueva.".to_string()),
        install::Outcome::Failed(e) => Some(e),
        _ => std::env::var("BO_NOTE").ok(),
    };
    let icon = image::load_from_memory(include_bytes!("../assets/icon.png")).ok().map(|i| {
        let i = i.to_rgba8();
        egui::IconData { width: i.width(), height: i.height(), rgba: i.into_raw() }
    });
    let size = std::env::var("BO_SIZE")
        .ok()
        .and_then(|s| s.split_once('x').and_then(|(a, b)| Some([a.parse().ok()?, b.parse().ok()?])))
        .unwrap_or([1200.0, 680.0]);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Burden Over")
        .with_app_id("burden-over")
        .with_inner_size(size)
        .with_min_inner_size([820.0, 520.0]);
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "Burden Over",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_fonts(fonts());
            let mut v = egui::Visuals::light();
            v.selection.bg_fill = egui::Color32::from_rgb(0xf0, 0xd2, 0xb4);
            v.selection.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(0x2d, 0x24, 0x1e));
            v.text_cursor.stroke = egui::Stroke::new(1.6, egui::Color32::from_rgb(0xb4, 0x62, 0x1f));
            v.panel_fill = egui::Color32::from_rgb(0xf4, 0xef, 0xe8);
            cc.egui_ctx.set_visuals(v);
            Ok(Box::new(app::App::new(cc, demo, note)))
        }),
    )
}
