//! The window: welcome/login screen and the main dashboard.

use crate::bot::{self, BotState};
use crate::draw::*;
use crate::engine::{Engine, Item, Phase, Shared, Status};
use eframe::egui::{
    self, Align2, Color32, Context, CursorIcon, Id, Key, LayerId, Order, Painter, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, TextEdit, UiBuilder, epaint::Shadow, pos2, text::LayoutJob, text::TextWrapping, vec2,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

const BG: Color32 = rgb(0xf4efe8);
const CARD: Color32 = rgb(0xfaf7f2);
const LINE: Color32 = rgb(0xe6ddd1);
const LINE2: Color32 = rgb(0xd9cdbf);
const INK: Color32 = rgb(0x2d241e);
const INK2: Color32 = rgb(0x4c4038);
const MUTED: Color32 = rgb(0x7d7065);
const FAINT: Color32 = rgb(0xa89a8b);
const ACCENT: Color32 = rgb(0xb4621f);
const BTN: Color32 = rgb(0xc0804f);
const BTN2: Color32 = rgb(0xad6c3b);
const TINT: Color32 = rgb(0xf5e5d4);
const OK: Color32 = rgb(0x6b8f5e);
const OKTINT: Color32 = rgb(0xe9efe2);
const ERR: Color32 = rgb(0xc0473b);
const ERRTINT: Color32 = rgb(0xf7e4df);
const BAR: Color32 = rgb(0x4a3e36);

const OPTS: [&str; 5] = ["Excelente", "Muy bueno", "Bueno", "Satisfactorio", "Puede mejorar"];
const MESES: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"];

struct Shot {
    path: String,
    at: f64,
    requested: bool,
}

pub struct App {
    eng: Engine,
    opcion: usize,
    user_in: String,
    pass_in: String,
    /// "Recordar mis datos en este equipo"
    remember: bool,
    focus_user: bool,
    help_open: bool,
    user_open: bool,
    planes: Vec<(f64, bool)>,
    prev_ok: Option<usize>,
    prev_phase: Phase,
    done_since: f64,
    seen: HashMap<String, f64>,
    bumps: HashMap<&'static str, (String, f64)>,
    btn_fly: f64,
    bubble_text: String,
    bubble_since: f64,
    shot: Option<Shot>,
    autosend: bool,
    note: Option<String>,
    /// when "Quitar de este equipo" was first clicked (needs a calm second click)
    confirm_remove: Option<f64>,
    /// per-course rating that overrides `opcion`; 0 = leave it for the student
    por_materia: HashMap<String, usize>,
    sheet_open: bool,
    upd: crate::update::Updater,
    /// the "what's new" card under the update pill
    upd_open: bool,
    upd_pill: Rect,
    /// when `note` started showing
    note_at: f64,
}

fn materia_file() -> std::path::PathBuf {
    dirs::config_dir().unwrap_or_default().join("moodle-opinion-bot").join("por_materia.json")
}

/// Courses with pending surveys, in list order, with how many each has.
fn course_counts(s: &Shared) -> Vec<(String, usize)> {
    let mut v: Vec<(String, usize)> = vec![];
    for it in s.items.iter().filter(|i| i.status == Status::Pending) {
        match v.iter_mut().find(|(c, _)| *c == it.course) {
            Some(e) => e.1 += 1,
            None => v.push((it.course.clone(), 1)),
        }
    }
    v
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn opcion_file() -> std::path::PathBuf {
    dirs::config_dir().unwrap_or_default().join("moodle-opinion-bot").join("opcion")
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, demo: bool, note: Option<String>) -> Self {
        let opcion = std::fs::read_to_string(opcion_file()).ok().and_then(|s| s.trim().parse().ok()).filter(|n| (1..=5).contains(n)).unwrap_or(1);
        let shot = std::env::var("BO_SHOT").ok().map(|path| Shot {
            path,
            at: std::env::var("BO_SHOT_AT").ok().and_then(|s| s.parse().ok()).unwrap_or(3.0),
            requested: false,
        });
        let saved = if demo { None } else { crate::creds::load() };
        Self {
            eng: Engine::new(cc.egui_ctx.clone(), demo),
            opcion,
            user_in: std::env::var("BO_USER").ok().or_else(|| saved.as_ref().map(|c| c.user.clone())).unwrap_or_default(),
            pass_in: saved.as_ref().map(|c| c.pass.clone()).unwrap_or_default(),
            remember: true,
            focus_user: true,
            help_open: std::env::var("BO_HELP").is_ok(),
            user_open: false,
            planes: vec![],
            prev_ok: None,
            prev_phase: Phase::Loading,
            done_since: 0.0,
            seen: HashMap::new(),
            bumps: HashMap::new(),
            btn_fly: -10.0,
            bubble_text: String::new(),
            bubble_since: 0.0,
            shot,
            autosend: std::env::var("BO_AUTOSEND").is_ok(),
            note,
            confirm_remove: None,
            por_materia: match std::env::var("BO_MATERIA") {
                // test hook: "Curso A=0,Curso B=3"
                Ok(v) => v.split(',').filter_map(|kv| kv.split_once('=')).filter_map(|(k, n)| Some((k.to_string(), n.parse().ok()?))).collect(),
                Err(_) if demo => HashMap::new(),
                Err(_) => std::fs::read_to_string(materia_file()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default(),
            },
            sheet_open: std::env::var("BO_SHEET").is_ok(),
            upd: crate::update::Updater::new(cc.egui_ctx.clone(), crate::update::enabled(demo)),
            // test hook: open the "what's new" card as soon as an update shows up
            upd_open: std::env::var("BO_UPD_OPEN").is_ok(),
            upd_pill: Rect::NOTHING,
            note_at: 0.0,
        }
    }

    fn choice(&self, course: &str) -> usize {
        self.por_materia.get(course).copied().unwrap_or(self.opcion)
    }

    fn plan(&self, s: &Shared) -> Vec<usize> {
        s.items.iter().map(|i| self.choice(&i.course)).collect()
    }

    fn set_materia(&mut self, course: &str, n: Option<usize>) {
        match n {
            Some(n) => self.por_materia.insert(course.to_string(), n),
            None => self.por_materia.remove(course),
        };
        if !self.eng.demo {
            let _ = std::fs::create_dir_all(materia_file().parent().unwrap());
            let _ = std::fs::write(materia_file(), serde_json::to_string(&self.por_materia).unwrap_or_default());
        }
    }

    fn set_opcion(&mut self, n: usize) {
        self.opcion = n;
        let _ = std::fs::create_dir_all(opcion_file().parent().unwrap());
        let _ = std::fs::write(opcion_file(), n.to_string());
    }
}

// ------------------------------------------------------------------ helpers

fn card(p: &Painter, r: Rect, radius: f32) {
    let sh = Shadow { offset: [0, 8], blur: 26, spread: 0, color: Color32::from_rgba_unmultiplied(80, 60, 40, 22) };
    p.add(sh.as_shape(r, radius));
    p.rect_filled(r, radius, CARD);
    p.rect_stroke(r, radius, Stroke::new(1.0, LINE), StrokeKind::Inside);
}

fn grad_rrect(p: &Painter, r: Rect, radius: f32, top: Color32, bot: Color32) {
    let pts = rrect_pts(r.min.x, r.min.y, r.width(), r.height(), radius);
    let mut m = egui::Mesh::default();
    m.colored_vertex(r.center(), lerp_col(top, bot, 0.5));
    for (x, y) in &pts {
        m.colored_vertex(pos2(*x, *y), lerp_col(top, bot, (y - r.min.y) / r.height()));
    }
    let n = pts.len() as u32;
    for k in 0..n {
        m.add_triangle(0, 1 + k, 1 + (k + 1) % n);
    }
    p.add(egui::Shape::mesh(m));
}

fn galley(p: &Painter, text: &str, size: f32, fam: &str, col: Color32, max_w: f32) -> Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_string(), font(size, fam), col);
    job.wrap = TextWrapping { max_width: max_w.max(10.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    p.layout_job(job)
}

fn wrapped(p: &Painter, text: &str, size: f32, fam: &str, col: Color32, w: f32) -> Arc<egui::Galley> {
    p.layout(text.to_string(), font(size, fam), col, w)
}

fn text_w(p: &Painter, text: &str, size: f32, fam: &str) -> f32 {
    p.layout_no_wrap(text.to_string(), font(size, fam), INK).size().x
}

fn when(at: &str) -> (String, String) {
    let (d, t) = at.split_once(' ').unwrap_or((at, ""));
    let day = match chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d") {
        Ok(date) => {
            let today = chrono::Local::now().date_naive();
            match (today - date).num_days() {
                0 => "Hoy".to_string(),
                1 => "Ayer".to_string(),
                _ => format!("{} {}", date.format("%-d"), MESES[date.format("%m").to_string().parse::<usize>().unwrap_or(1) - 1]),
            }
        }
        Err(_) => String::new(),
    };
    (day, t.chars().take(5).collect())
}

fn hand(r: &Response) {
    if r.hovered() {
        r.ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
}

// ------------------------------------------------------------------ app

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let t = ctx.input(|i| i.time);

        // keep the designed proportions: scale the 1240×800 canvas to the window
        let zoom = ctx.zoom_factor();
        let sr = ctx.content_rect();
        let raw = sr.size() * zoom;
        let k = (raw.x / 1240.0).min(raw.y / 800.0).clamp(0.5, 1.6);
        if (k - zoom).abs() > 0.003 {
            ctx.set_zoom_factor(k);
        }

        let s = self.eng.snapshot();
        self.track(&s, t);

        let p = ui.painter().clone();
        let w = sr.width();
        let h = sr.height();
        p.rect_filled(sr, 0.0, BG);
        self.background(&p, w, h, s.phase == Phase::Done);

        if matches!(s.phase, Phase::Login | Phase::LoggingIn) {
            self.welcome(ui, &p, &s, t, w, h);
        } else {
            self.dashboard(ui, &p, &s, t, w, h);
        }
        self.topbar(ui, &p, &s, w);
        self.popovers(ui, &s, w);
        self.sheet(&ctx, &s, t, w, h);
        self.toast(ui, t, w, h);
        self.screenshot(&ctx, t);

        let busy = !self.planes.is_empty() || matches!(s.phase, Phase::Filling | Phase::Scanning | Phase::Loading | Phase::LoggingIn);
        ctx.request_repaint_after(Duration::from_millis(if busy { 16 } else { 33 }));
    }
}

impl App {
    fn track(&mut self, s: &Shared, t: f64) {
        let ok = s.items.iter().filter(|i| i.status == Status::Done).count();
        if let Some(prev) = self.prev_ok {
            for k in 0..ok.saturating_sub(prev).min(4) {
                self.planes.push((t + 0.26 * k as f64, (t * 1000.0) as u64 % 2 == 0));
            }
        }
        self.prev_ok = Some(ok);
        self.planes.retain(|(st, _)| t - st < bot::PLANE_SECS);
        if s.phase == Phase::Done && self.prev_phase != Phase::Done {
            self.done_since = t;
        }
        // arriving at the login card (start-up, logout, expired session): show what's saved now,
        // so a forgotten password isn't still sitting in the field
        if s.phase == Phase::Login && !matches!(self.prev_phase, Phase::Login | Phase::LoggingIn) && !self.eng.demo {
            let saved = crate::creds::load();
            self.pass_in = saved.as_ref().map(|c| c.pass.clone()).unwrap_or_default();
            if let Some(c) = saved {
                self.user_in = c.user;
            }
            self.focus_user = true;
        }
        self.prev_phase = s.phase;
        if self.autosend && s.phase == Phase::Ready {
            self.autosend = false;
            self.btn_fly = t;
            self.eng.send(self.opcion, self.por_materia.clone());
        }
    }

    fn background(&self, p: &Painter, w: f32, h: f32, done: bool) {
        let top = 54.0;
        Pen::new(p, Xf::ID).glow(w * 0.82, top + (h - top) * 0.14, w * 0.42, (h - top) * 0.5, rgba(0xffc48c, if done { 0.42 } else { 0.30 }));
        let m = |x: f32, y: f32| pos2(x * w / 1000.0, top + y * 0.75);
        let mut c = cubic((380.0, 0.0), (560.0, 60.0), (640.0, 10.0), (760.0, 90.0), 30);
        c.extend(cubic((760.0, 90.0), (880.0, 170.0), (960.0, 120.0), (1000.0, 60.0), 30));
        let pts: Vec<Pos2> = c.into_iter().map(|(x, y)| m(x, y)).collect();
        fill_over(p, &pts, top, rgb(0xfaf6f0));
    }

    // -------------------------------------------------------------- top bar
    fn topbar(&mut self, ui: &mut egui::Ui, p: &Painter, s: &Shared, w: f32) {
        let bar = Rect::from_min_size(Pos2::ZERO, vec2(w, 54.0));
        p.rect_filled(bar, 0.0, BAR);
        logo(p, Rect::from_min_size(pos2(18.0, 12.0), vec2(30.0, 30.0)), 7.0, ui.ctx().input(|i| i.time));
        p.text(pos2(60.0, 26.0), Align2::LEFT_CENTER, "Burden Over", font(21.0, "serif"), rgb(0xf3ebe0));

        let name = s.user.clone().unwrap_or_else(|| if s.phase == Phase::Login { "Sin sesión".into() } else { "…".into() });
        let tw = text_w(p, &name, 14.0, "inter");
        let ur = Rect::from_min_max(pos2(w - 22.0 - tw - 49.0, 8.0), pos2(w - 14.0, 46.0));
        let r = ui.interact(ur, Id::new("userbtn"), Sense::click());
        hand(&r);
        if r.hovered() || self.user_open {
            p.rect_filled(ur, 8.0, rgba(0xffffff, 0.08));
        }
        icon(p, Icon::User, Rect::from_center_size(pos2(ur.min.x + 20.0, 27.0), vec2(20.0, 20.0)), rgb(0xefe5d8), 1.7);
        p.text(pos2(ur.min.x + 39.0, 27.0), Align2::LEFT_CENTER, &name, font(14.0, "inter"), rgb(0xefe5d8));
        if r.clicked() && s.user.is_some() {
            self.user_open = !self.user_open;
            self.help_open = false;
        }
        p.line_segment([pos2(ur.min.x - 10.0, 16.0), pos2(ur.min.x - 10.0, 38.0)], Stroke::new(1.0, rgba(0xffffff, 0.18)));
        let hr = Rect::from_center_size(pos2(ur.min.x - 38.0, 27.0), vec2(38.0, 38.0));
        let r = ui.interact(hr, Id::new("helpbtn"), Sense::click());
        hand(&r);
        if r.hovered() || self.help_open {
            p.rect_filled(hr, 8.0, rgba(0xffffff, 0.08));
        }
        icon(p, Icon::Help, Rect::from_center_size(hr.center(), vec2(20.0, 20.0)), rgb(0xefe5d8), 1.7);
        if r.clicked() {
            self.help_open = !self.help_open;
            self.user_open = false;
        }
        self.update_pill(ui, p, s, hr.min.x - 12.0);
    }

    /// "Actualizar a la versión X" in the top bar, ending at `right`.
    fn update_pill(&mut self, ui: &mut egui::Ui, p: &Painter, s: &Shared, right: f32) {
        use crate::update::State;
        let t = ui.input(|i| i.time);
        if let Some(m) = self.upd.take_message() {
            self.note = Some(m);
            self.note_at = t - 0.6;
        }
        let st = self.upd.state();
        if !matches!(st, State::Available(_)) && std::env::var("BO_UPD_OPEN").is_err() {
            self.upd_open = false;
        }
        // don't swap the app out from under a send in progress
        let busy = s.phase == Phase::Filling;
        let (label, clickable) = match &st {
            State::Idle => return,
            State::Checking => ("Buscando actualizaciones…".to_string(), false),
            State::Available(v) => (format!("Nueva versión {v}"), true),
            State::Downloading(f) if *f >= 0.0 => (format!("Actualizando… {}%", (f * 100.0) as u32), false),
            State::Downloading(_) => ("Actualizando…".to_string(), false),
            State::Restarting => ("Reiniciando…".to_string(), false),
            State::Failed(e, _) => (format!("{e} Reintentar"), !busy),
        };
        let tw = text_w(p, &label, 14.0, "inter-m");
        let r = Rect::from_min_max(pos2(right - tw - 50.0, 12.0), pos2(right, 42.0));
        self.upd_pill = r;
        let resp = ui.interact(r, Id::new("updpill"), Sense::click());
        if clickable {
            hand(&resp);
        }
        let lift = if clickable && resp.hovered() { -1.0 } else { 0.0 };
        let r2 = r.translate(vec2(0.0, lift));
        match &st {
            State::Failed(..) => {
                p.rect_filled(r2, 15.0, rgba(0xc0473b, 0.22));
                p.rect_stroke(r2, 15.0, Stroke::new(1.0, rgba(0xe08a7f, 0.6)), StrokeKind::Inside);
            }
            _ => grad_rrect(p, r2, 15.0, BTN, BTN2),
        }
        if busy && matches!(st, State::Failed(..)) {
            p.rect_filled(r2, 15.0, rgba(0x2d241e, 0.35));
        }
        if let State::Downloading(f) = st {
            if f > 0.0 {
                let fill = Rect::from_min_max(r2.min, pos2(r2.min.x + r2.width() * f.min(1.0), r2.max.y));
                p.rect_filled(fill, 15.0, rgba(0xffffff, 0.16));
            }
        }
        let c = pos2(r2.min.x + 21.0, r2.center().y);
        match &st {
            State::Available(_) | State::Failed(..) => icon(p, Icon::Refresh, Rect::from_center_size(c, vec2(17.0, 17.0)), Color32::WHITE, 2.0),
            _ => spinner(p, c, 7.5, t, Color32::WHITE, rgba(0xffffff, 0.3), 2.0),
        }
        p.text(pos2(r2.min.x + 37.0, r2.center().y), Align2::LEFT_CENTER, &label, font(14.0, "inter-m"), Color32::WHITE);
        if clickable && resp.clicked() {
            match st {
                State::Available(_) => {
                    self.upd_open = !self.upd_open;
                    self.user_open = false;
                    self.help_open = false;
                }
                _ => self.upd.install(),
            }
        }
    }

    fn popovers(&mut self, ui: &mut egui::Ui, s: &Shared, w: f32) {
        let ctx = ui.ctx().clone();
        let fp = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("pops")));
        let click = ctx.input(|i| i.pointer.any_click());
        let pos = ctx.input(|i| i.pointer.interact_pos());
        if self.help_open {
            let r = Rect::from_min_size(pos2(w - 360.0, 52.0), vec2(320.0, 10.0));
            let g = wrapped(&fp, "Busca en todos tus cursos las encuestas «Envíanos tu opinión» que no has enviado y las responde con la calificación que elijas. Así se desbloquean los módulos que dependen de ellas.\n\nSi marcas «Recordar mis datos», tu ID y contraseña quedan guardados solo en este equipo y la sesión se renueva sola.", 13.5, "inter", INK2, 284.0);
            let r = Rect::from_min_size(r.min, vec2(320.0, g.size().y + 62.0));
            card(&fp, r, 14.0);
            fp.text(r.min + vec2(18.0, 24.0), Align2::LEFT_CENTER, "¿Qué hace?", font(14.5, "inter-sb"), INK);
            fp.galley(r.min + vec2(18.0, 42.0), g, INK2);
            if click && pos.is_some_and(|q| !r.contains(q) && q.y > 54.0) {
                self.help_open = false;
            }
        }
        let now_t = ctx.input(|i| i.time);
        if self.confirm_remove.is_some_and(|t0| now_t - t0 > 5.0) {
            self.confirm_remove = None;
        }
        if self.upd_open {
            self.update_card(ui, &fp, s, click, pos);
        }
        if self.user_open {
            let items: [(&str, &str); 3] = [
                ("update", "Buscar actualizaciones"),
                ("logout", "Cerrar sesión"),
                ("remove", if self.confirm_remove.is_some() { "¿Seguro? Se borra la app y tu sesión" } else { "Quitar de este equipo" }),
            ];
            let r = Rect::from_min_size(pos2(w - 264.0, 52.0), vec2(250.0, 12.0 + 44.0 * items.len() as f32 + 30.0));
            card(&fp, r, 12.0);
            fp.line_segment([pos2(r.min.x + 14.0, r.max.y - 34.0), pos2(r.max.x - 14.0, r.max.y - 34.0)], Stroke::new(1.0, LINE));
            fp.text(pos2(r.min.x + 18.0, r.max.y - 17.0), Align2::LEFT_CENTER, format!("Burden Over {}", crate::update::current()), font(12.5, "inter"), FAINT);
            let _ = s;
            for (k, (key, label)) in items.iter().enumerate() {
                let br = Rect::from_min_size(r.min + vec2(6.0, 6.0 + 44.0 * k as f32), vec2(r.width() - 12.0, 40.0));
                let resp = ui.interact(br, Id::new(("menu", *key)), Sense::click());
                hand(&resp);
                let danger = *key == "remove";
                if resp.hovered() {
                    fp.rect_filled(br, 8.0, if danger { ERRTINT } else { rgb(0xf3ede5) });
                }
                let col = if danger { ERR } else { INK };
                fp.text(br.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, *label, font(14.5, "inter"), col);
                if resp.clicked() {
                    match *key {
                        "update" => {
                            self.user_open = false;
                            if matches!(self.upd.state(), crate::update::State::Available(_)) {
                                self.upd_open = true;
                            } else {
                                self.upd.check(true);
                            }
                        }
                        "logout" => {
                            self.user_open = false;
                            self.eng.logout();
                        }
                        // a double-click must not uninstall: the confirming click only counts after a pause
                        _ if self.confirm_remove.is_none_or(|t0| now_t - t0 < 0.8) => {
                            if self.confirm_remove.is_none() {
                                self.confirm_remove = Some(now_t);
                            }
                        }
                        _ => {
                            let _ = crate::install::uninstall();
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                }
            }
            if click && pos.is_some_and(|q| !r.contains(q) && q.y > 54.0) {
                self.user_open = false;
                self.confirm_remove = None;
            }
        }
    }

    /// Under the "Nueva versión" pill: what's new, "Actualizar ahora" and "Más tarde".
    fn update_card(&mut self, ui: &mut egui::Ui, fp: &Painter, s: &Shared, click: bool, pos: Option<Pos2>) {
        let crate::update::State::Available(ver) = self.upd.state() else { return };
        let cw = 360.0;
        let inner = cw - 44.0;
        let x0 = (self.upd_pill.max.x - cw).max(12.0);
        let notes = self.upd.notes();
        let notes = if notes.is_empty() { "Mejoras y correcciones.".to_string() } else { notes };
        let g = wrapped(fp, &notes, 13.5, "inter", INK2, inner);
        let busy = s.phase == Phase::Filling;
        let h = 98.0 + g.size().y + 76.0 + if busy { 22.0 } else { 0.0 };
        let r = Rect::from_min_size(pos2(x0, 52.0), vec2(cw, h));
        card(fp, r, 14.0);
        let x = r.min.x + 22.0;
        fp.text(pos2(x, r.min.y + 34.0), Align2::LEFT_CENTER, format!("Versión {ver} disponible"), font(21.0, "serif"), INK);
        fp.text(pos2(x, r.min.y + 62.0), Align2::LEFT_CENTER, format!("Tienes la {}. Novedades:", crate::update::current()), font(13.0, "inter"), MUTED);
        let ny = r.min.y + 84.0;
        fp.galley(pos2(x, ny), g.clone(), INK2);

        let by = ny + g.size().y + 22.0;
        let br = Rect::from_min_size(pos2(x, by), vec2(176.0, 42.0));
        let resp = ui.interact(br, Id::new("upd_now"), Sense::click());
        if !busy {
            hand(&resp);
        }
        let lift = if resp.hovered() && !busy { -1.0 } else { 0.0 };
        let br2 = br.translate(vec2(0.0, lift));
        let (a, b) = if busy { (rgb(0xd3b29a), rgb(0xc9a68c)) } else { (BTN, BTN2) };
        grad_rrect(fp, br2, 11.0, a, b);
        icon(fp, Icon::Refresh, Rect::from_center_size(pos2(br2.min.x + 24.0, br2.center().y), vec2(17.0, 17.0)), Color32::WHITE, 2.0);
        fp.text(pos2(br2.min.x + 42.0, br2.center().y), Align2::LEFT_CENTER, "Actualizar ahora", font(14.5, "inter-m"), Color32::WHITE);
        if resp.clicked() && !busy {
            self.upd_open = false;
            self.upd.install();
        }
        let lr = Rect::from_min_size(pos2(br.max.x + 12.0, by), vec2(110.0, 42.0));
        let later = ui.interact(lr, Id::new("upd_later"), Sense::click());
        hand(&later);
        if later.hovered() {
            fp.rect_filled(lr, 10.0, rgb(0xf3ede5));
        }
        fp.text(lr.center(), Align2::CENTER_CENTER, "Más tarde", font(14.5, "inter-m"), INK2);
        if later.clicked() {
            self.upd_open = false;
            self.upd.dismiss();
        }
        if busy {
            fp.text(pos2(x, by + 56.0), Align2::LEFT_CENTER, "Espera a que terminen de enviarse las encuestas.", font(12.5, "inter"), FAINT);
        }
        fp.text(pos2(x, r.max.y - 14.0), Align2::LEFT_CENTER, "Se descarga, se instala y la app se reinicia sola.", font(12.0, "inter"), FAINT);
        if click && pos.is_some_and(|q| !r.contains(q) && !self.upd_pill.contains(q)) {
            self.upd_open = false;
        }
    }

    fn toast(&mut self, ui: &mut egui::Ui, t: f64, w: f32, h: f32) {
        let Some(msg) = self.note.clone() else { return };
        let start = self.note_at + 0.6;
        let k = (t - start) as f32;
        if k > 9.0 {
            self.note = None;
            return;
        }
        let a = (k / 0.4).clamp(0.0, 1.0).min(((9.0 - k) / 0.5).clamp(0.0, 1.0));
        if a <= 0.0 {
            return;
        }
        let fp = ui.ctx().layer_painter(LayerId::new(Order::Foreground, Id::new("toast")));
        let g = galley(&fp, &msg, 15.0, "inter-m", Color32::WHITE, w - 160.0);
        let tw = g.size().x + 64.0;
        let r = Rect::from_center_size(pos2(w / 2.0, h - 46.0 + 12.0 * (1.0 - ease_out(a))), vec2(tw, 46.0));
        let sh = Shadow { offset: [0, 10], blur: 26, spread: 0, color: Color32::from_rgba_unmultiplied(40, 25, 15, (70.0 * a) as u8) };
        fp.add(sh.as_shape(r, 23.0));
        fp.rect_filled(r, 23.0, BAR.gamma_multiply(a));
        fp.circle_filled(pos2(r.min.x + 24.0, r.center().y), 10.0, OK.gamma_multiply(a));
        icon(&fp, Icon::Tick, Rect::from_center_size(pos2(r.min.x + 24.0, r.center().y), vec2(13.0, 13.0)), Color32::WHITE.gamma_multiply(a), 2.4);
        fp.galley(pos2(r.min.x + 44.0, r.center().y - g.size().y / 2.0), g, Color32::WHITE.gamma_multiply(a));
        let resp = ui.interact(r, Id::new("toast"), Sense::click());
        if resp.clicked() {
            self.note = None;
        }
    }

    // -------------------------------------------------------------- welcome / login
    fn welcome(&mut self, ui: &mut egui::Ui, p: &Painter, s: &Shared, t: f64, w: f32, h: f32) {
        let logging = s.phase == Phase::LoggingIn;
        let left_w = (w * 0.56).min(w - 520.0);
        let scene = Rect::from_min_max(pos2(30.0, 200.0), pos2(left_w, h - 50.0));
        bot::paint(p, scene, &BotState {
            t,
            lean: ui.ctx().animate_value_with_time(Id::new("lean"), 0.0, 0.9),
            fill: 0.0,
            checks: [0.0; 3],
            typing: false,
            work: 0.0,
            puzzled: 0.0,
            looking: logging,
            waving: !logging,
            scanning_bar: logging,
            done_since: 0.0,
            sub: if logging { "Conectando…" } else { "Esperando sesión" },
            pct: "",
            planes: &[],
        });

        // speech bubble from the mascot, typed out
        let msg = if logging {
            "Un segundo, estoy entrando a Moodle con tu cuenta…".to_string()
        } else if !s.login_error.is_empty() {
            format!("Hmm, eso no funcionó: {} ¿Lo intentamos otra vez?", s.login_error)
        } else {
            "¡Hola! Yo me encargo de tus encuestas «Envíanos tu opinión». Para empezar, entra con tu ID de ULatina y tu contraseña.".to_string()
        };
        if msg != self.bubble_text {
            self.bubble_text = msg.clone();
            self.bubble_since = t;
        }
        let shown: String = {
            let n = ((t - self.bubble_since) * 70.0) as usize;
            msg.chars().take(n).collect()
        };
        let sc = (scene.width() / 400.0).min(scene.height() / 236.0);
        let head = pos2(scene.center().x + (120.0 - 200.0) * sc, scene.center().y + (36.0 - 118.0) * sc);
        let bw = (left_w - 80.0).clamp(300.0, 430.0);
        let full = wrapped(p, &msg, 18.0, "inter", INK, bw - 44.0);
        let g = wrapped(p, &shown, 18.0, "inter", INK, bw - 44.0);
        let bh = full.size().y + 40.0;
        let bx = (head.x - bw * 0.35).max(40.0);
        let by = (head.y - 26.0 - bh).max(84.0);
        let br = Rect::from_min_size(pos2(bx, by), vec2(bw, bh));
        let pop = ease_back(((t - 0.2) / 0.5) as f32);
        let bp = Pen::new(p, Xf::scale_about(head.x, br.max.y, pop, pop));
        let sh = Shadow { offset: [0, 10], blur: 28, spread: 0, color: Color32::from_rgba_unmultiplied(80, 60, 40, 30) };
        if pop > 0.98 {
            p.add(sh.as_shape(br, 20.0));
        }
        bp.shape(&rrect_pts(br.min.x, br.min.y, bw, bh, 20.0), Some(rgb(0xfffdf9)), Some((1.0, LINE)));
        let tail = [(head.x - 4.0, br.max.y - 1.0), (head.x + 22.0, br.max.y - 1.0), (head.x + 4.0, br.max.y + 18.0)];
        bp.fill(&tail, rgb(0xfffdf9));
        bp.path(&[tail[0], tail[2], tail[1]], 1.0, LINE);
        if pop > 0.98 {
            let col = if !s.login_error.is_empty() && !logging { rgb(0x8a3a30) } else { INK };
            p.galley(br.min + vec2(22.0, 20.0), g, col);
        }

        // right column: title + login card
        let cx0 = left_w + 30.0;
        let cx1 = w - 50.0;
        let cw = (cx1 - cx0).min(470.0);
        let cx0 = cx1 - cw;
        let mut y = (h * 0.5 - 262.0).max(84.0);
        let g1 = p.layout_no_wrap("Burden ".into(), font(60.0, "serif"), INK);
        let g2 = p.layout_no_wrap("Over".into(), font(60.0, "serif-i"), ACCENT);
        let tx = cx0;
        p.galley(pos2(tx, y), g1.clone(), INK);
        p.galley(pos2(tx + g1.size().x, y), g2, ACCENT);
        y += g1.size().y + 4.0;
        p.text(pos2(cx0, y), Align2::LEFT_TOP, "Tus encuestas pendientes de Moodle, en un solo paso.", font(16.5, "inter"), INK2);
        y += 44.0;

        let cr = Rect::from_min_size(pos2(cx0, y), vec2(cw, 410.0));
        card(p, cr, 18.0);
        let x0 = cr.min.x + 30.0;
        let fw = cr.width() - 60.0;
        p.text(pos2(x0, cr.min.y + 42.0), Align2::LEFT_CENTER, "Inicia sesión", font(28.0, "serif"), INK);
        p.text(pos2(x0, cr.min.y + 74.0), Align2::LEFT_CENTER, "Usa tu cuenta de ULatina (la misma de Moodle).", font(15.0, "inter"), MUTED);

        let mut submit = false;
        let fields = [("ID de ULatina", false), ("Contraseña", true)];
        for (k, (label, pw)) in fields.iter().enumerate() {
            let fy = cr.min.y + 104.0 + 78.0 * k as f32;
            p.text(pos2(x0, fy + 8.0), Align2::LEFT_CENTER, *label, font(13.5, "inter-m"), MUTED);
            let fr = Rect::from_min_size(pos2(x0, fy + 22.0), vec2(fw, 46.0));
            let id = Id::new(("field", k));
            let focused = ui.ctx().memory(|m| m.has_focus(id));
            if focused {
                p.rect_filled(fr.expand(3.0), 14.0, rgba(0xc0804f, 0.18));
            }
            p.rect_filled(fr, 11.0, rgb(0xfcfaf7));
            p.rect_stroke(fr, 11.0, Stroke::new(1.0, if focused { BTN } else { LINE }), StrokeKind::Inside);
            let target = if *pw { &mut self.pass_in } else { &mut self.user_in };
            let te = TextEdit::singleline(target)
                .id(id)
                .frame(egui::Frame::NONE)
                .font(font(17.0, "inter"))
                .text_color(INK)
                .password(*pw)
                .interactive(!logging)
                .hint_text(egui::RichText::new(if *pw { "••••••••" } else { "p. ej. 8-123-4567" }).color(FAINT).font(font(17.0, "inter")))
                .desired_width(fw - 28.0);
            let resp = ui.put(Rect::from_min_size(fr.min + vec2(14.0, 12.0), vec2(fw - 28.0, 24.0)), te);
            // with the ID already filled in, start on the password (Enter = Entrar)
            let first = if self.user_in.trim().is_empty() { 0 } else { 1 };
            if k == first && self.focus_user {
                resp.request_focus();
                self.focus_user = false;
            }
            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                if k == 0 {
                    ui.ctx().memory_mut(|m| m.request_focus(Id::new(("field", 1))));
                } else {
                    submit = true;
                }
            }
        }

        // "Recordar mis datos" checkbox
        let rr = Rect::from_min_size(pos2(x0, cr.min.y + 260.0), vec2(fw, 26.0));
        let rresp = ui.interact(rr, Id::new("remember"), Sense::click());
        if !logging {
            hand(&rresp);
            if rresp.clicked() {
                self.remember = !self.remember;
            }
        }
        let on = ui.ctx().animate_bool_with_time(Id::new("remember_anim"), self.remember, 0.12);
        let bx = Rect::from_center_size(pos2(x0 + 11.0, rr.center().y), vec2(20.0, 20.0));
        p.rect_filled(bx, 6.0, rgb(0xfcfaf7).lerp_to_gamma(BTN, on));
        p.rect_stroke(bx, 6.0, Stroke::new(1.2, if rresp.hovered() && !logging { BTN } else { LINE2 }.lerp_to_gamma(BTN, on)), StrokeKind::Inside);
        if on > 0.01 {
            icon(p, Icon::Tick, bx.shrink(4.0), Color32::WHITE.gamma_multiply(on), 2.2);
        }
        p.text(pos2(x0 + 32.0, rr.center().y), Align2::LEFT_CENTER, "Recordar mis datos en este equipo", font(14.5, "inter"), INK2);

        let br = Rect::from_min_size(pos2(x0, cr.min.y + 300.0), vec2(fw, 52.0));
        let can = !logging && !self.user_in.trim().is_empty() && !self.pass_in.is_empty();
        let r = ui.interact(br, Id::new("loginbtn"), Sense::click());
        if can {
            hand(&r);
        }
        let lift = if r.hovered() && can { -1.0 } else { 0.0 };
        let br2 = br.translate(vec2(0.0, lift));
        let sh = Shadow { offset: [0, 10], blur: 22, spread: 0, color: Color32::from_rgba_unmultiplied(150, 80, 30, if can { 70 } else { 30 }) };
        p.add(sh.as_shape(br2, 12.0));
        let (a, b) = if can || logging { (BTN, BTN2) } else { (rgb(0xd3b29a), rgb(0xc9a68c)) };
        grad_rrect(p, br2, 12.0, a, b);
        let label = if logging { "Entrando…" } else { "Entrar" };
        let lw = text_w(p, label, 17.0, "inter-m");
        let ix = br2.center().x - (lw + 34.0) / 2.0;
        if logging {
            spinner(p, pos2(ix + 11.0, br2.center().y), 10.0, t, Color32::WHITE, rgba(0xffffff, 0.35), 2.5);
        } else {
            icon(p, Icon::Login, Rect::from_center_size(pos2(ix + 11.0, br2.center().y), vec2(22.0, 22.0)), Color32::WHITE, 1.9);
        }
        p.text(pos2(ix + 34.0, br2.center().y), Align2::LEFT_CENTER, label, font(17.0, "inter-m"), Color32::WHITE);
        if (r.clicked() || submit) && can {
            self.eng.login(self.user_in.clone(), self.pass_in.clone(), self.remember);
            if !self.remember {
                self.pass_in.clear();
            }
        }
        let note_text = match (self.remember, cfg!(windows)) {
            (false, _) => "Tu contraseña no se guarda. Solo queda un token de sesión en este equipo.",
            (true, true) => "Se guardan cifrados con tu cuenta de Windows, solo en este equipo. «Cerrar sesión» borra la contraseña.",
            (true, false) => "Se guardan solo en este equipo, legibles únicamente por tu usuario. «Cerrar sesión» borra la contraseña.",
        };
        let note = wrapped(p, note_text, 12.5, "inter", FAINT, fw);
        p.galley(pos2(x0, cr.min.y + 364.0), note, FAINT);
        if self.eng.demo {
            p.text(pos2(cx0, cr.max.y + 18.0), Align2::LEFT_TOP, "Modo demo: cualquier usuario, contraseña «demo».", font(12.5, "inter"), FAINT);
        }
    }

    // -------------------------------------------------------------- dashboard
    fn dashboard(&mut self, ui: &mut egui::Ui, p: &Painter, s: &Shared, t: f64, w: f32, h: f32) {
        let ctx = ui.ctx().clone();
        let items = &s.items;
        let ok = items.iter().filter(|i| i.status == Status::Done).count();
        let err = items.iter().filter(|i| i.status == Status::Error).count();
        let skip = items.iter().filter(|i| i.status == Status::Skipped).count();
        let total = items.len() - skip;
        let pend = items.len() - ok - err - skip;
        let prog = if total == 0 { 0.0 } else { (ok + err) as f32 / total as f32 };
        let plan = self.plan(s);
        let to_send = if s.phase == Phase::Ready { plan.iter().filter(|&&n| n > 0).count() } else { pend };
        let courses = course_counts(s);
        let custom = courses.iter().filter(|(c, _)| self.choice(c) != self.opcion).count();

        let (lx0, rx1) = (40.0, w - 40.0);
        let rx0 = rx1 - 390.0;
        let lx1 = rx0 - 26.0;
        let stats_y = 334.0_f32.max(h * 0.42).min(352.0);
        let bottom = h - 30.0;

        // hero
        let cy = 82.0 + (stats_y - 22.0 - 82.0) / 2.0;
        logo(p, Rect::from_min_size(pos2(lx0, cy - 54.0), vec2(108.0, 108.0)), 28.0, t);
        let g1 = p.layout_no_wrap("Burden ".into(), font(70.0, "serif"), INK);
        let g2 = p.layout_no_wrap("Over".into(), font(70.0, "serif-i"), ACCENT);
        let tx = lx0 + 138.0;
        let ty = cy - 60.0;
        p.galley(pos2(tx, ty), g1.clone(), INK);
        p.galley(pos2(tx + g1.size().x, ty), g2, ACCENT);
        let sub = wrapped(p, "Envía tus encuestas pendientes de Moodle ULatina en un solo paso.", 19.0, "inter", INK2, rx0 - 90.0 - tx);
        p.galley(pos2(tx, ty + g1.size().y + 2.0), sub, INK2);

        // bot
        let done = s.phase == Phase::Done;
        let lean = ctx.animate_value_with_time(Id::new("lean"), if done { 1.0 } else { 0.0 }, 0.9);
        let target_fill = match s.phase {
            Phase::Done => 1.0,
            Phase::Filling => prog,
            _ => 0.0,
        };
        let fill = ctx.animate_value_with_time(Id::new("fill"), target_fill, 0.6);
        let marks = if done { 3 } else if s.phase == Phase::Filling { (prog * 3.0 + 1e-6).floor() as usize } else { 0 };
        let checks = [0, 1, 2].map(|k| ctx.animate_value_with_time(Id::new(("chk", k)), if k < marks { 1.0 } else { 0.0 }, 0.4));
        let sub_txt = match s.phase {
            Phase::Loading => "Preparando…".to_string(),
            Phase::Scanning => "Buscando pendientes…".to_string(),
            Phase::Ready => format!("{pend} pendientes"),
            Phase::Filling if s.verifying => "Comprobando…".to_string(),
            Phase::Filling => format!("Enviando {} de {}", (ok + err + 1).min(total), total),
            Phase::Done if items.is_empty() => "Todo al día".to_string(),
            Phase::Done if err > 0 => format!("{ok} completadas · {err} error"),
            Phase::Done => "Completadas".to_string(),
            Phase::Error => "Algo falló".to_string(),
            _ => String::new(),
        };
        let pct = format!("{}%", (fill * 100.0).round() as i32);
        let scene = Rect::from_min_max(pos2(rx0 - 84.0, stats_y - 268.0), pos2(rx0 + 406.0, stats_y - 6.0));
        bot::paint(p, scene, &BotState {
            t,
            lean,
            fill,
            checks,
            typing: s.phase == Phase::Filling && !s.verifying,
            work: ctx.animate_value_with_time(Id::new("work"), if s.phase == Phase::Filling && !s.verifying { 1.0 } else { 0.0 }, 0.5),
            puzzled: ctx.animate_value_with_time(Id::new("puzzled"), if matches!(s.phase, Phase::Scanning | Phase::Loading) || s.verifying { 1.0 } else { 0.0 }, 0.5),
            looking: matches!(s.phase, Phase::Scanning | Phase::Loading) || s.verifying,
            waving: false,
            scanning_bar: matches!(s.phase, Phase::Scanning | Phase::Loading),
            done_since: self.done_since,
            sub: &sub_txt,
            pct: &pct,
            planes: &self.planes,
        });

        // stat cards
        let sw = (lx1 - lx0 - 40.0) / 3.0;
        let unknown = matches!(s.phase, Phase::Scanning | Phase::Loading);
        let stats = [
            ("pend", Icon::Layers, rgb(0x8c6f57), "Pendientes", if unknown { "–".to_string() } else { pend.to_string() }, INK),
            ("ok", Icon::CheckCircle, OK, "Enviadas", ok.to_string(), if ok > 0 { OK } else { INK }),
            ("err", Icon::Alert, ERR, "Errores", err.to_string(), if err > 0 { ERR } else { INK }),
        ];
        for (k, (key, ic, icol, label, val, vcol)) in stats.into_iter().enumerate() {
            let r = Rect::from_min_size(pos2(lx0 + (sw + 20.0) * k as f32, stats_y), vec2(sw, 104.0));
            card(p, r, 18.0);
            icon(p, ic, Rect::from_center_size(pos2(r.min.x + 44.0, r.center().y), vec2(40.0, 40.0)), icol, 1.4);
            p.text(pos2(r.min.x + 82.0, r.min.y + 32.0), Align2::LEFT_CENTER, label, font(17.0, "inter"), INK2);
            let e = self.bumps.entry(key).or_insert((val.clone(), -10.0));
            if e.0 != val {
                *e = (val.clone(), t);
            }
            let b = ((t - e.1) / 0.45) as f32;
            let bump = if (0.0..1.0).contains(&b) { (b * std::f32::consts::PI).sin() } else { 0.0 };
            p.text(pos2(r.min.x + 82.0, r.min.y + 68.0 - 4.0 * bump), Align2::LEFT_CENTER, &val, font(34.0 + 2.0 * bump, "serif"), vcol);
        }

        // rating card
        // natural height; in tall windows the card doesn't stretch into empty space
        let rr = Rect::from_min_max(pos2(lx0, stats_y + 124.0), pos2(lx1, bottom.min(stats_y + 124.0 + 330.0)));
        card(p, rr, 18.0);
        let x0 = rr.min.x + 30.0;
        p.text(pos2(x0, rr.min.y + 42.0), Align2::LEFT_CENTER, "Calificación de respuestas", font(29.0, "serif"), INK);
        let subtitle = if custom > 0 {
            format!("Se usará en todas, salvo {} con calificación propia.", plural(custom, "materia", "materias"))
        } else {
            "Selecciona la valoración que se usará en todas las encuestas.".to_string()
        };
        p.text(pos2(x0, rr.min.y + 76.0), Align2::LEFT_CENTER, subtitle, font(16.0, "inter"), if custom > 0 { ACCENT } else { MUTED });
        {
            // "Por materia": opens the per-course sheet
            let can = s.phase == Phase::Ready && !courses.is_empty();
            let lbl = "Por materia";
            let badge = if custom > 0 { 22.0 + 8.0 } else { 0.0 };
            let gw = 12.0 + 18.0 + 8.0 + text_w(p, lbl, 14.5, "inter-m") + 14.0 + badge;
            let gr = Rect::from_min_size(pos2(rr.max.x - 30.0 - gw, rr.min.y + 24.0), vec2(gw, 36.0));
            let resp = ui.interact(gr, Id::new("pormateria"), if can { Sense::click() } else { Sense::hover() });
            let a: f32 = if can { 1.0 } else { 0.45 };
            if can {
                hand(&resp);
            }
            let fill = if resp.hovered() && can { rgb(0xf3e3d2) } else { rgb(0xf8efe5) };
            p.rect_filled(gr, 10.0, fill.gamma_multiply(a.max(0.6)));
            p.rect_stroke(gr, 10.0, Stroke::new(1.0, rgb(0xecd6c0).gamma_multiply(a)), StrokeKind::Inside);
            icon(p, Icon::Sliders, Rect::from_center_size(pos2(gr.min.x + 21.0, gr.center().y), vec2(18.0, 18.0)), ACCENT.gamma_multiply(a), 1.8);
            p.text(pos2(gr.min.x + 38.0, gr.center().y), Align2::LEFT_CENTER, lbl, font(14.5, "inter-m"), ACCENT.gamma_multiply(a));
            if custom > 0 {
                let c = pos2(gr.max.x - 12.0 - 11.0, gr.center().y);
                p.circle_filled(c, 11.0, ACCENT);
                p.text(c, Align2::CENTER_CENTER, custom.to_string(), font(12.0, "inter-sb"), Color32::WHITE);
            }
            if resp.clicked() && can {
                self.sheet_open = true;
            }
        }
        let box_r = Rect::from_min_max(pos2(x0, rr.min.y + 104.0), pos2(rr.max.x - 30.0, rr.min.y + 160.0));
        p.rect_filled(box_r, 14.0, rgb(0xfcfaf7));
        p.rect_stroke(box_r, 14.0, Stroke::new(1.0, LINE), StrokeKind::Inside);
        let locked = matches!(s.phase, Phase::Filling | Phase::Scanning | Phase::Loading);
        let widths: Vec<f32> = OPTS.iter().map(|o| 24.0 + 20.0 + 9.0 + text_w(p, o, 16.0, "inter")).collect();
        let gap = ((box_r.width() - 14.0 - widths.iter().sum::<f32>()) / 4.0).max(0.0);
        let mut x = box_r.min.x + 7.0;
        let pick_alpha = if locked { 0.55 } else { 1.0 };
        for (k, o) in OPTS.iter().enumerate() {
            let r = Rect::from_min_size(pos2(x, box_r.center().y - 21.0), vec2(widths[k], 42.0));
            x += widths[k] + gap;
            let resp = ui.interact(r, Id::new(("opt", k)), if locked { Sense::hover() } else { Sense::click() });
            if !locked {
                hand(&resp);
            }
            let on = self.opcion == k + 1;
            if on {
                p.rect_filled(r, 10.0, TINT.gamma_multiply(pick_alpha));
            } else if resp.hovered() && !locked {
                p.rect_filled(r, 10.0, rgb(0xf6efe6));
            }
            let dc = pos2(r.min.x + 22.0, r.center().y);
            p.circle_stroke(dc, 9.5, Stroke::new(1.6, (if on { ACCENT } else { rgb(0x6d6158) }).gamma_multiply(pick_alpha)));
            let dot = ctx.animate_value_with_time(Id::new(("dot", k)), if on { 1.0 } else { 0.0 }, 0.25);
            if dot > 0.01 {
                p.circle_filled(dc, 5.5 * ease_back(dot), ACCENT.gamma_multiply(pick_alpha));
            }
            p.text(pos2(r.min.x + 41.0, r.center().y), Align2::LEFT_CENTER, *o, font(16.0, "inter"), INK.gamma_multiply(pick_alpha));
            if resp.clicked() {
                self.set_opcion(k + 1);
            }
        }

        // main button
        let (label, ic): (String, Option<Icon>) = match s.phase {
            Phase::Ready if to_send == 0 => ("Todas quedan para ti".into(), Some(Icon::Minus)),
            Phase::Ready if to_send < pend => (format!("Enviar {to_send} de {pend} encuestas"), Some(Icon::Send)),
            Phase::Ready => (format!("Enviar {pend} encuesta{} pendiente{}", if pend == 1 { "" } else { "s" }, if pend == 1 { "" } else { "s" }), Some(Icon::Send)),
            Phase::Filling if s.verifying => ("Comprobando que no quede ninguna…".into(), None),
            Phase::Filling => (format!("Enviando {} de {}…", (ok + err + 1).min(total), total), None),
            Phase::Done => ("Buscar de nuevo".into(), Some(Icon::Refresh)),
            Phase::Error => ("Reintentar".into(), Some(Icon::Refresh)),
            _ => ("Buscando encuestas…".into(), None),
        };
        let enabled = matches!(s.phase, Phase::Done | Phase::Error) || (s.phase == Phase::Ready && to_send > 0);
        let lw = text_w(p, &label, 18.0, "inter-m");
        let bw = 32.0 + 26.0 + 14.0 + lw + 36.0;
        let by = (rr.max.y - 28.0 - 58.0).max(box_r.max.y + 22.0);
        let br = Rect::from_min_size(pos2(x0, by), vec2(bw, 58.0));
        let r = ui.interact(br, Id::new("go"), if enabled { Sense::click() } else { Sense::hover() });
        if enabled {
            hand(&r);
        }
        let hov = r.hovered() && enabled;
        let br2 = br.translate(vec2(0.0, if hov { -1.0 } else { 0.0 }));
        let sh = Shadow { offset: [0, if hov { 14 } else { 10 }], blur: 24, spread: 0, color: Color32::from_rgba_unmultiplied(150, 80, 30, 75) };
        p.add(sh.as_shape(br2, 12.0));
        let (a, b) = if enabled || s.phase == Phase::Filling { (BTN, BTN2) } else { (rgb(0xc99a76), rgb(0xbb8c69)) };
        grad_rrect(p, br2, 12.0, a, b);
        if s.phase == Phase::Filling && prog > 0.0 {
            let pr = Rect::from_min_size(br2.min, vec2(br2.width() * fill.min(1.0), br2.height()));
            p.with_clip_rect(pr).rect_filled(br2, 12.0, rgba(0xffffff, 0.18));
        }
        let ic_c = pos2(br2.min.x + 32.0 + 13.0, br2.center().y);
        match ic {
            Some(icn) => {
                let fly = ((t - self.btn_fly) / 0.7) as f32;
                let (dx, dy, a) = if (0.0..1.0).contains(&fly) {
                    if fly < 0.45 { (40.0 * fly / 0.45, -30.0 * fly / 0.45, 1.0 - fly / 0.45) } else { let u = (fly - 0.45) / 0.55; (-16.0 * (1.0 - u), 10.0 * (1.0 - u), u) }
                } else if hov {
                    (2.0, -2.0, 1.0)
                } else {
                    (0.0, 0.0, 1.0)
                };
                icon(p, icn, Rect::from_center_size(ic_c + vec2(dx, dy), vec2(26.0, 26.0)), Color32::WHITE.gamma_multiply(a), 1.8);
            }
            None => spinner(p, ic_c, 11.0, t, Color32::WHITE, rgba(0xffffff, 0.35), 2.5),
        }
        p.text(pos2(br2.min.x + 32.0 + 26.0 + 14.0, br2.center().y), Align2::LEFT_CENTER, &label, font(18.0, "inter-m"), Color32::WHITE);
        if r.clicked() && enabled {
            if s.phase == Phase::Ready {
                self.btn_fly = t;
                self.eng.send(self.opcion, self.por_materia.clone());
            } else {
                self.eng.start_scan();
            }
        }
        if matches!(s.phase, Phase::Done | Phase::Error) || s.verifying {
            let g = wrapped(p, &s.message, 14.5, "inter", MUTED, rr.max.x - 30.0 - (br.max.x + 22.0));
            p.galley(pos2(br.max.x + 22.0, br.center().y - g.size().y / 2.0), g, MUTED);
        }

        // activity panel
        let ar = Rect::from_min_max(pos2(rx0, stats_y), pos2(rx1, bottom));
        card(p, ar, 18.0);
        icon(p, Icon::Activity, Rect::from_center_size(pos2(ar.min.x + 38.0, ar.min.y + 36.0), vec2(24.0, 24.0)), BTN, 1.7);
        p.text(pos2(ar.min.x + 62.0, ar.min.y + 36.0), Align2::LEFT_CENTER, "Actividad reciente", font(20.0, "inter-m"), INK);
        let gw = 11.0 + text_w(p, "Moodle", 13.5, "inter") + 8.0 + 15.0 + 11.0;
        let gr = Rect::from_min_size(pos2(ar.max.x - 22.0 - gw, ar.min.y + 20.0), vec2(gw, 32.0));
        let r = ui.interact(gr, Id::new("moodlebtn"), Sense::click());
        hand(&r);
        p.rect_filled(gr, 8.0, if r.hovered() { rgb(0xe7ddd1) } else { rgb(0xefe8df) });
        p.text(pos2(gr.min.x + 11.0, gr.center().y), Align2::LEFT_CENTER, "Moodle", font(13.5, "inter"), INK2);
        icon(p, Icon::External, Rect::from_center_size(pos2(gr.max.x - 18.5, gr.center().y), vec2(15.0, 15.0)), INK2, 1.7);
        if r.clicked() {
            self.eng.open(&format!("{}/my/", crate::moodle::SITE));
        }
        let feed = Rect::from_min_max(pos2(ar.min.x + 12.0, ar.min.y + 64.0), pos2(ar.max.x - 10.0, ar.max.y - 12.0));
        self.feed(ui, feed, s, t);
    }

    fn feed(&mut self, ui: &mut egui::Ui, rect: Rect, s: &Shared, t: f64) {
        let ids: Vec<i64> = s.items.iter().map(|i| i.id).collect();
        let mut cur: Vec<&Item> = s.items.iter().filter(|i| i.status != Status::Pending).collect();
        cur.sort_by(|a, b| {
            (b.status == Status::Working).cmp(&(a.status == Status::Working))
                .then((b.status == Status::Error).cmp(&(a.status == Status::Error)))
                .then((b.status == Status::Skipped).cmp(&(a.status == Status::Skipped)))
                .then(b.at.cmp(&a.at))
        });
        let queued: Vec<&Item> = s.items.iter().filter(|i| i.status == Status::Pending).collect();
        let hist: Vec<&Item> = s.history.iter().filter(|h| !ids.contains(&h.id)).take(80).collect();

        enum Row<'a> {
            Group(String, String),
            Item(&'a Item),
        }
        let mut rows: Vec<Row> = vec![];
        if !cur.is_empty() {
            let sent = s.items.iter().filter(|i| i.status != Status::Skipped).count();
            rows.push(Row::Group("AHORA".into(), format!("{} de {}", cur.iter().filter(|i| i.status == Status::Done).count(), sent)));
            rows.extend(cur.iter().map(|i| Row::Item(i)));
        }
        if !queued.is_empty() {
            rows.push(Row::Group("EN COLA".into(), queued.len().to_string()));
            rows.extend(queued.iter().map(|i| Row::Item(i)));
        }
        let mut day = String::new();
        for h in &hist {
            let (d, _) = when(&h.at);
            if d != day {
                day = d.clone();
                rows.push(Row::Group(d.to_uppercase(), String::new()));
            }
            rows.push(Row::Item(h));
        }

        let p = ui.painter().clone();
        if rows.is_empty() {
            let c = rect.center() - vec2(0.0, 30.0);
            let pen = Pen::new(&p, Xf::scale_translate(1.0, c.x - 85.0, c.y - 60.0));
            pen.ellipse(96.0, 58.0, 66.0, 48.0, Some(rgb(0xefe7dc)), None);
            pen.rrect(58.0, 18.0, 56.0, 74.0, 7.0, Some(CARD), Some((3.0, MUTED)));
            pen.rrect(74.0, 11.0, 24.0, 12.0, 4.0, Some(CARD), Some((3.0, MUTED)));
            pen.line(&[(68.0, 44.0), (73.0, 49.0), (82.0, 40.0)], 3.0, MUTED);
            pen.line(&[(68.0, 66.0), (73.0, 71.0), (82.0, 62.0)], 3.0, MUTED);
            pen.line(&[(90.0, 46.0), (104.0, 46.0)], 3.0, MUTED);
            pen.line(&[(90.0, 68.0), (104.0, 68.0)], 3.0, MUTED);
            let scanning = matches!(s.phase, Phase::Scanning | Phase::Loading);
            p.text(c + vec2(0.0, 84.0), Align2::CENTER_CENTER, if scanning { "Buscando encuestas…" } else { "Aún no hay actividad" }, font(19.0, "inter-m"), INK);
            let g = wrapped(&p, if scanning { "Revisando todos tus cursos. Toma unos segundos." } else { "Aquí verás el resultado de los envíos de encuestas." }, 15.0, "inter", MUTED, 270.0);
            let gw = g.size().x;
            let lines = g.rows.len();
            let _ = lines;
            p.galley(pos2(c.x - gw / 2.0, c.y + 104.0), g, MUTED);
            return;
        }

        let mut open_url: Option<String> = None;
        let started = t < 1.0;
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let w = ui.available_width();
                for row in &rows {
                    match row {
                        Row::Group(a, b) => {
                            let (r, _) = ui.allocate_exact_size(vec2(w, 32.0), Sense::hover());
                            let p = ui.painter();
                            p.text(pos2(r.min.x + 12.0, r.max.y - 10.0), Align2::LEFT_CENTER, a, font(11.5, "inter-m"), FAINT);
                            p.text(pos2(r.max.x - 12.0, r.max.y - 10.0), Align2::RIGHT_CENTER, b, font(11.5, "inter"), FAINT);
                        }
                        Row::Item(it) => {
                            let hgt = if it.status == Status::Error { 74.0 } else { 60.0 };
                            let (r0, resp) = ui.allocate_exact_size(vec2(w, hgt), Sense::hover());
                            let key = format!("{}-{:?}", it.id, it.status);
                            let first = *self.seen.entry(key).or_insert(if started { -10.0 } else { t });
                            let age = ((t - first) / 0.5) as f32;
                            let e = if it.status == Status::Pending { 1.0 } else { ease_out(age) };
                            let r = r0.translate(vec2(0.0, -8.0 * (1.0 - e)));
                            let alpha = e * if it.status == Status::Pending { 0.55 } else { 1.0 };
                            let p = ui.painter().clone();
                            if it.status == Status::Working {
                                p.rect_filled(r.shrink2(vec2(0.0, 1.0)), 12.0, rgb(0xf8eee3));
                            } else if resp.hovered() {
                                p.rect_filled(r.shrink2(vec2(0.0, 1.0)), 12.0, rgb(0xf3ede5));
                            }
                            let c = pos2(r.min.x + 29.0, r.min.y + 30.0);
                            match it.status {
                                Status::Done => {
                                    p.circle_filled(c, 17.0, OKTINT.gamma_multiply(alpha));
                                    icon(&p, Icon::Tick, Rect::from_center_size(c, vec2(18.0, 18.0)), OK.gamma_multiply(alpha), 2.0);
                                }
                                Status::Error => {
                                    p.circle_filled(c, 17.0, ERRTINT.gamma_multiply(alpha));
                                    icon(&p, Icon::Alert, Rect::from_center_size(c, vec2(18.0, 18.0)), ERR.gamma_multiply(alpha), 2.0);
                                }
                                Status::Skipped => {
                                    p.circle_filled(c, 17.0, rgb(0xefe8df).gamma_multiply(alpha));
                                    icon(&p, Icon::Minus, Rect::from_center_size(c, vec2(18.0, 18.0)), MUTED.gamma_multiply(alpha), 2.0);
                                }
                                Status::Working => {
                                    p.circle_filled(c, 17.0, TINT);
                                    spinner(&p, c, 8.0, t, ACCENT, rgba(0xb4621f, 0.25), 2.0);
                                }
                                Status::Pending => {
                                    for k in 0..16 {
                                        let a0 = k as f32 / 16.0 * 360.0;
                                        let seg: Vec<Pos2> = arc(c.x, c.y, 16.0, a0, a0 + 12.0, 3).into_iter().map(|(x, y)| pos2(x, y)).collect();
                                        p.add(egui::Shape::line(seg, Stroke::new(1.4, LINE2.gamma_multiply(alpha))));
                                    }
                                }
                            }
                            let tx = r.min.x + 58.0;
                            let side_w = 118.0;
                            let tw = r.max.x - 12.0 - side_w - tx;
                            let gc = galley(&p, &it.course.to_uppercase(), 11.0, "inter", FAINT.gamma_multiply(alpha), tw + 40.0);
                            p.galley(pos2(tx, r.min.y + 13.0), gc, FAINT);
                            let gn = galley(&p, &it.name, 15.0, "inter", INK.gamma_multiply(alpha), tw);
                            p.galley(pos2(tx, r.min.y + 30.0), gn, INK);
                            if it.status == Status::Error {
                                let ge = galley(&p, &it.msg, 12.5, "inter", ERR.gamma_multiply(alpha), r.max.x - 12.0 - tx);
                                p.galley(pos2(tx, r.min.y + 50.0), ge, ERR);
                            }
                            let rx = r.max.x - 12.0;
                            if it.status == Status::Working {
                                p.text(pos2(rx, r.min.y + 30.0), Align2::RIGHT_CENTER, "enviando…", font(12.5, "inter"), ACCENT);
                            } else {
                                if it.status == Status::Skipped {
                                    p.text(pos2(rx, r.min.y + 19.0), Align2::RIGHT_CENTER, "la haces tú", font(12.0, "inter"), MUTED.gamma_multiply(alpha));
                                } else if !it.at.is_empty() {
                                    p.text(pos2(rx, r.min.y + 19.0), Align2::RIGHT_CENTER, when(&it.at).1, font(12.0, "inter"), FAINT.gamma_multiply(alpha));
                                }
                                let label = if it.status == Status::Done { "Ver en Moodle" } else { "Abrir" };
                                let lw = text_w(&p, label, 12.5, "inter");
                                let ly = if it.at.is_empty() { r.min.y + 30.0 } else { r.min.y + 40.0 };
                                let lr = Rect::from_min_max(pos2(rx - lw - 18.0, ly - 9.0), pos2(rx, ly + 9.0));
                                let lresp = ui.interact(lr, Id::new(("link", it.id, it.status as u8)), Sense::click());
                                hand(&lresp);
                                let col = ACCENT.gamma_multiply(alpha);
                                p.text(pos2(lr.min.x, ly), Align2::LEFT_CENTER, label, font(12.5, "inter"), col);
                                icon(&p, Icon::External, Rect::from_center_size(pos2(rx - 6.5, ly), vec2(13.0, 13.0)), col, 1.8);
                                if lresp.hovered() {
                                    p.line_segment([pos2(lr.min.x, ly + 8.0), pos2(lr.min.x + lw, ly + 8.0)], Stroke::new(1.0, col));
                                }
                                if lresp.clicked() {
                                    open_url = Some(it.url.clone());
                                }
                            }
                        }
                    }
                }
                ui.add_space(8.0);
            });
        });
        if let Some(u) = open_url {
            self.eng.open(&u);
        }
    }

    // -------------------------------------------------------------- per-course sheet
    fn sheet(&mut self, ctx: &Context, s: &Shared, t: f64, w: f32, h: f32) {
        if matches!(s.phase, Phase::Filling | Phase::Done | Phase::Error | Phase::Login | Phase::LoggingIn) {
            self.sheet_open = false;
        }
        if s.phase != Phase::Ready {
            return;
        }
        if self.sheet_open && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.sheet_open = false;
        }
        let a = ctx.animate_bool_with_time(Id::new("sheet_anim"), self.sheet_open, 0.22);
        if a <= 0.001 {
            return;
        }
        let _ = t;
        let courses = course_counts(s);
        let e = ease_out(a);
        const CHIPS: [(&str, usize); 6] = [("Excelente", 1), ("Muy bueno", 2), ("Bueno", 3), ("Satisfactorio", 4), ("Puede mejorar", 5), ("Omitir", 0)];
        egui::Area::new(Id::new("sheet_area")).order(Order::Foreground).fixed_pos(Pos2::ZERO).show(ctx, |ui| {
            let full = Rect::from_min_size(Pos2::ZERO, vec2(w, h));
            let bg = ui.allocate_rect(full, Sense::click());
            let p = ui.painter().clone();
            p.rect_filled(full, 0.0, Color32::from_rgba_unmultiplied(45, 36, 30, (72.0 * a) as u8));

            let card_h = 122.0;
            let sw = 660.0_f32.min(w - 80.0);
            let list_h = courses.len() as f32 * (card_h + 12.0);
            let sh = (196.0 + list_h + 92.0).min(h - 70.0);
            let sr = Rect::from_center_size(pos2(w / 2.0, h / 2.0 + 18.0 * (1.0 - e)), vec2(sw, sh));
            let shadow = Shadow { offset: [0, 18], blur: 48, spread: 0, color: Color32::from_rgba_unmultiplied(40, 25, 15, (60.0 * a) as u8) };
            p.add(shadow.as_shape(sr, 24.0));
            p.rect_filled(sr, 24.0, rgb(0xf6f0e7).gamma_multiply(a));
            p.rect_stroke(sr, 24.0, Stroke::new(1.0, LINE.gamma_multiply(a)), StrokeKind::Inside);
            // clicks on the sheet itself must not close it
            let _ = ui.interact(sr, Id::new("sheet_body"), Sense::click());
            if bg.clicked() && !sr.contains(bg.interact_pointer_pos().unwrap_or(sr.center())) {
                self.sheet_open = false;
            }
            let x0 = sr.min.x + 32.0;
            let x1 = sr.max.x - 32.0;
            icon(&p, Icon::Sliders, Rect::from_center_size(pos2(x0 + 14.0, sr.min.y + 46.0), vec2(26.0, 26.0)), ACCENT.gamma_multiply(a), 1.8);
            p.text(pos2(x0 + 40.0, sr.min.y + 46.0), Align2::LEFT_CENTER, "Tus asignaturas", font(30.0, "serif"), INK.gamma_multiply(a));
            p.text(pos2(x0, sr.min.y + 84.0), Align2::LEFT_CENTER, "Elige cómo calificar cada materia, u omítela para responderla tú.", font(15.5, "inter"), MUTED.gamma_multiply(a));
            // close
            let cr = Rect::from_center_size(pos2(x1 - 12.0, sr.min.y + 44.0), vec2(38.0, 38.0));
            let cresp = ui.interact(cr, Id::new("sheet_x"), Sense::click());
            hand(&cresp);
            if cresp.hovered() {
                p.rect_filled(cr, 10.0, rgb(0xece3d8));
            }
            icon(&p, Icon::Close, cr.shrink(10.0), INK2.gamma_multiply(a), 1.9);
            if cresp.clicked() {
                self.sheet_open = false;
            }
            // apply default to all
            let ar = Rect::from_min_max(pos2(x0, sr.min.y + 110.0), pos2(x1, sr.min.y + 156.0));
            let aresp = ui.interact(ar, Id::new("sheet_all"), Sense::click());
            hand(&aresp);
            p.rect_filled(ar, 23.0, (if aresp.hovered() { rgb(0xefe6da) } else { rgb(0xf3ece3) }).gamma_multiply(a));
            p.rect_stroke(ar, 23.0, Stroke::new(1.0, LINE2.gamma_multiply(a)), StrokeKind::Inside);
            p.text(ar.center(), Align2::CENTER_CENTER, format!("Aplicar «{}» a todas", OPTS[self.opcion - 1]), font(16.0, "inter-m"), INK2.gamma_multiply(a));
            if aresp.clicked() {
                for (c, _) in &courses {
                    self.set_materia(c, None);
                }
            }

            // course cards
            let lr = Rect::from_min_max(pos2(sr.min.x + 22.0, sr.min.y + 172.0), pos2(sr.max.x - 14.0, sr.max.y - 88.0));
            let mut picks: Vec<(String, usize)> = vec![];
            ui.scope_builder(UiBuilder::new().max_rect(lr), |ui| {
                egui::ScrollArea::vertical().id_salt("sheet_scroll").auto_shrink(false).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 12.0);
                    let cw = ui.available_width() - 8.0;
                    for (course, n) in &courses {
                        let (r, _) = ui.allocate_exact_size(vec2(cw, card_h), Sense::hover());
                        let r = r.translate(vec2(10.0, 0.0));
                        let p = ui.painter().clone();
                        let cur = self.choice(course);
                        let own = self.por_materia.contains_key(course);
                        p.rect_filled(r, 16.0, rgb(0xfcf9f4).gamma_multiply(a));
                        p.rect_stroke(r, 16.0, Stroke::new(1.0, (if own { rgb(0xe8c9aa) } else { LINE }).gamma_multiply(a)), StrokeKind::Inside);
                        let ix = r.min.x + 20.0;
                        let gn = galley(&p, course, 18.0, "inter-m", INK.gamma_multiply(a), r.width() - 90.0);
                        p.galley(pos2(ix, r.min.y + 15.0), gn, INK);
                        let sub = if own && cur != self.opcion {
                            format!("{} · calificación propia", plural(*n, "encuesta pendiente", "encuestas pendientes"))
                        } else {
                            plural(*n, "encuesta pendiente", "encuestas pendientes")
                        };
                        p.text(pos2(ix, r.min.y + 50.0), Align2::LEFT_CENTER, sub, font(13.5, "inter"), MUTED.gamma_multiply(a));
                        let ic = Rect::from_center_size(pos2(r.max.x - 28.0, r.min.y + 30.0), vec2(22.0, 22.0));
                        if cur == 0 {
                            p.circle_stroke(ic.center(), 10.0, Stroke::new(1.6, FAINT.gamma_multiply(a)));
                            icon(&p, Icon::Minus, ic.shrink(4.0), FAINT.gamma_multiply(a), 1.8);
                        } else {
                            icon(&p, Icon::CheckCircle, ic, ACCENT.gamma_multiply(a), 1.6);
                        }
                        // chips
                        let avail = r.width() - 40.0;
                        let mut fs = 14.0;
                        let mut ws: Vec<f32> = CHIPS.iter().map(|(l, _)| text_w(&p, l, fs, "inter") + 22.0).collect();
                        if ws.iter().sum::<f32>() + 5.0 * 6.0 > avail {
                            fs = 12.5;
                            ws = CHIPS.iter().map(|(l, _)| text_w(&p, l, fs, "inter") + 16.0).collect();
                        }
                        let extra = ((avail - 5.0 * 6.0 - ws.iter().sum::<f32>()) / 6.0).max(0.0);
                        let mut x = ix;
                        for (k, (label, val)) in CHIPS.iter().enumerate() {
                            let cwk = ws[k] + extra;
                            let chip = Rect::from_min_size(pos2(x, r.min.y + 72.0), vec2(cwk, 34.0));
                            x += cwk + 6.0;
                            let resp = ui.interact(chip, Id::new(("chip", course.as_str(), k)), Sense::click());
                            hand(&resp);
                            let on = cur == *val;
                            let skip = *val == 0;
                            let (fill, stroke, txt) = match (on, skip) {
                                (true, false) => (TINT, ACCENT, ACCENT),
                                (true, true) => (rgb(0xe9e1d7), MUTED, INK2),
                                (false, _) if resp.hovered() => (rgb(0xf4ece2), LINE2, INK),
                                _ => (rgb(0xfcf9f4), LINE, INK2),
                            };
                            p.rect_filled(chip, 17.0, fill.gamma_multiply(a));
                            p.rect_stroke(chip, 17.0, Stroke::new(if on { 1.4 } else { 1.0 }, stroke.gamma_multiply(a)), StrokeKind::Inside);
                            p.text(chip.center(), Align2::CENTER_CENTER, *label, font(fs, if on { "inter-m" } else { "inter" }), txt.gamma_multiply(a));
                            if resp.clicked() {
                                picks.push((course.clone(), *val));
                            }
                        }
                    }
                });
            });
            for (c, v) in picks {
                // picking the bulk rating again simply follows the bulk rating
                self.set_materia(&c, if v == self.opcion { None } else { Some(v) });
            }

            // footer
            p.line_segment([pos2(sr.min.x + 1.0, sr.max.y - 76.0), pos2(sr.max.x - 1.0, sr.max.y - 76.0)], Stroke::new(1.0, LINE.gamma_multiply(a)));
            let plan: Vec<usize> = s.items.iter().map(|i| self.choice(&i.course)).collect();
            let send = plan.iter().filter(|&&n| n > 0).count();
            let omit = plan.len() - send;
            let summary = if omit > 0 {
                format!("Se enviarán {} · {} para ti", plural(send, "encuesta", "encuestas"), plural(omit, "queda", "quedan"))
            } else {
                format!("Se enviarán {}", plural(send, "encuesta", "encuestas"))
            };
            p.text(pos2(x0, sr.max.y - 38.0), Align2::LEFT_CENTER, summary, font(15.0, "inter"), INK2.gamma_multiply(a));
            let lw = text_w(&p, "Listo", 16.5, "inter-m");
            let br = Rect::from_min_size(pos2(x1 - lw - 56.0, sr.max.y - 62.0), vec2(lw + 56.0, 48.0));
            let bresp = ui.interact(br, Id::new("sheet_ok"), Sense::click());
            hand(&bresp);
            let br2 = br.translate(vec2(0.0, if bresp.hovered() { -1.0 } else { 0.0 }));
            grad_rrect(&p, br2, 12.0, BTN.gamma_multiply(a), BTN2.gamma_multiply(a));
            p.text(br2.center(), Align2::CENTER_CENTER, "Listo", font(16.5, "inter-m"), Color32::WHITE.gamma_multiply(a));
            if bresp.clicked() {
                self.sheet_open = false;
            }
        });
    }

    // -------------------------------------------------------------- test screenshots
    fn screenshot(&mut self, ctx: &Context, t: f64) {
        let Some(shot) = &mut self.shot else { return };
        if !shot.requested && t >= shot.at {
            shot.requested = true;
            let path = shot.path.clone();
            let c2 = ctx.clone();
            ctx.request_screenshot(move |img| {
                let [w, h] = img.size();
                let bytes: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_array()).collect();
                let _ = image::save_buffer(&path, &bytes, w as u32, h as u32, image::ColorType::Rgba8);
                c2.send_viewport_cmd(egui::ViewportCommand::Close);
                c2.request_repaint();
            });
        }
    }
}
