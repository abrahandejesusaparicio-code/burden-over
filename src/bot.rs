//! The little desk robot. Drawn in a 400×236 scene, animated from `BotState`.

use crate::draw::*;
use eframe::egui::{Align2, Painter, Rect, epaint::Shadow, pos2, vec2};
use std::f32::consts::PI;

const INK: u32 = 0x3e3028;
const SHELL: u32 = 0xf7f1e8;
const ORANGE: u32 = 0xff8a3d;

pub struct BotState<'a> {
    pub t: f64,
    /// 0 = working pose, 1 = leaning back celebrating (animated by the caller)
    pub lean: f32,
    /// screen progress bar 0..1 (animated)
    pub fill: f32,
    /// notepad checks 0..1 each (animated)
    pub checks: [f32; 3],
    pub typing: bool,
    /// 0..1 "working hard" intensity (animated by the caller): visor data rain + shake
    pub work: f32,
    pub looking: bool,
    /// 0..1 "where are they?" intensity while searching (animated): question marks + head tilt
    pub puzzled: f32,
    pub waving: bool,
    pub scanning_bar: bool,
    pub done_since: f64,
    pub sub: &'a str,
    pub pct: &'a str,
    pub planes: &'a [(f64, bool)],
}

pub const PLANE_SECS: f64 = 1.9;

fn osc(t: f64, period: f64) -> f32 {
    // 0 → 1 → 0 smoothly over `period`
    (0.5 - 0.5 * (t / period * std::f64::consts::TAU).cos()) as f32
}

pub fn paint(p: &Painter, rect: Rect, st: &BotState) {
    let s = (rect.width() / 400.0).min(rect.height() / 236.0);
    let ox = rect.center().x - 200.0 * s;
    let oy = rect.center().y - 118.0 * s;
    let base = Pen::new(p, Xf::scale_translate(s, ox, oy));
    let t = st.t;
    let lean = st.lean;

    base.glow(280.0, 96.0, 150.0, 110.0, rgba(0xffbf80, 0.5 + 0.2 * lean));

    // ------------------------------------------------ floating screen
    let fy = -3.0 * osc(t, 5.0);
    let panel = base.with(Xf::translate(0.0, fy));
    {
        let a = panel.xf.ap(214.0, 12.0);
        let b = panel.xf.ap(392.0, 106.0);
        let r = Rect::from_min_max(a, b);
        let sh = Shadow { offset: [0, (6.0 * s) as i8], blur: (16.0 * s) as u8, spread: 0, color: rgba(ORANGE, 0.32) };
        p.add(sh.as_shape(r, 13.0 * s));
    }
    panel.rrect(214.0, 12.0, 178.0, 94.0, 13.0, Some(rgb(0x2e241d)), Some((1.0, rgba(ORANGE, 0.5))));
    for (k, a) in [0.75, 0.5, 0.3].iter().enumerate() {
        panel.circle(226.0 + 7.0 * k as f32, 24.0, 2.0, Some(rgba(ORANGE, *a)), None);
    }
    panel.line(&[(250.0, 24.0), (298.0, 24.0)], 2.0, rgb(0x5a4637));
    {
        let a = panel.xf.ap(226.0, 38.0);
        icon(p, Icon::Clipboard, Rect::from_min_size(a, vec2(17.0 * s, 17.0 * s)), rgb(ORANGE), 2.2);
    }
    panel.text(248.0, 46.5, Align2::LEFT_CENTER, "Encuestas", 15.0, "inter-sb", rgb(0xf7ead8));
    panel.text(227.0, 71.0, Align2::LEFT_CENTER, st.sub, 10.5, "inter", rgb(0xcdb59b));
    panel.rrect(227.0, 84.0, 122.0, 7.0, 3.5, Some(rgb(0x4a3a2f)), None);
    if st.fill > 0.01 {
        panel.rrect(227.0, 84.0, (122.0 * st.fill).max(7.0), 7.0, 3.5, Some(rgb(0xff8a3a)), None);
    }
    if st.scanning_bar {
        let track = Rect::from_min_max(panel.xf.ap(227.0, 84.0), panel.xf.ap(349.0, 91.0));
        let cp = p.with_clip_rect(track);
        let clip = Pen::new(&cp, panel.xf);
        let k = ((t % 1.3) / 1.3) as f32;
        let k = 0.5 - 0.5 * (k * PI).cos();
        clip.rrect(193.0 + 156.0 * k, 84.0, 34.0, 7.0, 3.5, Some(rgb(0xffb36b)), None);
    }
    panel.text(381.0, 87.5, Align2::RIGHT_CENTER, st.pct, 10.5, "inter-m", rgb(0xf7ead8));
    {
        let ck = panel.faded(lean);
        ck.path(&arc(366.0, 48.0, 13.0, 0.0, 360.0, 40), 2.2, rgb(ORANGE));
        ck.line(&[(360.0, 48.0), (364.0, 52.0), (372.0, 44.0)], 2.2, rgb(ORANGE));
    }

    // ------------------------------------------------ chair + body (leans back when done)
    // working hard: a fast, uneven jitter that comes in bursts
    let work = st.work * (1.0 - lean);
    let burst = 0.55 + 0.45 * ((t * 1.7).sin() as f32).abs();
    let (jx, jy) = (
        work * burst * (0.9 * (t * 47.0).sin() as f32 + 0.5 * (t * 29.0).sin() as f32),
        work * burst * (0.7 * (t * 53.0).cos() as f32),
    );
    let bot = base.with(Xf::translate(jx, jy).of(Xf::rotate_about(110.0, 200.0, -7.0 * lean)));
    bot.rrect(50.0, 70.0, 60.0, 116.0, 19.0, Some(rgb(0x4a3c33)), None);
    bot.rrect(99.0, 80.0, 6.0, 98.0, 3.0, Some(rgba(0xe0782f, 0.85)), None);

    {
        let relax = bot.faded(lean);
        relax.limb(&[(98.0, 146.0), (68.0, 112.0), (90.0, 78.0)], rgb(INK), rgb(SHELL));
        relax.limb(&[(130.0, 146.0), (160.0, 114.0), (140.0, 78.0)], rgb(INK), rgb(SHELL));
        relax.circle(68.0, 112.0, 4.5, Some(rgb(INK)), None);
        relax.circle(160.0, 114.0, 4.5, Some(rgb(INK)), None);
    }

    bot.rrect(80.0, 126.0, 66.0, 76.0, 24.0, Some(rgb(SHELL)), Some((2.2, rgb(INK))));
    bot.line(&[(85.0, 176.0), (141.0, 176.0)], 2.0, rgba(INK, 0.45));
    bot.outline(&[(105.0, 146.0), (123.0, 146.0), (114.0, 158.0)], 4.5, rgba(ORANGE, 0.25));
    bot.outline(&[(105.0, 146.0), (123.0, 146.0), (114.0, 158.0)], 2.2, rgb(0xe8822f));
    bot.rrect(103.0, 118.0, 22.0, 12.0, 5.0, Some(rgb(INK)), None);

    let bob = 1.4 * osc(t, 3.6);
    let tilt = st.puzzled * 6.0 * ((t / 2.4 * std::f64::consts::TAU).sin() as f32);
    let head = bot.with(Xf::translate(0.0, bob * (1.0 - lean)).of(Xf::rotate_about(114.0, 120.0, -4.0 * lean + tilt)));
    head.rrect(66.0, 48.0, 98.0, 80.0, 38.0, Some(rgb(SHELL)), Some((2.2, rgb(INK))));
    head.path(&quad((94.0, 55.0), (116.0, 48.0), (138.0, 55.0), 12), 2.0, rgba(INK, 0.3));
    head.rrect(90.0, 64.0, 68.0, 50.0, 21.0, Some(rgb(0x2a211b)), None);
    // data streaming down the visor while it works
    if work > 0.01 {
        let (vx, vy, vw, vh, vr, m) = (90.0_f32, 64.0_f32, 68.0_f32, 50.0_f32, 21.0_f32, 2.5_f32);
        // vertical extent of the rounded visor at column x
        let span = |x: f32| {
            let d = if x < vx + vr { vx + vr - x } else if x > vx + vw - vr { x - (vx + vw - vr) } else { 0.0 };
            let dy = vr - (vr * vr - d.min(vr) * d.min(vr)).sqrt();
            (vy + dy + m, vy + vh - dy - m)
        };
        let mut col = 0;
        let mut x = vx + 7.0;
        while x < vx + vw - 6.0 {
            let (top, bot_y) = span(x);
            let hash = |n: u32| ((n.wrapping_mul(2654435761) >> 8) % 1000) as f32 / 1000.0;
            for drop in 0..2 {
                let seed = col * 7 + drop * 131;
                let speed = 26.0 + 30.0 * hash(seed + 1);
                let len = 6.0 + 9.0 * hash(seed + 2);
                let travel = bot_y - top + len;
                let head_y = top - len + ((t as f32 * speed + travel * (hash(seed + 3) + 0.5 * drop as f32)) % travel);
                let segs = 4;
                for k in 0..segs {
                    let y0 = (head_y - len + len * k as f32 / segs as f32).max(top);
                    let y1 = (head_y - len + len * (k + 1) as f32 / segs as f32).min(bot_y);
                    if y1 > y0 {
                        let a = work * 0.55 * (k + 1) as f32 / segs as f32;
                        head.line(&[(x, y0), (x, y1)], 1.5, rgba(ORANGE, a));
                    }
                }
                if (top..bot_y).contains(&head_y) {
                    head.circle(x, head_y, 1.3, Some(rgba(0xffc48c, 0.85 * work)), None);
                }
            }
            col += 1;
            x += 5.2;
        }
    }
    head.path(&quad((98.0, 74.0), (103.0, 69.0), (111.0, 69.0), 8), 3.0, rgba(0xffffff, 0.16));

    // eyes: blink + look around while searching
    {
        let eyes = head.faded(1.0 - lean);
        let ph = (t % 5.2) / 5.2;
        let blink = if (0.93..0.98).contains(&ph) { 1.0 - 0.88 * (1.0 - ((ph - 0.955).abs() / 0.025) as f32).max(0.0) } else { 1.0 };
        let look = if st.looking { 4.5 * ((t / 2.4 * std::f64::consts::TAU).sin() as f32) } else if st.waving { 2.0 } else { 0.0 };
        for x in [107.0, 131.0] {
            let e = eyes.with(Xf::translate(look, 0.0).of(Xf::scale_about(x + 4.0, 87.0, 1.0, blink)));
            e.rrect(x - 2.5, 77.5, 13.0, 19.0, 6.5, Some(rgba(ORANGE, 0.22)), None);
            e.rrect(x, 80.0, 8.0, 14.0, 4.0, Some(rgb(ORANGE)), None);
        }
    }
    {
        let happy = head.faded(lean);
        for x in [104.0, 128.0] {
            happy.path(&quad((x, 92.0), (x + 7.0, 82.0), (x + 14.0, 92.0), 12), 6.0, rgba(ORANGE, 0.22));
            happy.line(&quad((x, 92.0), (x + 7.0, 82.0), (x + 14.0, 92.0), 12), 3.2, rgb(ORANGE));
            happy.line(&[(x + 3.0, 101.0), (x + 1.0, 104.0)], 1.5, rgba(ORANGE, 0.8));
            happy.line(&[(x + 7.0, 101.0), (x + 5.0, 104.0)], 1.5, rgba(ORANGE, 0.8));
        }
    }
    let mut band = quad((70.0, 84.0), (72.0, 38.0), (116.0, 38.0), 16);
    band.extend(quad((116.0, 38.0), (156.0, 38.0), (162.0, 70.0), 16));
    head.line(&band, 7.0, rgb(INK));
    // a sweat drop now and then
    if work > 0.01 {
        let k = ((t % 3.4) / 1.3) as f32;
        if k < 1.0 {
            let y = 56.0 + 18.0 * k * k;
            let a = work * (1.0 - k).min(k * 6.0).min(1.0);
            let d = head.faded(a);
            d.shape(&[(83.0, y - 6.0), (86.0, y - 1.0), (86.4, y + 1.5), (85.0, y + 3.4), (83.0, y + 4.0), (81.0, y + 3.4), (79.6, y + 1.5), (80.0, y - 1.0)], Some(rgb(0x9fd0f0)), Some((1.2, rgb(INK))));
        }
    }
    head.circle(72.0, 92.0, 16.0, Some(rgb(INK)), None);
    head.circle(72.0, 92.0, 8.5, None, Some((5.0, rgba(ORANGE, 0.25))));
    head.circle(72.0, 92.0, 8.5, None, Some((3.0, rgb(ORANGE))));

    // waving hello (login screen)
    if st.waving {
        let w = 14.0 * ((t / 1.1 * std::f64::consts::TAU).sin() as f32);
        let fore = bot.with(Xf::rotate_about(160.0, 112.0, w));
        bot.limb(&[(130.0, 146.0), (160.0, 112.0)], rgb(INK), rgb(SHELL));
        fore.limb(&[(160.0, 112.0), (170.0, 74.0)], rgb(INK), rgb(SHELL));
        fore.circle(170.0, 72.0, 7.5, Some(rgb(INK)), None);
        bot.circle(160.0, 112.0, 4.5, Some(rgb(INK)), None);
    }

    // ------------------------------------------------ desk
    base.rrect(12.0, 190.0, 384.0, 13.0, 5.0, Some(rgb(0x8b6a52)), None);
    base.rrect(12.0, 190.0, 384.0, 3.0, 1.5, Some(rgb(0xa98569)), None);
    base.rrect(20.0, 203.0, 368.0, 10.0, 3.0, Some(rgb(0x6f533f)), None);
    base.ellipse(200.0, 226.0, 190.0, 6.0, Some(rgba(INK, 0.08)), None);
    base.rrect(166.0, 185.0, 128.0, 6.0, 2.0, Some(rgb(INK)), None);

    // typing arms
    {
        let arms = base.faded(1.0 - lean).with(Xf::translate(jx * 0.6, jy * 0.6));
        let tp = 0.52 - 0.2 * work as f64;
        let k2 = if st.typing { osc(t + 0.13, tp) } else { 0.0 };
        let a2 = arms.with(Xf::translate(0.0, -1.5 * k2).of(Xf::rotate_about(102.0, 152.0, -3.0 * k2)));
        a2.limb(&[(102.0, 152.0), (124.0, 180.0), (166.0, 184.0)], rgb(INK), rgb(0xece4d8));
        a2.circle(168.0, 183.0, 6.5, Some(rgb(INK)), None);
        if !st.waving {
            let k1 = if st.typing { osc(t, tp) } else { 0.0 };
            let a1 = arms.with(Xf::translate(0.0, -1.5 * k1).of(Xf::rotate_about(130.0, 150.0, -3.0 * k1)));
            a1.limb(&[(130.0, 150.0), (152.0, 176.0), (186.0, 180.0)], rgb(INK), rgb(SHELL));
            a1.circle(188.0, 179.0, 6.5, Some(rgb(INK)), None);
        }
    }

    // laptop lid (back faces us)
    let lid = [(212.0, 187.0), (231.0, 120.0), (233.0, 117.0), (236.0, 116.0), (295.0, 116.0), (298.0, 118.0), (298.5, 120.0), (288.0, 187.0)];
    base.shape(&lid, Some(rgb(0x2f2620)), Some((1.5, rgb(0x55402f))));
    base.outline(&[(262.0, 141.0), (270.0, 156.0), (254.0, 156.0)], 4.5, rgba(ORANGE, 0.25));
    base.outline(&[(262.0, 141.0), (270.0, 156.0), (254.0, 156.0)], 2.0, rgb(ORANGE));

    // books + plant
    base.rrect(16.0, 176.0, 56.0, 14.0, 3.0, Some(rgb(INK)), None);
    base.line(&[(20.0, 181.0), (64.0, 181.0)], 1.5, rgba(0xf1e6d6, 0.5));
    base.rrect(21.0, 163.0, 48.0, 13.0, 3.0, Some(rgb(0x57463b)), None);
    base.rrect(57.0, 176.0, 5.0, 19.0, 1.0, Some(rgb(0xe8822f)), None);
    let leaves = base.with(Xf::rotate_about(46.0, 148.0, 3.0 * osc(t, 6.0)));
    for (cx, cy, rx, ry, ang, col) in [
        (39.0, 137.0, 5.5, 13.0, -32.0, 0x93a862),
        (56.0, 138.0, 5.0, 12.0, 52.0, 0xa5b874),
        (49.0, 132.0, 4.5, 15.5, 14.0, 0x7f9654),
    ] {
        leaves.with(Xf::rotate_about(cx, cy, ang)).ellipse(cx, cy, rx, ry, Some(rgb(col)), None);
    }
    base.fill(&[(34.0, 163.0), (37.0, 148.0), (55.0, 148.0), (58.0, 163.0)], rgb(0xb06f4c));

    // notepad with checks that fill in with progress
    let pad = base.with(Xf::rotate_about(322.0, 160.0, -6.0));
    pad.rrect(302.0, 132.0, 40.0, 57.0, 3.0, Some(rgb(0xfbf6ee)), Some((1.5, rgb(INK))));
    for k in 0..4 {
        pad.circle(310.0 + 8.0 * k as f32, 132.0, 2.4, Some(rgb(0xfbf6ee)), Some((1.4, rgb(INK))));
    }
    for k in 0..3 {
        let y = 143.0 + 14.0 * k as f32;
        pad.rrect(307.0, y, 8.0, 8.0, 1.5, None, Some((1.3, rgb(INK))));
        pad.line(&[(320.0, y + 4.0), (if k == 2 { 333.0 } else { 337.0 }, y + 4.0)], 2.0, rgb(0xd4c4b0));
        let c = st.checks[k];
        if c > 0.01 {
            let pts = [(308.0, y + 3.5), (310.5, y + 6.1), (316.0, y + 0.1)];
            pad.line(&partial(&pts, c), 2.0, rgb(0xe8822f));
        }
    }

    // mug + steam
    for (x, delay) in [(361.0, 0.0), (370.0, 1.5)] {
        let k = (((t + delay) % 3.0) / 3.0) as f32;
        let a = if k < 0.35 { k / 0.35 * 0.75 } else { 0.75 * (1.0 - (k - 0.35) / 0.65) };
        let dy = 4.0 - 13.0 * k;
        let mut sp = quad((x, 158.0 + dy), (x - 4.0, 152.0 + dy), (x, 146.0 + dy), 8);
        sp.extend(quad((x, 146.0 + dy), (x + 4.0, 140.0 + dy), (x, 134.0 + dy), 8));
        base.path(&sp, 2.2, rgba(0xb7a593, a));
    }
    let mut handle = quad((377.0, 171.0), (386.0, 171.0), (386.0, 178.0), 8);
    handle.extend(quad((386.0, 178.0), (386.0, 185.0), (377.0, 185.0), 8));
    base.line(&handle, 4.0, rgb(INK));
    base.rrect(352.0, 164.0, 26.0, 27.0, 4.0, Some(rgb(INK)), None);
    base.outline(&[(365.0, 172.0), (370.0, 181.0), (360.0, 181.0)], 1.6, rgb(ORANGE));

    // celebration sparks
    if lean > 0.01 {
        let pop = ease_back(((t - st.done_since) / 0.6) as f32);
        let pulse = 1.0 - 0.45 * osc(t, 2.2);
        let sp = base.faded(lean * pulse).with(Xf::scale_about(168.0, 46.0, pop, pop));
        for seg in [[(168.0, 40.0), (175.0, 28.0)], [(178.0, 56.0), (191.0, 51.0)], [(160.0, 30.0), (161.0, 17.0)]] {
            sp.line(&seg, 8.0, rgba(ORANGE, 0.2));
            sp.line(&seg, 4.5, rgb(ORANGE));
        }
    }

    // question marks popping up while it searches
    if st.puzzled > 0.01 {
        let marks = [(150.0, 30.0, 12.0, 1.0), (174.0, 16.0, -10.0, 0.8), (128.0, 12.0, 8.0, 0.7)];
        for (k, (x, y, rot, size)) in marks.into_iter().enumerate() {
            let period = 2.6;
            let ph = (((t + 0.85 * k as f64) % period) / period) as f32;
            if ph > 0.8 {
                continue;
            }
            let u = ph / 0.8;
            let pop = ease_back((u / 0.22).min(1.0));
            let a = st.puzzled * (1.0 - ((u - 0.65) / 0.35).max(0.0));
            let sway = 4.0 * (u * PI * 1.5).sin();
            let sc = size * pop * 1.5;
            let q = base.faded(a).with(
                Xf::translate(x + sway, y - 12.0 * u)
                    .of(Xf::rotate_about(0.0, 0.0, rot))
                    .of(Xf::scale_about(0.0, 0.0, sc, sc)),
            );
            let mut hook = cubic((-4.0, -5.0), (-4.0, -10.5), (4.5, -10.5), (4.5, -5.0), 14);
            hook.extend(cubic((4.5, -5.0), (4.5, -2.0), (0.0, -2.0), (0.0, 1.5), 10));
            hook.push((0.0, 2.5));
            q.line(&hook, 4.6, rgba(ORANGE, 0.22));
            q.line(&hook, 2.4, rgb(ORANGE));
            q.circle(0.0, 6.8, 1.6, Some(rgb(ORANGE)), None);
        }
    }

    // paper planes, one per sent survey
    for &(start, v2) in st.planes {
        let k = ((t - start) / PLANE_SECS) as f32;
        if !(0.0..1.0).contains(&k) {
            continue;
        }
        let k = 1.0 - (1.0 - k).powf(1.5);
        let keys: [(f32, f32, f32, f32, f32, f32); 4] = if v2 {
            [(0.0, 258.0, 116.0, -10.0, 0.3, 0.0), (0.12, 262.0, 96.0, -40.0, 1.0, 1.0), (0.55, 300.0, 10.0, -55.0, 0.9, 1.0), (1.0, 370.0, -30.0, -35.0, 0.7, 0.0)]
        } else {
            [(0.0, 258.0, 116.0, -10.0, 0.3, 0.0), (0.12, 266.0, 100.0, -22.0, 1.0, 1.0), (0.55, 330.0, 30.0, -30.0, 0.9, 1.0), (1.0, 430.0, -10.0, -18.0, 0.7, 0.0)]
        };
        let mut f = keys[0];
        for w in keys.windows(2) {
            if k >= w[0].0 && k <= w[1].0 {
                let u = (k - w[0].0) / (w[1].0 - w[0].0);
                let l = |a: f32, b: f32| a + (b - a) * u;
                f = (k, l(w[0].1, w[1].1), l(w[0].2, w[1].2), l(w[0].3, w[1].3), l(w[0].4, w[1].4), l(w[0].5, w[1].5));
            }
        }
        let (_, x, y, rot, sc, op) = f;
        let pl = base.faded(op).with(Xf::translate(x, y).of(Xf::rotate_about(0.0, 0.0, rot)).of(Xf::scale_about(0.0, 0.0, sc, sc)));
        pl.fill(&[(0.0, 0.0), (22.0, 8.0), (5.0, 8.0)], rgb(0xfffaf3));
        pl.fill(&[(5.0, 8.0), (22.0, 8.0), (0.0, 16.0)], rgb(0xf3ebe0));
        pl.outline(&[(0.0, 0.0), (22.0, 8.0), (0.0, 16.0), (5.0, 8.0)], 1.3, rgb(INK));
        pl.path(&[(5.0, 8.0), (22.0, 8.0)], 1.0, rgb(INK));
    }
    let _ = pos2;
}

/// The first `frac` of a polyline, by length.
fn partial(pts: &[(f32, f32)], frac: f32) -> Vec<(f32, f32)> {
    let lens: Vec<f32> = pts.windows(2).map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt()).collect();
    let total: f32 = lens.iter().sum();
    let mut left = total * frac.clamp(0.0, 1.0);
    let mut out = vec![pts[0]];
    for (k, l) in lens.iter().enumerate() {
        if left >= *l {
            out.push(pts[k + 1]);
            left -= l;
        } else {
            let u = left / l;
            out.push((pts[k].0 + (pts[k + 1].0 - pts[k].0) * u, pts[k].1 + (pts[k + 1].1 - pts[k].1) * u));
            break;
        }
    }
    out
}
