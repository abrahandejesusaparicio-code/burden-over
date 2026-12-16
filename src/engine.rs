//! Background work (login, scan, send) on threads, shared with the UI.

use crate::creds::{self, Creds};
use crate::moodle::{self, Feedback, Moodle, MoodleError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Loading,
    Login,
    LoggingIn,
    Scanning,
    Ready,
    Filling,
    Done,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pending,
    Working,
    Done,
    Error,
    /// Left for the student to answer by hand.
    Skipped,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: i64,
    pub course: String,
    pub name: String,
    pub url: String,
    pub status: Status,
    #[serde(default)]
    pub msg: String,
    #[serde(default)]
    pub at: String,
}

#[derive(Clone)]
pub struct Shared {
    pub phase: Phase,
    pub user: Option<String>,
    pub message: String,
    pub login_error: String,
    pub items: Vec<Item>,
    pub history: Vec<Item>,
    /// after sending: double-checking that nothing else unlocked
    pub verifying: bool,
}

#[derive(Clone)]
pub struct Engine {
    pub shared: Arc<Mutex<Shared>>,
    found: Arc<Mutex<Vec<Feedback>>>,
    pub demo: bool,
    ctx: eframe::egui::Context,
}

pub fn config_dir() -> PathBuf {
    dir()
}

fn dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")).join("moodle-opinion-bot")
}
fn token_file() -> PathBuf {
    dir().join("token")
}
fn history_file() -> PathBuf {
    dir().join("history.json")
}

fn now() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn load_history() -> Vec<Item> {
    std::fs::read_to_string(history_file())
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<Item>>(&s).ok())
        .map(|mut h| {
            h.truncate(300);
            h
        })
        .unwrap_or_default()
}

fn save_token(token: &str) {
    let _ = std::fs::create_dir_all(dir());
    let _ = std::fs::write(token_file(), token);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(token_file(), std::fs::Permissions::from_mode(0o600));
    }
}

fn read_token() -> Option<String> {
    std::fs::read_to_string(token_file()).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

impl Engine {
    pub fn new(ctx: eframe::egui::Context, demo: bool) -> Self {
        let e = Self {
            shared: Arc::new(Mutex::new(Shared {
                phase: Phase::Loading,
                user: None,
                message: String::new(),
                login_error: String::new(),
                items: vec![],
                history: vec![],
                verifying: false,
            })),
            found: Arc::new(Mutex::new(vec![])),
            demo,
            ctx,
        };
        let me = e.clone();
        std::thread::spawn(move || me.init_session());
        e
    }

    pub fn snapshot(&self) -> Shared {
        self.shared.lock().unwrap().clone()
    }

    fn set(&self, f: impl FnOnce(&mut Shared)) {
        f(&mut self.shared.lock().unwrap());
        self.ctx.request_repaint();
    }

    fn client(&self) -> Option<Moodle> {
        read_token().map(Moodle::new)
    }

    /// A fresh session from the saved ID and password; None = nothing saved.
    fn relogin(&self) -> Option<Result<Moodle, MoodleError>> {
        let c = creds::load().filter(|c| !c.pass.is_empty())?;
        Some(moodle::login(&c.user, &c.pass).map(|t| {
            save_token(&t);
            Moodle::new(t)
        }))
    }

    /// The saved session, or a new one from the saved details if there's none.
    fn session(&self) -> Result<Moodle, MoodleError> {
        match self.client() {
            Some(m) => Ok(m),
            None => self.relogin().unwrap_or_else(|| Err(MoodleError("No hay sesión. Entra de nuevo.".into()))),
        }
    }

    /// Runs `f`; if Moodle rejected the session token, renews it once and runs `f` again.
    fn with_session<T>(&self, f: impl Fn(&Moodle) -> Result<T, MoodleError>) -> Result<T, MoodleError> {
        let m = self.session()?;
        match f(&m) {
            Err(MoodleError(e)) if is_token_error(&e) => {
                let _ = std::fs::remove_file(token_file());
                match self.relogin() {
                    Some(m) => f(&m?),
                    None => Err(MoodleError(e)),
                }
            }
            r => r,
        }
    }

    /// The saved details didn't work: wrong password → ask again; anything else → show it.
    fn relogin_failed(&self, e: String) {
        if friendly_login_error(&e) == BAD_LOGIN {
            creds::forget_password();
            self.set(|s| {
                s.phase = Phase::Login;
                s.login_error = "Tu contraseña guardada ya no funciona (¿la cambiaste?).".into();
            });
        } else {
            self.set(|s| {
                s.phase = Phase::Error;
                s.message = e;
            });
        }
    }

    fn init_session(&self) {
        if self.demo {
            if std::env::var("BO_DEMO_LOGIN").is_ok() {
                self.set(|s| s.phase = Phase::Login);
                return;
            }
            self.set(|s| s.user = Some("Modo demo".into()));
            return self.scan();
        }
        if self.client().is_none() && creds::load().is_none_or(|c| c.pass.is_empty()) {
            self.set(|s| s.phase = Phase::Login);
            return;
        }
        match self.with_session(|m| m.site_info()) {
            Ok((_, name)) => {
                let name = title_case(name.trim_matches(|c: char| c == '.' || c.is_whitespace()));
                let hist = load_history();
                self.set(|s| {
                    s.user = Some(name);
                    s.history = hist;
                });
                self.scan();
            }
            Err(MoodleError(e)) if creds::load().is_some_and(|c| !c.pass.is_empty()) && self.client().is_none() => self.relogin_failed(e),
            Err(MoodleError(e)) if is_token_error(&e) => {
                let _ = std::fs::remove_file(token_file());
                self.set(|s| {
                    s.phase = Phase::Login;
                    s.login_error = "Tu sesión expiró. Entra de nuevo.".into();
                });
            }
            Err(MoodleError(e)) => self.set(|s| {
                s.phase = Phase::Error;
                s.message = e;
            }),
        }
    }

    /// `remember`: keep the ID and password on this computer for next time.
    pub fn login(&self, user: String, pass: String, remember: bool) {
        self.set(|s| {
            s.phase = Phase::LoggingIn;
            s.login_error.clear();
        });
        let me = self.clone();
        std::thread::spawn(move || {
            if me.demo {
                std::thread::sleep(Duration::from_millis(1200));
                if pass != "demo" {
                    me.set(|s| {
                        s.phase = Phase::Login;
                        s.login_error = "Usuario o contraseña incorrectos.".into();
                    });
                    return;
                }
                me.set(|s| s.user = Some("Modo demo".into()));
                return me.scan();
            }
            match moodle::login(&user, &pass) {
                Ok(token) => {
                    save_token(&token);
                    creds::save(&Creds { user: user.trim().to_string(), pass: if remember { pass } else { String::new() } });
                    me.init_session();
                }
                Err(MoodleError(e)) => me.set(|s| {
                    s.phase = Phase::Login;
                    s.login_error = friendly_login_error(&e);
                }),
            }
        });
    }

    pub fn logout(&self) {
        if !self.demo {
            let _ = std::fs::remove_file(token_file());
            // logging out on purpose: don't sign back in by itself, but keep the ID filled in
            creds::forget_password();
        }
        self.set(|s| {
            s.phase = Phase::Login;
            s.user = None;
            s.items.clear();
            s.history.clear();
            s.message.clear();
            s.login_error.clear();
        });
    }

    pub fn start_scan(&self) {
        let me = self.clone();
        // never got as far as reading the profile (e.g. opened offline): start over
        let fresh = !self.demo && self.shared.lock().unwrap().user.is_none();
        self.set(|s| {
            s.phase = Phase::Scanning;
            s.items.clear();
        });
        std::thread::spawn(move || if fresh { me.init_session() } else { me.scan() });
    }

    fn scan(&self) {
        self.set(|s| {
            s.phase = Phase::Scanning;
            s.items.clear();
            s.message = "Buscando encuestas pendientes…".into();
        });
        let pending = if self.demo {
            std::thread::sleep(Duration::from_millis(2500));
            Ok(demo_pending())
        } else {
            self.with_session(|m| m.site_info().and_then(|(uid, _)| m.find_pending(uid, None, &|msg| self.set(|s| s.message = msg))))
        };
        match pending {
            Ok(p) => {
                let items: Vec<Item> = p.iter().map(item_for).collect();
                let n = items.len();
                *self.found.lock().unwrap() = p;
                self.set(|s| {
                    s.items = items;
                    if n > 0 {
                        s.phase = Phase::Ready;
                        s.message = format!("{n} encuestas esperando.");
                    } else {
                        s.phase = Phase::Done;
                        s.message = "Nada pendiente. Todo al día.".into();
                    }
                });
            }
            Err(MoodleError(e)) => self.set(|s| {
                s.phase = Phase::Error;
                s.message = e;
            }),
        }
    }

    /// Sends every pending survey. `default` is the rating (1–5) for all courses, `per`
    /// overrides it by course (0 = leave it for the student). Some courses chain their
    /// surveys (each one only appears once the previous is done), so after a round the
    /// courses that got something sent are searched again until nothing new unlocks.
    pub fn send(&self, default: usize, per: HashMap<String, usize>) {
        self.set(|s| s.phase = Phase::Filling);
        let me = self.clone();
        std::thread::spawn(move || {
            let rate = |course: &str| per.get(course).copied().unwrap_or(default);
            let m = if me.demo { None } else { me.session().ok() };
            let uid: Option<i64> = if me.demo { Some(0) } else { m.as_ref().and_then(|m| m.site_info().ok()).map(|(u, _)| u) };
            // None = the search itself failed (so we can't claim everything is done)
            let search = |only: Option<&[i64]>, round: usize| -> Option<Vec<Feedback>> {
                if me.demo {
                    std::thread::sleep(Duration::from_millis(900));
                    return Some(if only.is_some() { demo_unlocked(round) } else { vec![] });
                }
                m.as_ref()?.find_pending(uid?, only, &|_| {}).ok()
            };
            let mut verified = false;
            let (mut ok, mut fails, mut skipped, mut unlocked) = (0, 0, 0, 0);
            let mut start = 0;
            for round in 0..20 {
                let found = me.found.lock().unwrap().clone();
                let courses: Vec<String> = me.shared.lock().unwrap().items.iter().map(|i| i.course.clone()).collect();
                let todo: Vec<usize> = (start..found.len()).filter(|&k| rate(&courses[k]) > 0).collect();
                skipped += found.len() - start - todo.len();
                me.set(|s| {
                    for k in start..s.items.len() {
                        if rate(&s.items[k].course) == 0 {
                            s.items[k].status = Status::Skipped;
                            s.items[k].at = now();
                        }
                    }
                });
                let mut sent_in: Vec<i64> = vec![];
                for &k in &todo {
                    let fb = &found[k];
                    me.set(|s| {
                        s.items[k].status = Status::Working;
                        let total = s.items.iter().filter(|i| i.status != Status::Skipped).count();
                        s.message = format!("Enviando {} de {}…", ok + fails + 1, total);
                    });
                    let r = if me.demo {
                        std::thread::sleep(Duration::from_millis(1100));
                        if k == 3 { Err(MoodleError("Moodle no aceptó la página 1.".into())) } else { Ok(()) }
                    } else {
                        match &m {
                            Some(m) => m.fill_feedback(fb, rate(&courses[k])),
                            None => Err(MoodleError("No hay sesión.".into())),
                        }
                    };
                    let done = me.shared.lock().unwrap().items[k].clone();
                    let entry = match r {
                        Ok(()) => {
                            ok += 1;
                            if !sent_in.contains(&fb.course) {
                                sent_in.push(fb.course);
                            }
                            Item { status: Status::Done, at: now(), ..done }
                        }
                        Err(MoodleError(e)) => {
                            fails += 1;
                            Item { status: Status::Error, msg: e, at: now(), ..done }
                        }
                    };
                    me.save_history(&entry);
                    me.set(|s| s.items[k] = entry);
                }
                if sent_in.is_empty() {
                    break;
                }
                // did finishing those unlock the next survey in the chain? Don't trust a single
                // look: check the same courses again after a pause (Moodle can be slow to
                // unlock), then every course, and only then call it done.
                me.set(|s| s.verifying = true);
                let known: Vec<i64> = me.found.lock().unwrap().iter().map(|f| f.cmid).collect();
                let fresh_only = |v: Vec<Feedback>| v.into_iter().filter(|f| !known.contains(&f.cmid)).collect::<Vec<_>>();
                let checks: [(Option<&[i64]>, u64, &str); 3] = [
                    (Some(&sent_in), 0, "Revisando si se desbloquearon más encuestas…"),
                    (Some(&sent_in), if me.demo { 1 } else { 8 }, "Comprobando otra vez, por si Moodle tarda en desbloquearlas…"),
                    (None, 0, "Comprobando todos tus cursos para confirmar que no quede ninguna…"),
                ];
                let mut new = vec![];
                let mut failed = false;
                for (only, wait, msg) in checks {
                    me.set(|s| s.message = msg.into());
                    std::thread::sleep(Duration::from_secs(wait));
                    match search(only, round) {
                        Some(v) => {
                            new = fresh_only(v);
                            if !new.is_empty() {
                                break;
                            }
                        }
                        None => failed = true,
                    }
                }
                me.set(|s| s.verifying = false);
                if new.is_empty() {
                    verified = !failed;
                    break;
                }
                unlocked += new.len();
                start = found.len();
                let items: Vec<Item> = new.iter().map(item_for).collect();
                me.found.lock().unwrap().extend(new);
                me.set(|s| s.items.extend(items));
            }
            let extra = if skipped > 0 { format!(" {skipped} quedan para ti.") } else { String::new() };
            let chain = if unlocked > 0 { format!(" ({unlocked} {} en el camino)", if unlocked == 1 { "se desbloqueó" } else { "se desbloquearon" }) } else { String::new() };
            let check = match (ok > 0, verified) {
                (false, _) => String::new(),
                (true, true) if fails == 0 && skipped == 0 => " Verificado: no queda ninguna.".into(),
                (true, true) => " Verificado: no apareció ninguna más.".into(),
                (true, false) => " No pude verificar si quedan más: dale a Buscar de nuevo.".into(),
            };
            me.set(|s| {
                s.phase = Phase::Done;
                s.verifying = false;
                s.message = if fails > 0 {
                    format!("{ok} enviadas{chain}, {fails} con error.{extra}{check}")
                } else {
                    format!("{ok} enviadas{chain}. Burden over.{extra}{check}")
                };
            });
        });
    }

    fn save_history(&self, entry: &Item) {
        if self.demo {
            return;
        }
        let mut hist: Vec<Item> = load_history().into_iter().filter(|h| h.id != entry.id).collect();
        hist.insert(0, entry.clone());
        hist.truncate(300);
        let _ = std::fs::create_dir_all(dir());
        let _ = std::fs::write(history_file(), serde_json::to_string(&hist).unwrap_or_default());
    }

    pub fn open(&self, url: &str) {
        if url.starts_with(moodle::SITE) {
            let url = url.to_string();
            std::thread::spawn(move || {
                let _ = open::that(url);
            });
        }
    }
}

const BAD_LOGIN: &str = "Usuario o contraseña incorrectos.";

/// Moodle's answer when the session token expired or was revoked.
fn is_token_error(e: &str) -> bool {
    let l = e.to_lowercase();
    l.contains("token") || l.contains("ficha")
}

fn friendly_login_error(e: &str) -> String {
    let l = e.to_lowercase();
    if l.contains("invalid") || l.contains("inválid") || l.contains("incorrect") || l.contains("nombre de usuario") {
        BAD_LOGIN.into()
    } else {
        e.to_string()
    }
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn item_for(f: &Feedback) -> Item {
    Item {
        id: f.cmid,
        course: moodle::short_course(&f.coursename),
        name: f.name.clone(),
        url: f.url(),
        status: Status::Pending,
        msg: String::new(),
        at: String::new(),
    }
}

/// Demo: finishing the first round "unlocks" the next survey of a chained course.
fn demo_unlocked(round: usize) -> Vec<Feedback> {
    if round > 0 {
        return vec![];
    }
    vec![Feedback { id: 90, course: 1, cmid: 90, name: "Envíanos tu Opinión 16".into(), coursename: "X - Física Aplicada I".into() }]
}

fn demo_pending() -> Vec<Feedback> {
    let mut v = vec![
        ("Física Aplicada I", "Envíanos tu Opinión 15"),
        ("Química Aplicada", "Envíanos tu Opinión 5"),
        ("Química Aplicada", "Envíanos tu Opinión 10"),
    ];
    let names: Vec<String> = (2..11).map(|n| format!("Envíanos tu Opinión {n}")).collect();
    for n in &names {
        v.push(("Circuitos Eléctricos I", n.as_str()));
    }
    v.into_iter()
        .enumerate()
        .map(|(k, (c, n))| Feedback { id: k as i64, course: 1, cmid: k as i64, name: n.into(), coursename: format!("X - {c}") })
        .collect()
}
