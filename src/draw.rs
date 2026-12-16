//! Small vector-drawing toolkit on top of egui's painter: affine transforms,
//! rounded shapes, round-capped strokes, gradients and line icons.

use eframe::egui::{self, Color32, FontFamily, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke, pos2};
use std::f32::consts::TAU;

pub const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub fn rgba(hex: u32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, (a.clamp(0.0, 1.0) * 255.0) as u8)
}

pub fn font(size: f32, fam: &str) -> FontId {
    FontId::new(size, FontFamily::Name(fam.into()))
}

/// x' = a·x + c·y + e,  y' = b·x + d·y + f
#[derive(Clone, Copy, Debug)]
pub struct Xf {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
    f: f32,
}

impl Xf {
    pub const ID: Xf = Xf { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };

    pub fn scale_translate(s: f32, x: f32, y: f32) -> Xf {
        Xf { a: s, b: 0.0, c: 0.0, d: s, e: x, f: y }
    }
    pub fn translate(x: f32, y: f32) -> Xf {
        Xf { e: x, f: y, ..Xf::ID }
    }
    pub fn rotate_about(px: f32, py: f32, deg: f32) -> Xf {
        let (s, c) = deg.to_radians().sin_cos();
        Xf { a: c, b: s, c: -s, d: c, e: px - c * px + s * py, f: py - s * px - c * py }
    }
    pub fn scale_about(px: f32, py: f32, sx: f32, sy: f32) -> Xf {
        Xf { a: sx, b: 0.0, c: 0.0, d: sy, e: px - sx * px, f: py - sy * py }
    }
    /// `self` applied after `inner`.
    pub fn of(self, inner: Xf) -> Xf {
        Xf {
            a: self.a * inner.a + self.c * inner.b,
            b: self.b * inner.a + self.d * inner.b,
            c: self.a * inner.c + self.c * inner.d,
            d: self.b * inner.c + self.d * inner.d,
            e: self.a * inner.e + self.c * inner.f + self.e,
            f: self.b * inner.e + self.d * inner.f + self.f,
        }
    }
    pub fn ap(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f)
    }
    pub fn len(&self) -> f32 {
        (self.a * self.d - self.b * self.c).abs().sqrt()
    }
}

/// Paints in local coordinates through a transform, with an overall opacity.
#[derive(Clone)]
pub struct Pen<'a> {
    pub p: &'a Painter,
    pub xf: Xf,
    pub alpha: f32,
}

impl<'a> Pen<'a> {
    pub fn new(p: &'a Painter, xf: Xf) -> Self {
        Self { p, xf, alpha: 1.0 }
    }
    /// A child pen whose coordinates go through `local` first.
    pub fn with(&self, local: Xf) -> Pen<'a> {
        Pen { p: self.p, xf: self.xf.of(local), alpha: self.alpha }
    }
    pub fn faded(&self, a: f32) -> Pen<'a> {
        Pen { p: self.p, xf: self.xf, alpha: self.alpha * a }
    }
    fn c(&self, c: Color32) -> Color32 {
        if self.alpha >= 0.999 { c } else { c.gamma_multiply(self.alpha) }
    }
    fn pts(&self, pts: &[(f32, f32)]) -> Vec<Pos2> {
        pts.iter().map(|&(x, y)| self.xf.ap(x, y)).collect()
    }

    pub fn fill(&self, pts: &[(f32, f32)], fill: Color32) {
        if self.alpha <= 0.001 {
            return;
        }
        self.p.add(Shape::convex_polygon(self.pts(pts), self.c(fill), Stroke::NONE));
    }
    pub fn outline(&self, pts: &[(f32, f32)], w: f32, col: Color32) {
        if self.alpha <= 0.001 {
            return;
        }
        self.p.add(Shape::closed_line(self.pts(pts), Stroke::new(w * self.xf.len(), self.c(col))));
    }
    pub fn shape(&self, pts: &[(f32, f32)], fill: Option<Color32>, stroke: Option<(f32, Color32)>) {
        if let Some(f) = fill {
            self.fill(pts, f);
        }
        if let Some((w, c)) = stroke {
            self.outline(pts, w, c);
        }
    }
    pub fn rrect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, fill: Option<Color32>, stroke: Option<(f32, Color32)>) {
        self.shape(&rrect_pts(x, y, w, h, r), fill, stroke);
    }
    pub fn ellipse(&self, cx: f32, cy: f32, rx: f32, ry: f32, fill: Option<Color32>, stroke: Option<(f32, Color32)>) {
        let n = 40;
        let pts: Vec<(f32, f32)> = (0..n).map(|k| {
            let a = k as f32 / n as f32 * TAU;
            (cx + rx * a.cos(), cy + ry * a.sin())
        }).collect();
        self.shape(&pts, fill, stroke);
    }
    pub fn circle(&self, cx: f32, cy: f32, r: f32, fill: Option<Color32>, stroke: Option<(f32, Color32)>) {
        self.ellipse(cx, cy, r, r, fill, stroke);
    }
    /// Open polyline with round caps and joins (opaque colors look best).
    pub fn line(&self, pts: &[(f32, f32)], w: f32, col: Color32) {
        if self.alpha <= 0.001 || pts.len() < 2 {
            return;
        }
        let c = self.c(col);
        let sw = w * self.xf.len();
        let ps = self.pts(pts);
        for seg in ps.windows(2) {
            self.p.line_segment([seg[0], seg[1]], Stroke::new(sw, c));
        }
        for q in &ps {
            self.p.circle_filled(*q, sw / 2.0, c);
        }
    }
    /// Plain polyline (no caps), fine for translucent strokes.
    pub fn path(&self, pts: &[(f32, f32)], w: f32, col: Color32) {
        if self.alpha <= 0.001 || pts.len() < 2 {
            return;
        }
        self.p.add(Shape::line(self.pts(pts), Stroke::new(w * self.xf.len(), self.c(col))));
    }
    /// A robot limb: dark outline + light fill.
    pub fn limb(&self, pts: &[(f32, f32)], outer: Color32, inner: Color32) {
        self.line(pts, 19.0, outer);
        self.line(pts, 14.0, inner);
    }
    pub fn text(&self, x: f32, y: f32, anchor: egui::Align2, text: &str, size: f32, fam: &str, col: Color32) {
        if self.alpha <= 0.001 {
            return;
        }
        self.p.text(self.xf.ap(x, y), anchor, text, font(size * self.xf.len(), fam), self.c(col));
    }
    /// Soft radial glow.
    pub fn glow(&self, cx: f32, cy: f32, rx: f32, ry: f32, col: Color32) {
        let c = self.c(col);
        let mut m = Mesh::default();
        m.colored_vertex(self.xf.ap(cx, cy), c);
        let n = 48;
        for k in 0..=n {
            let a = k as f32 / n as f32 * TAU;
            // a middle ring makes the falloff smoother than linear
            m.colored_vertex(self.xf.ap(cx + rx * 0.5 * a.cos(), cy + ry * 0.5 * a.sin()), c.gamma_multiply(0.45));
            m.colored_vertex(self.xf.ap(cx + rx * a.cos(), cy + ry * a.sin()), Color32::TRANSPARENT);
        }
        for k in 0..n as u32 {
            let (i0, o0, i1, o1) = (1 + 2 * k, 2 + 2 * k, 3 + 2 * k, 4 + 2 * k);
            m.add_triangle(0, i0, i1);
            m.add_triangle(i0, o0, o1);
            m.add_triangle(i0, o1, i1);
        }
        self.p.add(Shape::mesh(m));
    }
}

pub fn rrect_pts(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let mut v = Vec::with_capacity(40);
    let corners = [(x + w - r, y + r, -90.0f32), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0), (x + r, y + r, 180.0)];
    for (cx, cy, start) in corners {
        for k in 0..=8 {
            let a = (start + 90.0 * k as f32 / 8.0).to_radians();
            v.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    v
}

pub fn quad(p0: (f32, f32), c: (f32, f32), p1: (f32, f32), n: usize) -> Vec<(f32, f32)> {
    (0..=n).map(|k| {
        let t = k as f32 / n as f32;
        let u = 1.0 - t;
        (u * u * p0.0 + 2.0 * u * t * c.0 + t * t * p1.0, u * u * p0.1 + 2.0 * u * t * c.1 + t * t * p1.1)
    }).collect()
}

pub fn cubic(p0: (f32, f32), c0: (f32, f32), c1: (f32, f32), p1: (f32, f32), n: usize) -> Vec<(f32, f32)> {
    (0..=n).map(|k| {
        let t = k as f32 / n as f32;
        let u = 1.0 - t;
        let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        (a * p0.0 + b * c0.0 + c * c1.0 + d * p1.0, a * p0.1 + b * c0.1 + c * c1.1 + d * p1.1)
    }).collect()
}

pub fn arc(cx: f32, cy: f32, r: f32, from_deg: f32, to_deg: f32, n: usize) -> Vec<(f32, f32)> {
    (0..=n).map(|k| {
        let a = (from_deg + (to_deg - from_deg) * k as f32 / n as f32).to_radians();
        (cx + r * a.cos(), cy + r * a.sin())
    }).collect()
}

/// Fill the area between a curve (screen points, x increasing) and a floor function.
pub fn fill_under(p: &Painter, curve: &[Pos2], floor: impl Fn(f32) -> f32, col: Color32) {
    let mut m = Mesh::default();
    for q in curve {
        m.colored_vertex(*q, col);
        m.colored_vertex(pos2(q.x, floor(q.x).max(q.y)), col);
    }
    for k in 0..curve.len().saturating_sub(1) as u32 {
        let (a, b, c, d) = (2 * k, 2 * k + 1, 2 * k + 2, 2 * k + 3);
        m.add_triangle(a, b, c);
        m.add_triangle(b, d, c);
    }
    p.add(Shape::mesh(m));
}

/// Fill the area between a ceiling (y = top) and a curve hanging below it.
pub fn fill_over(p: &Painter, curve: &[Pos2], top: f32, col: Color32) {
    let mut m = Mesh::default();
    for q in curve {
        m.colored_vertex(pos2(q.x, top), col);
        m.colored_vertex(*q, col);
    }
    for k in 0..curve.len().saturating_sub(1) as u32 {
        let (a, b, c, d) = (2 * k, 2 * k + 1, 2 * k + 2, 2 * k + 3);
        m.add_triangle(a, b, c);
        m.add_triangle(b, d, c);
    }
    p.add(Shape::mesh(m));
}

pub fn spinner(p: &Painter, c: Pos2, r: f32, t: f64, col: Color32, track: Color32, w: f32) {
    p.circle_stroke(c, r, Stroke::new(w, track));
    let start = (t * 360.0 / 0.75) as f32 % 360.0;
    let pts: Vec<Pos2> = arc(c.x, c.y, r, start, start + 100.0, 16).into_iter().map(|(x, y)| pos2(x, y)).collect();
    p.add(Shape::line(pts, Stroke::new(w, col)));
}

pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub fn ease_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

// ------------------------------------------------------------------ icons

#[derive(Clone, Copy)]
pub enum Icon {
    Layers,
    CheckCircle,
    Tick,
    Alert,
    Activity,
    External,
    Send,
    Help,
    User,
    Refresh,
    Login,
    Clipboard,
    Sliders,
    Close,
    Minus,
}

/// Lucide-style icon drawn in a 24×24 box.
pub fn icon(p: &Painter, kind: Icon, rect: Rect, col: Color32, width: f32) {
    let s = rect.width() / 24.0;
    let pen = Pen::new(p, Xf::scale_translate(s, rect.min.x, rect.min.y));
    let w = width;
    let l = |pts: &[(f32, f32)]| pen.line(pts, w, col);
    let ring = |cx: f32, cy: f32, r: f32| pen.path(&arc(cx, cy, r, 0.0, 360.0, 48), w, col);
    match kind {
        Icon::Layers => {
            pen.outline(&[(12.0, 2.0), (22.0, 7.0), (12.0, 12.0), (2.0, 7.0)], w, col);
            l(&[(2.0, 12.0), (12.0, 17.0), (22.0, 12.0)]);
            l(&[(2.0, 17.0), (12.0, 22.0), (22.0, 17.0)]);
        }
        Icon::CheckCircle => {
            ring(12.0, 12.0, 10.0);
            l(&[(8.5, 12.0), (11.0, 14.5), (15.5, 9.5)]);
        }
        Icon::Tick => l(&[(5.0, 12.5), (9.5, 17.0), (19.0, 7.5)]),
        Icon::Sliders => {
            for (y, x) in [(5.0, 14.0), (12.0, 8.0), (19.0, 16.0)] {
                l(&[(3.0, y), (x - 2.5, y)]);
                l(&[(x + 2.5, y), (21.0, y)]);
                l(&[(x - 2.5, y - 2.5), (x - 2.5, y + 2.5)]);
                l(&[(x + 2.5, y - 2.5), (x + 2.5, y + 2.5)]);
            }
        }
        Icon::Close => {
            l(&[(6.0, 6.0), (18.0, 18.0)]);
            l(&[(18.0, 6.0), (6.0, 18.0)]);
        }
        Icon::Minus => l(&[(6.0, 12.0), (18.0, 12.0)]),
        Icon::Alert => {
            let mut t = vec![(10.3, 3.9), (13.7, 3.9)];
            t.extend(quad((13.7, 3.9), (12.0, 1.0), (10.3, 3.9), 6));
            l(&[(12.0, 3.0), (21.6, 19.5)]);
            l(&[(21.6, 19.5), (2.4, 19.5)]);
            l(&[(2.4, 19.5), (12.0, 3.0)]);
            l(&[(12.0, 9.0), (12.0, 13.0)]);
            l(&[(12.0, 16.8), (12.0, 16.9)]);
        }
        Icon::Activity => l(&[(22.0, 12.0), (18.0, 12.0), (15.0, 21.0), (9.0, 3.0), (6.0, 12.0), (2.0, 12.0)]),
        Icon::External => {
            l(&[(15.0, 3.0), (21.0, 3.0), (21.0, 9.0)]);
            l(&[(10.0, 14.0), (21.0, 3.0)]);
            l(&[(18.0, 13.0), (18.0, 19.0), (16.0, 21.0), (5.0, 21.0), (3.0, 19.0), (3.0, 8.0), (5.0, 6.0), (11.0, 6.0)]);
        }
        Icon::Send => {
            pen.outline(&[(22.0, 2.0), (15.0, 22.0), (11.0, 13.0), (2.0, 9.0)], w, col);
            l(&[(22.0, 2.0), (11.0, 13.0)]);
        }
        Icon::Help => {
            ring(12.0, 12.0, 10.0);
            let mut q = cubic((9.1, 9.0), (9.4, 6.6), (14.9, 6.4), (14.9, 10.0), 12);
            q.extend(quad((14.9, 10.0), (14.9, 12.0), (12.0, 13.0), 6));
            l(&q);
            l(&[(12.0, 17.0), (12.0, 17.05)]);
        }
        Icon::User => {
            ring(12.0, 7.0, 4.0);
            let mut q = vec![(5.0, 21.0), (5.0, 19.0)];
            q.extend(quad((5.0, 19.0), (5.0, 15.0), (9.0, 15.0), 6));
            q.push((15.0, 15.0));
            q.extend(quad((15.0, 15.0), (19.0, 15.0), (19.0, 19.0), 6));
            q.push((19.0, 21.0));
            l(&q);
        }
        Icon::Refresh => {
            l(&arc(12.0, 12.0, 9.0, 180.0, 315.0, 20));
            l(&[(21.0, 3.0), (21.0, 8.0), (16.0, 8.0)]);
            l(&arc(12.0, 12.0, 9.0, 0.0, 135.0, 20));
            l(&[(3.0, 21.0), (3.0, 16.0), (8.0, 16.0)]);
        }
        Icon::Login => {
            l(&[(15.0, 3.0), (19.0, 3.0), (21.0, 5.0), (21.0, 19.0), (19.0, 21.0), (15.0, 21.0)]);
            l(&[(10.0, 17.0), (15.0, 12.0), (10.0, 7.0)]);
            l(&[(15.0, 12.0), (3.0, 12.0)]);
        }
        Icon::Clipboard => {
            pen.outline(&rrect_pts(8.0, 2.0, 8.0, 4.0, 1.0), w, col);
            l(&[(16.0, 4.0), (18.0, 4.0), (20.0, 6.0), (20.0, 20.0), (18.0, 22.0), (6.0, 22.0), (4.0, 20.0), (4.0, 6.0), (6.0, 4.0), (8.0, 4.0)]);
            l(&[(9.0, 14.0), (11.0, 16.0), (15.0, 12.0)]);
        }
    }
}

/// The app's sun-over-dunes logo in a rounded tile.
pub fn logo(p: &Painter, rect: Rect, radius: f32, t: f64) {
    let s = rect.width() / 100.0;
    let pen = Pen::new(p, Xf::scale_translate(s, rect.min.x, rect.min.y));
    // vertical gradient tile
    let mut m = Mesh::default();
    let pts = rrect_pts(0.0, 0.0, 100.0, 100.0, radius / s);
    let center = pen.xf.ap(50.0, 50.0);
    m.colored_vertex(center, lerp_col(rgb(0xfcf1e4), rgb(0xf6e2cc), 0.5));
    for (x, y) in &pts {
        m.colored_vertex(pen.xf.ap(*x, *y), lerp_col(rgb(0xfcf1e4), rgb(0xf6e2cc), y / 100.0));
    }
    let n = pts.len() as u32;
    for k in 0..n {
        m.add_triangle(0, 1 + k, 1 + (k + 1) % n);
    }
    p.add(Shape::mesh(m));

    // rays turn slowly
    let rot = Xf::rotate_about(50.0, 40.0, (t * 6.0) as f32 % 360.0);
    let rays = pen.with(rot);
    for k in 0..8 {
        let a = (k as f32 * 45.0).to_radians();
        rays.line(&[(50.0 + 21.0 * a.cos(), 40.0 + 21.0 * a.sin()), (50.0 + 26.0 * a.cos(), 40.0 + 26.0 * a.sin())], 4.2, rgb(0xf0a243));
    }
    pen.circle(50.0, 40.0, 13.0, Some(rgb(0xf3b356)), None);

    // dunes, clipped to the tile's rounded bottom
    let r = radius / s;
    let floor = |x: f32| -> f32 {
        let lx = (x - rect.min.x) / s;
        let dx = if lx < r { r - lx } else if lx > 100.0 - r { lx - (100.0 - r) } else { 0.0 };
        let dy = r - (r * r - dx * dx).max(0.0).sqrt();
        rect.min.y + (100.0 - dy) * s
    };
    let mut d1 = quad((0.0, 74.0), (26.0, 58.0), (52.0, 68.0), 20);
    d1.extend(quad((52.0, 68.0), (78.0, 78.0), (100.0, 62.0), 20));
    let mut d2 = quad((0.0, 86.0), (30.0, 74.0), (60.0, 82.0), 20);
    d2.extend(quad((60.0, 82.0), (90.0, 90.0), (100.0, 80.0), 20));
    for (d, c) in [(d1, rgb(0xefcfac)), (d2, rgb(0xe8bf95))] {
        let pts: Vec<Pos2> = d.iter().map(|(x, y)| pen.xf.ap(*x, *y)).collect();
        fill_under(p, &pts, floor, c);
    }
}

pub fn lerp_col(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

