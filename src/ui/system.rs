//! Sistem paneli: hangi uygulama ne kadar islemci ve RAM kullaniyor.
//! Olcum yalnizca bu panel acikken yapilir.

use super::{corner, mark, panel_glass, squeeze, Button, Confirm, Key, Spot, Surface, PAD};
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Proc, HISTORY};
use crate::text::Weight;

const W: f32 = 380.0;
const HEAD: f32 = 118.0;
const ROW: f32 = 36.0;
pub const ROWS: usize = 8;
const FOOT: f32 = 36.0;
const RED: Rgba = Rgba(255, 105, 115, 1.0);

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Cpu,
    Mem,
}

pub struct System {
    sort: Sort,
    mouse: Option<(f32, f32)>,
    hot: Option<usize>,
    /// Kapatma icin onay bekleyen program.
    confirm: Confirm<String>,
    shown: Vec<Proc>,
    /// En ustteki satir
    top: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Sort(usize),
    /// `shown` icindeki sira
    Close(usize),
}

pub fn mem_text(b: u64) -> String {
    let mb = b as f64 / 1048576.0;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1024.0).replace('.', ",")
    } else {
        format!("{:.0} MB", mb)
    }
}

impl System {
    pub fn new(ctx: &Ctx) -> Self {
        let mut s = Self {
            sort: Sort::Mem,
            mouse: None,
            hot: None,
            confirm: Confirm::new(),
            shown: Vec::new(),
            top: 0,
        };
        s.refresh(ctx);
        s
    }

    fn refresh(&mut self, ctx: &Ctx) {
        // Fare bir satirin ustundeyken siralama degismesin; yanlis programa basilmasin.
        if self.hot.is_some() || self.confirm.what().is_some() {
            for p in &mut self.shown {
                match ctx.state.sys.rows.iter().find(|r| r.key == p.key) {
                    Some(n) => *p = n.clone(),
                    None => {
                        p.cpu = 0.0;
                        p.mem = 0;
                        p.count = 0;
                    }
                }
            }
            if self.confirm.what().is_some_and(|k| !self.shown.iter().any(|p| &p.key == k && p.count > 0)) {
                self.confirm.clear();
            }
            return;
        }
        let mut v = ctx.state.sys.rows.clone();
        match self.sort {
            Sort::Cpu => v.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then(b.mem.cmp(&a.mem))),
            Sort::Mem => v.sort_by(|a, b| b.mem.cmp(&a.mem)),
        }
        self.shown = v;
        self.top = self.top.min(self.shown.len().saturating_sub(ROWS));
    }

    /// Gorunen satirlar: (`shown` icindeki sira, yeri)
    fn rows(&self) -> impl Iterator<Item = (usize, Rect)> + '_ {
        let r = self.panel();
        (self.top..self.shown.len().min(self.top + ROWS)).map(move |n| (n, Self::row(r, n - self.top)))
    }
    fn can_close(p: &Proc) -> bool {
        !p.system && p.count > 0
    }
    fn hit(&self, p: (f32, f32)) -> Option<Hit> {
        let r = self.panel();
        if let Some(n) = (0..2).find(|n| Self::card(r, *n).has(p)) {
            return Some(Hit::Sort(n));
        }
        self.rows().find(|(n, q)| Self::can_close(&self.shown[*n]) && self.button(*q, &self.shown[*n]).has(p)).map(|x| Hit::Close(x.0))
    }

    fn panel(&self) -> Rect {
        Rect::new(PAD, 6.0, W, HEAD + ROWS as f32 * ROW + FOOT)
    }
    fn card(r: Rect, n: usize) -> Rect {
        let w = (W - 36.0) / 2.0;
        Rect::new(r.x + 12.0 + n as f32 * (w + 12.0), r.y + 12.0, w, HEAD - 24.0)
    }
    fn row(r: Rect, n: usize) -> Rect {
        Rect::new(r.x + 8.0, r.y + HEAD + n as f32 * ROW, r.w - 16.0, ROW)
    }
    fn button(&self, q: Rect, p: &Proc) -> Rect {
        let w = if self.confirm.waits(&p.key) { if p.asked { 96.0 } else { 70.0 } } else { 26.0 };
        Rect::new(q.x + q.w - w - 6.0, q.cy() - 13.0, w, 26.0)
    }
}

impl Surface for System {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        let w = W + 2.0 * PAD;
        let h = 6.0 + HEAD + ROWS as f32 * ROW + FOOT + 24.0;
        corner(ctx, w, h)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        self.refresh(ctx);
        true
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        self.mouse = p;
        self.hot = p.and_then(|p| self.rows().find(|x| x.1.has(p)).map(|x| x.0));
        if p.is_none() {
            self.confirm.clear();
        }
        true
    }
    fn wheel(&mut self, ctx: &Ctx, _: (f32, f32), steps: i32) -> Option<Action> {
        self.top = self.top.saturating_add_signed(-steps as isize).min(self.shown.len().saturating_sub(ROWS));
        self.hover(ctx, self.mouse);
        None
    }
    fn shrink(&self, ctx: &Ctx) -> f32 {
        squeeze(ctx, self.bounds(ctx).h)
    }
    fn under(&self, _: &Ctx, p: (f32, f32)) -> u64 {
        // Satirlar kendiliginden yer degistirebilir; ayni yerdeki baska program sayilmaz.
        match self.hit(p) {
            Some(Hit::Close(n)) => mark(&self.shown[n].key),
            h => mark(&h),
        }
    }
    fn spots(&self, _: &Ctx) -> Vec<Spot> {
        let r = self.panel();
        let mut v: Vec<Spot> = (0..2).map(|n| Spot::button(Self::card(r, n))).collect();
        v.extend(self.rows().filter(|(n, _)| Self::can_close(&self.shown[*n])).map(|(n, q)| Spot::button(self.button(q, &self.shown[n]))));
        v
    }
    fn key(&mut self, _: &Ctx, k: Key) -> Option<Action> {
        (k == Key::Esc).then_some(Action::ClosePanel)
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if b != Button::Left {
            return None;
        }
        match self.hit(p) {
            Some(Hit::Close(n)) => {
                let key = self.shown[n].key.clone();
                return self.confirm.ask(key.clone()).then_some(Action::EndApp(key));
            }
            Some(Hit::Sort(n)) => {
                self.sort = [Sort::Cpu, Sort::Mem][n];
                (self.hot, self.top) = (None, 0);
                self.confirm.clear();
                self.refresh(ctx);
            }
            None => self.confirm.clear(),
        }
        None
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let r = self.panel();
        let s = &ctx.state.sys;
        let accent = ctx.cfg.accent;
        {
            c.glass(r, 22.0, &ctx.back, &panel_glass(ctx));
            let mem = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 } else { 0.0 };
            let cards = [
                (Icon::Cpu, "İşlemci", format!("%{:.0}", s.cpu), String::new(), &s.cpu_hist, Sort::Cpu),
                (Icon::Memory, "RAM", format!("%{:.0}", mem * 100.0),
                 format!("{} / {}", mem_text(s.mem_used), mem_text(s.mem_total)), &s.mem_hist, Sort::Mem),
            ];
            for (n, (icon, name, big, sub, hist, sort)) in cards.into_iter().enumerate() {
                let q = Self::card(r, n);
                let on = self.sort == sort;
                let over = self.mouse.is_some_and(|p| q.has(p));
                c.fill(q, 14.0, WHITE.a(if on { 0.13 } else if over { 0.10 } else { 0.06 }));
                chart(c, q, hist, accent.a(if on { 0.5 } else { 0.28 }));
                c.icon(icon, (q.x + 18.0, q.y + 17.0), 15.0, if on { accent } else { WHITE.a(0.8) });
                c.label(name, q.x + 31.0, q.y + 17.0, 12.5, Weight::SemiBold, WHITE.a(0.8));
                c.label(&big, q.x + 11.0, q.y + 41.0, 21.0, Weight::Bold, WHITE);
                if !sub.is_empty() {
                    let l = c.text.line_tabular(&sub, 10.5 * c.s, Weight::Medium);
                    c.draw(&l, q.x + q.w - l.width / c.s - 11.0, q.y + 43.0, WHITE.a(0.66));
                }
            }
            for (n, q) in self.rows() {
                let p = &self.shown[n];
                let hot = self.hot == Some(n);
                if hot {
                    c.fill(q, 11.0, WHITE.a(0.09));
                }
                let i = Rect::new(q.x + 8.0, q.cy() - 10.0, 20.0, 20.0);
                match &p.icon {
                    Some(m) => c.image(m.as_ref().as_ref(), i, 0.0),
                    None => c.icon(Icon::App, (i.cx(), i.cy()), 16.0, WHITE.a(0.55)),
                }
                let gone = p.count == 0;
                let ink = WHITE.a(if gone { 0.4 } else { 0.95 });
                let w = c.label_fit(&p.name, q.x + 37.0, q.cy(), 13.5, Weight::SemiBold, ink, 150.0);
                if p.count > 1 {
                    c.label(&format!("{}", p.count), q.x + 43.0 + w, q.cy() + 0.5, 11.0, Weight::SemiBold, WHITE.a(0.4));
                }
                let show = hot && !p.system && !gone || self.confirm.waits(&p.key);
                // Dugme cikinca sayilar sola kayar, ustune binmez.
                let edge = if show { self.button(q, p).x - 8.0 } else { q.x + q.w - 10.0 };
                if gone {
                    let l = c.text.line("kapandı", 12.0 * c.s, Weight::Medium);
                    c.draw(&l, q.x + q.w - 10.0 - l.width / c.s, q.cy(), ink);
                    continue;
                }
                let m = c.text.line_tabular(&mem_text(p.mem), 12.5 * c.s, Weight::SemiBold);
                let k = c.text.line_tabular(&format!("%{:.1}", p.cpu).replace('.', ","), 12.5 * c.s, Weight::SemiBold);
                let (a, b) = if self.sort == Sort::Mem { (0.95, 0.55) } else { (0.55, 0.95) };
                c.draw(&m, edge - m.width / c.s, q.cy(), WHITE.a(a));
                if !(show && self.confirm.waits(&p.key)) {
                    c.draw(&k, edge - 66.0 - k.width / c.s, q.cy(), WHITE.a(b));
                }
                if show {
                    let bq = self.button(q, p);
                    let over = self.mouse.is_some_and(|m| bq.has(m));
                    if self.confirm.waits(&p.key) {
                        c.fill(bq, 9.0, RED.a(if over { 0.95 } else { 0.75 }));
                        let t = if p.asked { "Zorla kapat" } else { "Kapat?" };
                        let l = c.text.line(t, 12.0 * c.s, Weight::Bold);
                        c.draw(&l, bq.cx() - l.width / c.s / 2.0, bq.cy(), WHITE);
                    } else {
                        c.fill(bq, 9.0, if over { RED.a(0.85) } else { WHITE.a(0.10) });
                        c.icon(Icon::Close, (bq.cx(), bq.cy()), 12.0, WHITE.a(0.9));
                    }
                }
            }
            let (all, h) = (self.shown.len() as f32, ROWS as f32 * ROW);
            if self.shown.len() > ROWS {
                let bar = (h * ROWS as f32 / all).max(28.0);
                let at = self.top as f32 / (all - ROWS as f32);
                c.fill(Rect::new(r.x + r.w - 6.0, r.y + HEAD + (h - bar) * at, 3.0, bar), 1.5, WHITE.a(0.24));
            }
            if self.shown.is_empty() {
                c.label("Ölçülüyor…", r.x + 20.0, r.y + HEAD + 24.0, 13.0, Weight::Medium, WHITE.a(0.6));
            }
            let y = r.y + r.h - FOOT / 2.0 - 1.0;
            let own = format!("Buğu: {}, %{:.1} işlemci", mem_text(s.own_mem), s.own_cpu).replace("%0.", "%0,");
            c.label(&own, r.x + 18.0, y, 11.5, Weight::SemiBold, accent.a(0.9));
        }
    }
}

/// Son bir dakikanin grafigi; kartin alt yarisini doldurur.
fn chart(c: &mut Canvas, q: Rect, hist: &[f32], col: Rgba) {
    let step = (q.w - 22.0) / HISTORY as f32;
    let skip = HISTORY.saturating_sub(hist.len());
    for (n, v) in hist.iter().enumerate() {
        let h = 2.0 + 22.0 * (v / 100.0).clamp(0.0, 1.0);
        let x = q.x + 11.0 + (skip + n) as f32 * step;
        c.fill(Rect::new(x, q.y + q.h - 9.0 - h, (step - 0.8).max(0.8), h), 0.8, col);
    }
}
