//! Talks to ULatina's Moodle through the mobile-app web-service API.

use serde_json::Value;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;

pub const SITE: &str = "https://moodle.ulatina.edu.pa";

// ULatina's server doesn't send its intermediate certificate, so a normal TLS
// client can't verify it. We ship the (public) chain and pin it, falling back
// to the standard Mozilla roots if the university ever changes provider.
const ROOT_R46: &[u8] = include_bytes!("../assets/sectigo-root-r46.pem");
const DV_R36: &[u8] = include_bytes!("../assets/sectigo-dv-r36.pem");

#[derive(Debug, Clone)]
pub struct MoodleError(pub String);

impl std::fmt::Display for MoodleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

pub type Res<T> = Result<T, MoodleError>;

fn err<T>(msg: impl Into<String>) -> Res<T> {
    Err(MoodleError(msg.into()))
}

fn agents() -> &'static [ureq::Agent] {
    static AGENTS: OnceLock<Vec<ureq::Agent>> = OnceLock::new();
    AGENTS.get_or_init(|| {
        use ureq::tls::{Certificate, RootCerts, TlsConfig};
        let build = |roots: RootCerts| -> ureq::Agent {
            ureq::Agent::config_builder()
                .tls_config(TlsConfig::builder().root_certs(roots).build())
                .timeout_global(Some(Duration::from_secs(60)))
                .http_status_as_error(false)
                .user_agent("MoodleMobile")
                .build()
                .into()
        };
        let pinned: Vec<Certificate<'static>> = [ROOT_R46, DV_R36]
            .iter()
            .filter_map(|pem| Certificate::from_pem(pem).ok())
            .collect();
        vec![build(RootCerts::new_with_certs(&pinned)), build(RootCerts::WebPki)]
    })
}

fn post(url: &str, form: &[(String, String)]) -> Res<Value> {
    let mut last = String::new();
    for agent in agents() {
        match agent.post(url).send_form(form.iter().map(|(k, v)| (k.as_str(), v.as_str()))) {
            Ok(mut resp) => {
                let body = resp.body_mut().read_to_string().map_err(|e| MoodleError(format!("Respuesta inválida de Moodle: {e}")))?;
                return serde_json::from_str(&body).map_err(|_| MoodleError("Moodle respondió algo inesperado.".into()));
            }
            Err(e) => last = e.to_string(),
        }
    }
    err(format!("No se pudo conectar a Moodle ({last})."))
}

/// Form parameters in Moodle's `a[0][b]=c` style.
#[derive(Default)]
pub struct P(Vec<(String, String)>);

impl P {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn kv(mut self, k: impl Into<String>, v: impl ToString) -> Self {
        self.0.push((k.into(), v.to_string()));
        self
    }
}

pub fn login(username: &str, password: &str) -> Res<String> {
    let v = post(
        &format!("{SITE}/login/token.php"),
        &[
            ("username".into(), username.trim().into()),
            ("password".into(), password.into()),
            ("service".into(), "moodle_mobile_app".into()),
        ],
    )?;
    match v.get("token").and_then(Value::as_str) {
        Some(t) => Ok(t.to_string()),
        None => err(v.get("error").and_then(Value::as_str).unwrap_or("No se pudo iniciar sesión.").to_string()),
    }
}

pub struct Moodle {
    token: String,
}

fn truthy(v: &Value) -> bool {
    v.as_bool().unwrap_or_else(|| v.as_i64().unwrap_or(0) != 0)
}

fn i(v: &Value) -> i64 {
    v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse().ok())).unwrap_or(0)
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

#[derive(Clone, Debug)]
pub struct Feedback {
    pub id: i64,
    pub course: i64,
    pub cmid: i64,
    pub name: String,
    pub coursename: String,
}

impl Feedback {
    pub fn url(&self) -> String {
        format!("{SITE}/mod/feedback/view.php?id={}", self.cmid)
    }
}

pub fn short_course(name: &str) -> String {
    match name.split_once(" - ") {
        Some((_, rest)) => rest.trim().to_string(),
        None => name.to_string(),
    }
}

/// Run `f` over `items` on a few threads, keeping order.
fn par_map<T: Sync, U: Send>(items: &[T], workers: usize, f: impl Fn(&T) -> U + Sync) -> Vec<U> {
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<Option<U>>> = Mutex::new((0..items.len()).map(|_| None).collect());
    std::thread::scope(|sc| {
        for _ in 0..workers.min(items.len().max(1)) {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                if k >= items.len() {
                    break;
                }
                let r = f(&items[k]);
                out.lock().unwrap()[k] = Some(r);
            });
        }
    });
    out.into_inner().unwrap().into_iter().map(|x| x.unwrap()).collect()
}

fn strip_tags(t: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in t.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// "r>>>>>Excelente|Muy Bueno<<<<<1" -> ('r', ["Excelente", "Muy Bueno"])
fn parse_options(presentation: &str) -> (char, Vec<String>) {
    let (subtype, rest) = match presentation.split_once(">>>>>") {
        Some((a, b)) => (a.trim().chars().next().unwrap_or('r'), b),
        None => ('r', presentation),
    };
    let rest = rest.split("<<<<<").next().unwrap_or("");
    let opts = rest
        .split('|')
        .map(|o| {
            let o = o.trim();
            let o = o.split_once("####").map(|(_, l)| l).unwrap_or(o);
            strip_tags(o)
        })
        .collect();
    (subtype, opts)
}

fn answer_for(item: &Value, opcion: usize) -> Vec<(String, String)> {
    let typ = s(&item["typ"]);
    let name = format!("{typ}_{}", i(&item["id"]));
    let required = truthy(&item["required"]);
    match typ.as_str() {
        "multichoice" | "multichoicerated" => {
            let (sub, opts) = parse_options(item["presentation"].as_str().unwrap_or(""));
            let idx = opcion.clamp(1, opts.len().max(1));
            if sub == 'c' {
                vec![(format!("{name}[0]"), idx.to_string())]
            } else {
                vec![(name, idx.to_string())]
            }
        }
        "textarea" | "textfield" if required => vec![(name, "Ninguno".into())],
        "numeric" => {
            let first = item["presentation"].as_str().unwrap_or("").split('|').next().unwrap_or("").to_string();
            let v = first.parse::<f64>().map(|f| f as i64).unwrap_or(0);
            vec![(name, v.to_string())]
        }
        _ => vec![],
    }
}

impl Moodle {
    pub fn new(token: String) -> Self {
        Self { token }
    }

    pub fn call(&self, func: &str, params: P) -> Res<Value> {
        let mut form = vec![
            ("wstoken".to_string(), self.token.clone()),
            ("wsfunction".to_string(), func.to_string()),
            ("moodlewsrestformat".to_string(), "json".to_string()),
        ];
        form.extend(params.0);
        let v = post(&format!("{SITE}/webservice/rest/server.php"), &form)?;
        if v.get("exception").is_some() {
            let msg = v.get("message").and_then(Value::as_str).or(v.get("errorcode").and_then(Value::as_str)).unwrap_or("error");
            return err(msg.to_string());
        }
        Ok(v)
    }

    /// (userid, full name)
    pub fn site_info(&self) -> Res<(i64, String)> {
        let v = self.call("core_webservice_get_site_info", P::new())?;
        Ok((i(&v["userid"]), s(&v["fullname"])))
    }

    /// Pending surveys in all courses, or only in `only` (course ids) when given.
    pub fn find_pending(&self, userid: i64, only: Option<&[i64]>, progress: &dyn Fn(String)) -> Res<Vec<Feedback>> {
        progress("Leyendo tus cursos…".into());
        let courses = self.call("core_enrol_get_users_courses", P::new().kv("userid", userid))?;
        let courses: Vec<(i64, String)> = courses
            .as_array()
            .map(|a| a.iter().map(|c| (i(&c["id"]), if c["fullname"].is_string() { s(&c["fullname"]) } else { s(&c["shortname"]) })).collect())
            .unwrap_or_default();
        let courses: Vec<(i64, String)> = courses.into_iter().filter(|c| only.is_none_or(|o| o.contains(&c.0))).collect();
        if courses.is_empty() {
            return Ok(vec![]);
        }
        progress(format!("Buscando encuestas en {} cursos…", courses.len()));
        let mut p = P::new();
        for (k, (id, _)) in courses.iter().enumerate() {
            p = p.kv(format!("courseids[{k}]"), id);
        }
        let fbs = self.call("mod_feedback_get_feedbacks_by_courses", p)?;
        let fbs: Vec<Feedback> = fbs["feedbacks"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|f| Feedback {
                        id: i(&f["id"]),
                        course: i(&f["course"]),
                        cmid: i(&f["coursemodule"]),
                        name: s(&f["name"]).split_whitespace().collect::<Vec<_>>().join(" "),
                        coursename: courses.iter().find(|c| c.0 == i(&f["course"])).map(|c| c.1.clone()).unwrap_or_default(),
                    })
                    .collect()
            })
            .unwrap_or_default();

        progress(format!("Revisando {} encuestas…", fbs.len()));
        let mut course_ids: Vec<i64> = fbs.iter().map(|f| f.course).collect();
        course_ids.sort();
        course_ids.dedup();
        let completed: Vec<i64> = par_map(&course_ids, 6, |cid| {
            self.call("core_completion_get_activities_completion_status", P::new().kv("courseid", cid).kv("userid", userid))
                .ok()
                .and_then(|v| v["statuses"].as_array().cloned())
                .unwrap_or_default()
                .iter()
                .filter(|st| matches!(i(&st["state"]), 1 | 2))
                .map(|st| i(&st["cmid"]))
                .collect::<Vec<_>>()
        })
        .into_iter()
        .flatten()
        .collect();

        let todo: Vec<Feedback> = fbs.into_iter().filter(|f| !completed.contains(&f.cmid)).collect();
        let keep = par_map(&todo, 6, |f| {
            match self.call("mod_feedback_get_feedback_access_information", P::new().kv("feedbackid", f.id).kv("courseid", f.course)) {
                Ok(a) => {
                    !truthy(&a["isalreadysubmitted"]) && !truthy(&a["isempty"]) && truthy(&a["cancomplete"]) && truthy(&a["isopen"])
                }
                Err(_) => false,
            }
        });
        let mut pending: Vec<Feedback> = todo.into_iter().zip(keep).filter(|(_, k)| *k).map(|(f, _)| f).collect();
        pending.sort_by(|a, b| (&a.coursename, a.cmid).cmp(&(&b.coursename, b.cmid)));
        Ok(pending)
    }

    pub fn fill_feedback(&self, fb: &Feedback, opcion: usize) -> Res<()> {
        let base = || P::new().kv("feedbackid", fb.id).kv("courseid", fb.course);
        let launch = self.call("mod_feedback_launch_feedback", base())?;
        let mut page = i(&launch["gopage"]).max(0);
        for _ in 0..50 {
            let pi = self.call("mod_feedback_get_page_items", base().kv("page", page))?;
            let mut p = base().kv("page", page).kv("goprevious", 0);
            let mut k = 0;
            for item in pi["items"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) {
                if !truthy(&item["hasvalue"]) {
                    continue;
                }
                for (name, value) in answer_for(item, opcion) {
                    p = p.kv(format!("responses[{k}][name]"), name).kv(format!("responses[{k}][value]"), value);
                    k += 1;
                }
            }
            let r = self.call("mod_feedback_process_page", p)?;
            if truthy(&r["completed"]) {
                return Ok(());
            }
            let next = i(&r["jumpto"]);
            if next == page || next < 0 {
                let warn: Vec<String> = r["warnings"].as_array().map(|w| w.iter().map(|x| s(&x["message"])).collect()).unwrap_or_default();
                return err(format!("Moodle no aceptó la página {}. {}", page + 1, warn.join("; ")).trim().to_string());
            }
            page = next;
        }
        err("Demasiadas páginas, abortado.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options() {
        let (t, o) = parse_options("r>>>>>Excelente\r|Muy Bueno\r|Bueno|Satisfactorio|Puede mejorar<<<<<1");
        assert_eq!(t, 'r');
        assert_eq!(o, vec!["Excelente", "Muy Bueno", "Bueno", "Satisfactorio", "Puede mejorar"]);
        let (_, o) = parse_options("r>>>>>0####Excelente|1####Bueno");
        assert_eq!(o, vec!["Excelente", "Bueno"]);
    }

    #[test]
    fn answers() {
        let item = serde_json::json!({"typ": "multichoice", "id": 7, "presentation": "r>>>>>A|B|C", "required": 1});
        assert_eq!(answer_for(&item, 1), vec![("multichoice_7".to_string(), "1".to_string())]);
        assert_eq!(answer_for(&item, 9), vec![("multichoice_7".to_string(), "3".to_string())]);
        assert_eq!(short_course("UDH-B1-001 - Física Aplicada I"), "Física Aplicada I");
    }
}
