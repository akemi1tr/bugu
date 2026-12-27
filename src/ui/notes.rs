//! Not kutusu: yapilacaklar listesi. Basligindan suruklenir, tiklenir, kapatilir.

use super::{panel_glass, Button, Key, Surface, PAD, PILL, TOP};
use crate::anim::Spring;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::remind;
use crate::state::{Action, Ctx, Note, Notes};
use crate::text::{Line, Weight};

const W: f32 = 290.0;
const HEAD: f32 = 46.0;
const INPUT: f32 = 44.0;
const LINE: f32 = 18.0;
const SIZE: f32 = 13.5;
/// Saatli notun altindaki saat satiri
const WHEN: f32 = 16.0;
/// Liste en fazla bu kadar uzar, sonrasi tekerlekle kayar.
const LIST: f32 = 380.0;

pub struct NoteBox {
    data: Notes,
    pos: (f32, f32),
    mouse: Option<(f32, f32)>,
    grab: Option<(f32, f32)>,
    moved: bool,
    input: String,
    /// Duzenlenen satir; None = yeni not yaziliyor.
    edit: Option<usize>,
    focus: bool,
    scroll: usize,
    anim: Vec<Row>,
    /// Son cizimdeki satir yerleri; tiklama buna bakar.
    rows: Vec<(usize, Rect)>,
    height: Spring,
}

/// Bir satirin hareketleri.
struct Row {
    tick: Spring,
    /// Yeni satir soldan suzulerek belirir.
    rise: Spring,
    /// Silinen satirin yerine digerleri kayarak gelir. NaN = henuz yerlesmedi.
    y: Spring,
}

impl Row {
    fn new(done: bool, shown: bool) -> Self {
        let mut rise = Spring::new(shown as u8 as f32, 0.32, 0.12);
        rise.to(1.0);
        Self { tick: Spring::new(done as u8 as f32, 0.26, 0.3), rise, y: Spring::new(f32::NAN, 0.28, 0.1) }
    }
    fn place(&mut self, y: f32) {
        if self.y.x.is_nan() {
            self.y.jump(y);
        }
        self.y.to(y);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    Close,
    Pin,
    Clear,
    Head,
    Tick(usize),
    Delete(usize),
    Text(usize),
    Input,
}

impl NoteBox {
    pub fn new(ctx: &Ctx) -> Self {
        let data = ctx.state.notes.clone();
        let mut n = Self {
            pos: data.pos.unwrap_or((ctx.screen.0 - W - 14.0, TOP + PILL + 14.0)),
            anim: data.items.iter().map(|i| Row::new(i.done, true)).collect(),
            data,
            mouse: None,
            grab: None,
            moved: false,
            input: String::new(),
            edit: None,
            focus: false,
            scroll: 0,
            rows: Vec::new(),
            height: Spring::new(0.0, 0.3, 0.12),
        };
        n.clamp(ctx);
        n
    }

    /// Ekran kucultulse bile kutu ulasilamaz bir yerde kalmasin.
    fn clamp(&mut self, ctx: &Ctx) {
        self.pos.0 = self.pos.0.clamp(0.0, (ctx.screen.0 - W).max(0.0));
        self.pos.1 = self.pos.1.clamp(0.0, (ctx.screen.1 - HEAD).max(0.0));
    }

    fn panel(&self) -> Rect {
        Rect::new(PAD, PAD, W, self.height.x)
    }
    fn close_at(r: Rect) -> Rect {
        Rect::new(r.x + r.w - 38.0, r.y + 9.0, 28.0, 28.0)
    }
    fn pin_at(r: Rect) -> Rect {
        Rect::new(r.x + r.w - 68.0, r.y + 9.0, 28.0, 28.0)
    }
    fn clear_at(r: Rect) -> Rect {
        Rect::new(r.x + r.w - 98.0, r.y + 9.0, 28.0, 28.0)
    }
    fn input_at(r: Rect) -> Rect {
        Rect::new(r.x + 10.0, r.y + r.h - INPUT - 2.0, r.w - 20.0, INPUT - 8.0)
    }
    fn any_done(&self) -> bool {
        self.data.items.iter().any(|i| i.done)
    }

    fn hit(&self, p: (f32, f32)) -> Option<Hit> {
        let r = self.panel();
        if Self::close_at(r).has(p) {
            return Some(Hit::Close);
        }
        if Self::pin_at(r).has(p) {
            return Some(Hit::Pin);
        }
        if self.any_done() && Self::clear_at(r).has(p) {
            return Some(Hit::Clear);
        }
        if Self::input_at(r).has(p) {
            return Some(Hit::Input);
        }
        for (n, q) in &self.rows {
            if q.has(p) {
                return Some(if p.0 < q.x + 34.0 {
                    Hit::Tick(*n)
                } else if p.0 > q.x + q.w - 30.0 {
                    Hit::Delete(*n)
                } else {
                    Hit::Text(*n)
                });
            }
        }
        (r.has(p) && p.1 < r.y + HEAD).then_some(Hit::Head)
    }

    fn save(&self) -> Option<Action> {
        Some(Action::SaveNotes(self.data.clone()))
    }

    /// Yazilani listeye isler. Duzenlenen not bos birakilirsa silinir.
    fn commit(&mut self, ctx: &Ctx) -> bool {
        let t = std::mem::take(&mut self.input);
        let t = remind::fix_day(t.trim(), &ctx.state.clock);
        match self.edit.take() {
            Some(n) if n < self.data.items.len() => {
                if t.is_empty() {
                    self.remove(n);
                } else {
                    self.data.items[n].text = t;
                }
                true
            }
            None if !t.is_empty() => {
                self.data.items.push(Note { text: t, done: false });
                self.anim.push(Row::new(false, false));
                // Yeni eklenen her zaman gorunsun; cizim sirasinda sinira cekilir.
                self.scroll = usize::MAX;
                true
            }
            _ => false,
        }
    }

    fn remove(&mut self, n: usize) {
        self.data.items.remove(n);
        self.anim.remove(n);
    }
}

impl Surface for NoteBox {
    fn bounds(&self, _: &Ctx) -> Rect {
        Rect::new(self.pos.0 - PAD, self.pos.1 - PAD, W + 2.0 * PAD, HEAD + LIST + INPUT + 2.0 * PAD + 8.0)
    }
    fn floating(&self, _: &Ctx) -> Option<bool> {
        Some(self.data.on_top)
    }
    fn changed(&mut self, ctx: &Ctx) -> bool {
        // Hatirlatmadan "bitti" denmis olabilir; listeyi asil veriyle esitle.
        let new = &ctx.state.notes.items;
        if *new == self.data.items || self.edit.is_some() {
            return false;
        }
        if new.len() == self.data.items.len() {
            for (a, i) in self.anim.iter_mut().zip(new) {
                a.tick.to(i.done as u8 as f32);
            }
        } else {
            self.anim = new.iter().map(|i| Row::new(i.done, true)).collect();
        }
        self.data.items = new.clone();
        true
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        let mut m = false;
        let dt = dt * ctx.cfg.speed;
        for a in &mut self.anim {
            m |= a.tick.step(dt) | a.rise.step(dt);
            // Yerlesmemis satirda NaN var, hareket etmez.
            m |= !a.y.x.is_nan() && a.y.step(dt);
        }
        m | self.height.step(dt)
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        let old = self.mouse.and_then(|p| self.hit(p));
        self.mouse = p;
        old != p.and_then(|p| self.hit(p))
    }
    fn drag(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        match self.grab {
            None => {
                self.moved = false;
                // Baska yerden baslayan surukleme kutuyu oynatmasin.
                self.grab = Some(if self.hit(p) == Some(Hit::Head) { p } else { (f32::NAN, 0.0) });
            }
            Some(g) if g.0.is_nan() => {}
            Some(g) => {
                self.pos = (self.pos.0 + p.0 - g.0, self.pos.1 + p.1 - g.1);
                self.clamp(ctx);
                self.moved = true;
            }
        }
        None
    }
    fn moved(&mut self) -> bool {
        self.grab.is_some() && self.moved
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        self.grab = None;
        if std::mem::take(&mut self.moved) {
            self.data.pos = Some(self.pos);
            return self.save();
        }
        let h = self.hit(p);
        if b != Button::Left {
            return None;
        }
        // Yazarken baska bir yere tiklandi: yazilan kaybolmasin.
        let editing = self.edit;
        let wrote = h != Some(Hit::Input) && h != Some(Hit::Head) && editing.is_some() && self.commit(ctx);
        self.focus = true;
        // Bos birakilan not silindiyse siralar kaymistir; bu tiklamayi yok say.
        let n = self.data.items.len();
        match h {
            Some(Hit::Close) => return Some(Action::ToggleNotes),
            Some(Hit::Pin) => self.data.on_top = !self.data.on_top,
            Some(Hit::Clear) => {
                let keep: Vec<bool> = self.data.items.iter().map(|i| !i.done).collect();
                let mut k = keep.iter();
                self.data.items.retain(|_| *k.next().unwrap());
                let mut k = keep.iter();
                self.anim.retain(|_| *k.next().unwrap());
            }
            Some(Hit::Tick(i)) if i < n => {
                let d = !self.data.items[i].done;
                self.data.items[i].done = d;
                self.anim[i].tick.to(d as u8 as f32);
            }
            Some(Hit::Delete(i)) if i < n => self.remove(i),
            Some(Hit::Text(i)) if i < n => {
                self.input = self.data.items[i].text.clone();
                self.edit = Some(i);
                return if wrote { self.save() } else { None };
            }
            _ => return if wrote { self.save() } else { None },
        }
        self.save()
    }
    fn wheel(&mut self, _: &Ctx, _: (f32, f32), steps: i32) -> Option<Action> {
        self.scroll = if steps > 0 { self.scroll.saturating_sub(1) } else { self.scroll.saturating_add(1) };
        None
    }
    fn focus(&mut self, ctx: &Ctx, on: bool) -> Option<Action> {
        self.focus = on;
        // Baska pencereye gecince duzenleme kaydedilir; yeni not taslagi yerinde kalir.
        if !on && self.edit.is_some() && self.commit(ctx) {
            return self.save();
        }
        None
    }
    fn key(&mut self, ctx: &Ctx, k: Key) -> Option<Action> {
        match k {
            Key::Enter => return if self.commit(ctx) { self.save() } else { None },
            Key::Esc => {
                self.input.clear();
                self.edit = None;
            }
            Key::Back => drop(self.input.pop()),
            Key::Char(c) if !c.is_control() && self.input.chars().count() < 300 => self.input.push(c),
            _ => {}
        }
        None
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let accent = ctx.cfg.accent;
        let max = (W - 16.0 - 34.0 - 30.0) * c.s;
        let mut lines: Vec<Vec<Line>> = Vec::with_capacity(self.data.items.len());
        // Duzenlenirken saat satiri da yazilanla birlikte degisir.
        let when: Vec<Option<String>> = (self.data.items.iter().enumerate())
            .map(|(n, i)| remind::find(if self.edit == Some(n) { &self.input } else { &i.text }).map(remind::label))
            .collect();
        for (n, i) in self.data.items.iter().enumerate() {
            // Saat kendi satirinda durur; duzenlerken yazinin tamami gorunur.
            let short = if when[n].is_some() { remind::title(&i.text) } else { i.text.clone() };
            let t = if self.edit == Some(n) { &self.input } else { &short };
            lines.push(c.text.wrap(t, SIZE * c.s, Weight::Medium, max, 5));
        }
        let tall = |n: usize| lines[n].len() as f32 * LINE + 14.0 + if when[n].is_some() { WHEN } else { 0.0 };
        // Sondan geriye sayarak kaydirilabilecek en son satiri bul.
        let (mut last, mut sum) = (lines.len(), 0.0);
        while last > 0 && sum + tall(last - 1) <= LIST {
            last -= 1;
            sum += tall(last);
        }
        self.scroll = self.scroll.min(last);
        let mut used = 0.0;
        let mut shown = Vec::new();
        for n in self.scroll..lines.len() {
            if used + tall(n) > LIST {
                break;
            }
            shown.push((n, used));
            used += tall(n);
        }
        let body = if lines.is_empty() { 40.0 } else { used + 4.0 };
        let h = HEAD + body + INPUT;
        if self.height.x == 0.0 {
            self.height.jump(h);
        }
        self.height.to(h);
        for (n, a) in self.anim.iter_mut().enumerate() {
            match shown.iter().find(|s| s.0 == n) {
                Some((_, y)) => a.place(*y),
                None => a.y = Spring::new(f32::NAN, 0.28, 0.1),
            }
        }
        let r = self.panel();
        let hot = self.mouse.and_then(|p| self.hit(p));

        c.glass(r, 20.0, &ctx.back, &{
            let mut g = panel_glass(ctx);
            g.clear = ctx.cfg.clear * 0.6;
            g
        });
        c.icon(Icon::Notes, (r.x + 24.0, r.y + 23.0), 17.0, accent);
        let w = c.label("Yapılacaklar", r.x + 40.0, r.y + 23.0, 14.5, Weight::Bold, WHITE);
        let left = self.data.items.iter().filter(|i| !i.done).count();
        if left > 0 {
            c.label(&left.to_string(), r.x + 48.0 + w, r.y + 23.5, 12.5, Weight::SemiBold, WHITE.a(0.5));
        }
        let button = |c: &mut Canvas, q: Rect, i: Icon, h: Hit, col: Rgba| {
            if hot == Some(h) {
                c.fill(q, 9.0, WHITE.a(0.13));
            }
            c.icon(i, (q.cx(), q.cy()), 14.0, col);
        };
        button(c, Self::close_at(r), Icon::Close, Hit::Close, WHITE.a(0.8));
        let top = self.data.on_top;
        let (pi, pc) = if top { (Icon::Pin, accent) } else { (Icon::PinOff, WHITE.a(0.6)) };
        button(c, Self::pin_at(r), pi, Hit::Pin, pc);
        if self.any_done() {
            button(c, Self::clear_at(r), Icon::Trash, Hit::Clear, WHITE.a(0.6));
        }

        self.rows.clear();
        if lines.is_empty() {
            c.label("Liste boş. Aşağıya yaz, Enter'a bas.", r.x + 18.0, r.y + HEAD + 16.0, 12.5, Weight::Medium, WHITE.a(0.5));
        }
        for (n, y) in shown {
            let mut q = Rect::new(r.x + 8.0, r.y + HEAD + y, r.w - 16.0, tall(n));
            self.rows.push((n, q));
            let rise = self.anim[n].rise.x;
            q.y = r.y + HEAD + self.anim[n].y.x;
            q.x -= (1.0 - rise) * 18.0;
            // Kutu buyurken yeni satir yazma yerinin ustune tasmasin.
            let fade = rise.clamp(0.0, 1.0) * ((r.y + r.h - INPUT + 8.0 - q.y - q.h) / 8.0).clamp(0.0, 1.0);
            if fade < 0.02 {
                continue;
            }
            let (anim, rows, focus) = (&self.anim, &lines, self.focus);
            let edit = self.edit;
            c.with_alpha(fade, |c| {
                let over = matches!(hot, Some(Hit::Tick(m) | Hit::Text(m) | Hit::Delete(m)) if m == n);
                let editing = edit == Some(n);
                if over || editing {
                    c.fill(q, 11.0, WHITE.a(if editing { 0.13 } else { 0.07 }));
                }
                let t = anim[n].tick.x;
                let first = q.y + 7.0 + LINE / 2.0;
                let k = Rect::new(q.x + 9.0, first - 9.0, 18.0, 18.0);
                c.fill(k, 6.0, WHITE.a(if hot == Some(Hit::Tick(n)) { 0.34 } else { 0.22 }));
                c.fill(k.inset(1.5), 4.8, Rgba(26, 22, 38, 0.75));
                if t > 0.02 {
                    // Tik kutunun ortasindan buyuyerek gelir.
                    let s = 18.0 * t.clamp(0.0, 1.15);
                    c.fill(Rect::new(k.cx() - s / 2.0, k.cy() - s / 2.0, s, s), s / 3.0, accent);
                    c.icon(Icon::Check, (k.cx(), k.cy()), 12.0 * t.clamp(0.0, 1.2), Rgba(24, 18, 36, 1.0));
                }
                let ink = WHITE.a(0.95 - 0.5 * t.clamp(0.0, 1.0));
                for (m, l) in rows[n].iter().enumerate() {
                    let y = first + m as f32 * LINE;
                    c.draw(l, q.x + 36.0, y, ink);
                    let w = l.width / c.s * t.clamp(0.0, 1.0);
                    if w > 1.0 {
                        c.fill(Rect::new(q.x + 36.0, y, w, 1.3), 0.6, WHITE.a(0.55));
                    }
                }
                if editing && focus {
                    let l = rows[n].last().unwrap();
                    let y = first + (rows[n].len() - 1) as f32 * LINE;
                    c.fill(Rect::new(q.x + 37.5 + l.width / c.s, y - 8.0, 1.6, 16.0), 0.8, accent);
                }
                if let Some(w) = &when[n] {
                    let y = first + rows[n].len() as f32 * LINE - 1.0;
                    let k = 1.0 - 0.6 * t.clamp(0.0, 1.0);
                    c.icon(Icon::Alarm, (q.x + 42.0, y), 12.0, accent.a(k));
                    c.label(w, q.x + 52.0, y + 0.5, 11.5, Weight::SemiBold, accent.a(k));
                }
                if over {
                    let m = (q.x + q.w - 16.0, first);
                    c.icon(Icon::Close, m, 11.0, WHITE.a(if hot == Some(Hit::Delete(n)) { 0.95 } else { 0.4 }));
                }
            });
        }

        let q = Self::input_at(r);
        let typing = self.edit.is_none();
        c.fill(q, 12.0, WHITE.a(if typing && self.focus { 0.12 } else { 0.07 }));
        c.icon(Icon::Plus, (q.x + 17.0, q.cy()), 13.0, WHITE.a(0.6));
        let x = q.x + 32.0;
        if typing && !self.input.is_empty() {
            // Uzun yazarken hep son yazilan kisim gorunsun.
            let room = (q.w - 46.0) * c.s;
            let mut from = 0;
            let mut l = c.text.line(&self.input, SIZE * c.s, Weight::Medium);
            while l.width > room {
                from += self.input[from..].chars().next().map_or(1, |c| c.len_utf8());
                l = c.text.line(&self.input[from..], SIZE * c.s, Weight::Medium);
            }
            c.draw(&l, x, q.cy(), WHITE);
            if self.focus {
                c.fill(Rect::new(x + l.width / c.s + 1.5, q.cy() - 8.0, 1.6, 16.0), 0.8, accent);
            }
        } else {
            if typing && self.focus {
                c.fill(Rect::new(x, q.cy() - 8.0, 1.6, 16.0), 0.8, accent);
            }
            c.label("Yeni iş, örnek: 18:00 kargo", x + 5.0, q.cy(), 13.0, Weight::Medium, WHITE.a(0.45));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        let mut c = Ctx::empty((1920.0, 1080.0));
        c.state.notes.items = vec![Note { text: "bir".into(), done: false }, Note { text: "iki".into(), done: false }];
        c
    }
    fn write(n: &mut NoteBox, c: &Ctx, s: &str) {
        s.chars().for_each(|k| drop(n.key(c, Key::Char(k))));
    }

    #[test]
    fn ekle_tikle_duzenle_sil() {
        let c = ctx();
        let mut n = NoteBox::new(&c);
        write(&mut n, &c, "üç");
        assert!(matches!(n.key(&c, Key::Enter), Some(Action::SaveNotes(d)) if d.items.len() == 3 && d.items[2].text == "üç"));
        assert!(n.key(&c, Key::Enter).is_none(), "bos not eklenmemeli");
        n.height.jump(400.0);
        n.rows = vec![(0, Rect::new(30.0, 70.0, 260.0, 32.0)), (1, Rect::new(30.0, 102.0, 260.0, 32.0))];
        n.click(&c, (40.0, 80.0), Button::Left);
        assert!(n.data.items[0].done);
        // Yaziyi duzenleyip baska satiri tiklemek duzenlemeyi kaydeder.
        n.click(&c, (120.0, 110.0), Button::Left);
        write(&mut n, &c, "!");
        n.click(&c, (40.0, 80.0), Button::Left);
        assert_eq!(n.data.items[1].text, "iki!");
        assert!(!n.data.items[0].done);
        // Bosaltilan not silinir.
        n.click(&c, (120.0, 110.0), Button::Left);
        (0..9).for_each(|_| drop(n.key(&c, Key::Back)));
        n.key(&c, Key::Enter);
        assert_eq!(n.data.items.len(), 2);
        assert_eq!(n.anim.len(), 2);
    }

    #[test]
    fn surukleme_konumu_kaydeder_ve_ekranda_tutar() {
        let c = ctx();
        let mut n = NoteBox::new(&c);
        n.height.jump(300.0);
        let x = n.pos.0;
        n.drag(&c, (60.0, 30.0));
        n.drag(&c, (40.0, 50.0));
        assert_eq!(n.pos.0, x - 20.0);
        n.drag(&c, (-9000.0, -9000.0));
        assert_eq!(n.pos, (0.0, 0.0));
        assert!(matches!(n.click(&c, (0.0, 0.0), Button::Left), Some(Action::SaveNotes(d)) if d.pos == Some((0.0, 0.0))));
    }
}
