//! Not kutusu: yapilacaklar listesi. Basligindan suruklenir, tiklenir, kapatilir.

use super::field::{hint, Field, Ink, Typed};
use super::{mark, panel_glass, Button, Edit, Key, Surface, PAD, PILL, TOP};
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
/// Bir notun en uzun hali (harf)
const LONG: usize = 300;
/// Liste en fazla bu kadar uzar, sonrasi tekerlekle kayar.
const LIST: f32 = 380.0;

pub struct NoteBox {
    data: Notes,
    pos: (f32, f32),
    mouse: Option<(f32, f32)>,
    /// Basligindan tutuldu: tutulan nokta ve o zamandan beri oynadi mi
    grab: Option<((f32, f32), bool)>,
    /// Siralamak icin tutulan not
    lift: Option<Lift>,
    /// Yazida fareyle seciliyor
    picking: bool,
    /// Yeni not
    draft: Field,
    /// Duzenlenen satir; None = yeni not yaziliyor.
    edit: Option<(usize, Field)>,
    /// Silmeden onceki liste; geri alinabilsin.
    undo: Option<Vec<Note>>,
    focus: bool,
    scroll: usize,
    anim: Vec<Row>,
    /// Son cizimdeki satir yerleri; tiklama buna bakar.
    rows: Vec<(usize, Rect)>,
    height: Spring,
}

struct Lift {
    n: usize,
    /// Basilan nokta ve satirin neresinden tutuldugu
    from: (f32, f32),
    grip: f32,
    /// Satirin ustu (liste basindan)
    y: f32,
    on: bool,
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
    Undo,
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
            draft: Field::with(LONG, &data.draft),
            data,
            mouse: None,
            grab: None,
            lift: None,
            picking: false,
            edit: None,
            undo: None,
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
    fn undo_at(&self, r: Rect) -> Rect {
        if self.any_done() { Rect { x: r.x + r.w - 128.0, ..Self::clear_at(r) } } else { Self::clear_at(r) }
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
        if self.undo.is_some() && self.undo_at(r).has(p) {
            return Some(Hit::Undo);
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
        let fix = |t: &str| remind::fix_day(t.trim(), &ctx.state.clock);
        if let Some((n, f)) = self.edit.take() {
            let t = fix(f.text());
            match self.data.items.get_mut(n) {
                Some(_) if t.is_empty() => self.remove(n),
                Some(i) if i.text != t => i.text = t,
                _ => return false,
            }
            return true;
        }
        let t = fix(&self.draft.take());
        self.data.draft.clear();
        if t.is_empty() {
            return false;
        }
        self.data.items.push(Note { text: t, done: false });
        self.anim.push(Row::new(false, false));
        // Yeni eklenen her zaman gorunsun; cizim sirasinda sinira cekilir.
        self.scroll = usize::MAX;
        true
    }

    /// Su an yazilan alan
    fn field(&mut self) -> &mut Field {
        match &mut self.edit {
            Some((_, f)) => f,
            None => &mut self.draft,
        }
    }

    /// Bu yer su an yazilan alan mi?
    fn writing(&self, h: Option<Hit>) -> bool {
        match (&self.edit, h) {
            (Some((n, _)), Some(Hit::Text(m))) => *n == m,
            (None, Some(Hit::Input)) => true,
            _ => false,
        }
    }

    /// Tutulan notu farenin yanina getirir; komsusunu yarisina kadar gecince yer degistirirler.
    fn slide(&mut self, p: (f32, f32)) {
        let Some(l) = self.lift.as_mut() else { return };
        let (Some(first), Some(end)) = (self.rows.first().copied(), self.rows.last().copied()) else { return };
        let Some(at) = self.rows.iter().position(|r| r.0 == l.n) else { return };
        let top = first.1.y;
        let mut tall: Vec<f32> = self.rows.iter().map(|r| r.1.h).collect();
        let h = tall.remove(at);
        let y = (p.1 - l.grip).clamp(top, end.1.y + end.1.h - h);
        l.y = y - top;
        let (mut to, mut sum) = (0, top);
        for t in &tall {
            if y + h / 2.0 > sum + (t + h) / 2.0 {
                to += 1;
            }
            sum += t;
        }
        if to == at {
            return;
        }
        tall.insert(to, h);
        let (from, to) = (l.n, first.0 + to);
        l.n = to;
        let (i, a) = (self.data.items.remove(from), self.anim.remove(from));
        self.data.items.insert(to, i);
        self.anim.insert(to, a);
        let mut y = top;
        for (r, h) in self.rows.iter_mut().zip(tall) {
            (r.1.y, r.1.h) = (y, h);
            y += h;
        }
    }

    fn remember(&mut self) {
        self.undo = Some(self.data.items.clone());
    }

    fn bring_back(&mut self) -> Option<Action> {
        self.data.items = self.undo.take()?;
        self.anim = self.data.items.iter().map(|i| Row::new(i.done, true)).collect();
        self.edit = None;
        self.save()
    }

    fn remove(&mut self, n: usize) {
        self.remember();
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
        // Takvimden bir gune not yazilmak istendi.
        let draft = &ctx.state.notes.draft;
        if *draft != self.data.draft && self.draft.is_empty() {
            self.draft = Field::with(LONG, draft);
            (self.edit, self.data.draft) = (None, draft.clone());
        }
        if *new == self.data.items || self.edit.is_some() || self.lift.as_ref().is_some_and(|l| l.on) {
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
    fn under(&self, _: &Ctx, p: (f32, f32)) -> u64 {
        mark(&self.hit(p))
    }
    fn press(&mut self, _: &Ctx, p: (f32, f32)) -> Option<Action> {
        let h = self.hit(p);
        self.grab = (h == Some(Hit::Head)).then_some((p, false));
        self.picking = self.writing(h) && self.focus;
        self.lift = match h {
            Some(Hit::Text(n) | Hit::Tick(n)) if !self.writing(h) && self.data.items.len() > 1 => {
                let y = self.rows.iter().find(|r| r.0 == n).map_or(p.1, |r| r.1.y);
                Some(Lift { n, from: p, grip: p.1 - y, y: 0.0, on: false })
            }
            _ => None,
        };
        if self.picking {
            self.field().point(p, false);
        }
        None
    }
    fn drag(&mut self, ctx: &Ctx, p: (f32, f32)) -> Option<Action> {
        if self.picking {
            self.field().point(p, true);
        }
        if self.lift.as_ref().is_some_and(|l| !l.on && (p.0 - l.from.0).hypot(p.1 - l.from.1) > 5.0) {
            let n = self.data.items.len();
            // Yazilan not varsa once o kaydedilir; bos birakilip silindiyse siralar kaymistir.
            if self.edit.is_some() && self.commit(ctx) && self.data.items.len() != n {
                self.lift = None;
                return self.save();
            }
            self.lift = self.lift.take().map(|l| Lift { on: true, ..l });
        }
        if self.lift.as_ref().is_some_and(|l| l.on) {
            self.slide(p);
        }
        if let Some((g, moved)) = &mut self.grab {
            // Titreyen el kutuyu oynatmasin.
            *moved |= (p.0 - g.0).hypot(p.1 - g.1) > 3.0;
            if *moved {
                self.pos = (self.pos.0 + p.0 - g.0, self.pos.1 + p.1 - g.1);
                self.clamp(ctx);
            }
        }
        None
    }
    fn moved(&mut self) -> bool {
        self.picking || self.grab.is_some_and(|g| g.1) || self.lift.as_ref().is_some_and(|l| l.on)
    }
    fn cancel(&mut self, ctx: &Ctx) {
        self.picking = false;
        if self.lift.take().is_some_and(|l| l.on) {
            // Yarim kalan siralama geri alinir.
            self.changed(ctx);
        }
        if self.grab.take().is_some_and(|g| g.1) {
            self.data.pos = Some(self.pos);
        }
    }
    fn click(&mut self, ctx: &Ctx, p: (f32, f32), b: Button) -> Option<Action> {
        if std::mem::take(&mut self.picking) {
            return None;
        }
        if self.lift.take().is_some_and(|l| l.on) {
            return self.save();
        }
        if self.grab.take().is_some_and(|g| g.1) {
            self.data.pos = Some(self.pos);
            return self.save();
        }
        let h = self.hit(p);
        if b != Button::Left {
            return None;
        }
        // Kapanirken yazilanlari `focus` kaydeder.
        if h == Some(Hit::Close) {
            return Some(Action::ToggleNotes);
        }
        let n = self.data.items.len();
        // Yazarken baska bir yere tiklandi: yazilan kaybolmasin.
        let wrote = h != Some(Hit::Head) && !self.writing(h) && self.edit.is_some() && self.commit(ctx);
        self.focus = true;
        // Bos birakilan not silindi, siralar kaydi: bu tiklama yanlis nota denk gelirdi.
        if self.data.items.len() != n {
            return self.save();
        }
        match h {
            Some(Hit::Undo) => return self.bring_back(),
            Some(Hit::Pin) => self.data.on_top = !self.data.on_top,
            Some(Hit::Clear) => {
                self.remember();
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
                if !self.writing(h) {
                    let mut f = Field::with(LONG, &self.data.items[i].text);
                    f.point(p, false);
                    self.edit = Some((i, f));
                }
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
        if on {
            return None;
        }
        let wrote = self.edit.is_some() && self.commit(ctx);
        let new = self.data.draft != self.draft.text();
        self.data.draft = self.draft.text().into();
        if wrote || new { self.save() } else { None }
    }
    fn key(&mut self, ctx: &Ctx, k: Key) -> Option<Action> {
        match k {
            Key::Enter => return if self.commit(ctx) { self.save() } else { None },
            Key::Esc => {
                if self.edit.take().is_none() {
                    self.draft.clear();
                }
            }
            Key::Edit(Edit::Undo) => return self.bring_back(),
            k => {
                if let Some(Typed::Copy(t, _)) = self.field().key(k) {
                    return Some(Action::Clip(t));
                }
            }
        }
        None
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        let accent = ctx.cfg.accent;
        let max = (W - 16.0 - 34.0 - 30.0) * c.s;
        let mut lines: Vec<Vec<Line>> = Vec::with_capacity(self.data.items.len());
        let editing = self.edit.as_ref().map(|e| e.0);
        // Duzenlenen notun tamami gorunur.
        let parts = self.edit.as_ref().map(|(_, f)| c.text.breaks(f.text(), SIZE * c.s, Weight::Medium, max)).unwrap_or_default();
        // Duzenlenirken saat satiri da yazilanla birlikte degisir.
        let when: Vec<Option<String>> = (self.data.items.iter().enumerate())
            .map(|(n, i)| {
                let t = self.edit.as_ref().filter(|e| e.0 == n).map_or(i.text.as_str(), |e| e.1.text());
                remind::find(t).map(remind::label)
            })
            .collect();
        for (n, i) in self.data.items.iter().enumerate() {
            // Saat kendi satirinda durur; duzenlerken yazinin tamami gorunur.
            let short = if when[n].is_some() { remind::title(&i.text) } else { i.text.clone() };
            lines.push(if editing == Some(n) { Vec::new() } else { c.own(|c| c.text.wrap(&short, SIZE * c.s, Weight::Medium, max, 5)) });
        }
        let count = |n: usize| if editing == Some(n) { parts.len() } else { lines[n].len() };
        let tall = |n: usize| count(n) as f32 * LINE + 14.0 + if when[n].is_some() { WHEN } else { 0.0 };
        // Sondan geriye sayarak kaydirilabilecek en son satiri bul.
        let (mut last, mut sum) = (lines.len(), 0.0);
        while last > 0 && sum + tall(last - 1) <= LIST {
            last -= 1;
            sum += tall(last);
        }
        self.scroll = self.scroll.min(last);
        let mut used = 0.0;
        let lift = self.lift.as_ref().filter(|l| l.on).map(|l| (l.n, l.y));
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
                Some(_) if lift.is_some_and(|l| l.0 == n) => a.y.jump(lift.unwrap().1),
                Some((_, y)) => a.place(*y),
                None => a.y = Spring::new(f32::NAN, 0.28, 0.1),
            }
        }
        let r = self.panel();
        let hot = self.mouse.and_then(|p| self.hit(p));

        c.glass(r, 20.0, &ctx.back, &{
            let mut g = panel_glass(ctx);
            g.clear = ctx.cfg.clear * 0.8;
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
        if self.undo.is_some() {
            button(c, self.undo_at(r), Icon::Undo, Hit::Undo, WHITE.a(0.8));
        }

        self.rows.clear();
        if lines.is_empty() {
            c.label("Liste boş. Aşağıya yaz, Enter'a bas.", r.x + 18.0, r.y + HEAD + 16.0, 12.5, Weight::Medium, WHITE.a(0.5));
        }
        let place = |n: usize, y: f32| Rect::new(r.x + 8.0, r.y + HEAD + y, r.w - 16.0, tall(n));
        self.rows.extend(shown.iter().map(|(n, y)| (*n, place(*n, *y))));
        // Tutulan satir digerlerinin ustunde durur.
        shown.sort_by_key(|s| lift.is_some_and(|l| l.0 == s.0));
        for (n, y) in shown {
            let mut q = place(n, y);
            let rise = self.anim[n].rise.x;
            q.y = r.y + HEAD + self.anim[n].y.x;
            q.x -= (1.0 - rise) * 18.0;
            // Kutu buyurken yeni satir yazma yerinin ustune tasmasin.
            let fade = rise.clamp(0.0, 1.0) * ((r.y + r.h - INPUT + 8.0 - q.y - q.h) / 8.0).clamp(0.0, 1.0);
            if fade < 0.02 {
                continue;
            }
            let (anim, rows, focus) = (&self.anim, &lines, self.focus);
            let edit = &mut self.edit;
            c.with_alpha(fade, |c| {
                let over = matches!(hot, Some(Hit::Tick(m) | Hit::Text(m) | Hit::Delete(m)) if m == n);
                let editing = editing == Some(n);
                if lift.is_some_and(|l| l.0 == n) {
                    let t = ctx.cfg.tint;
                    c.fill(q, 11.0, crate::theme::mix(Rgba(t.0, t.1, t.2, 0.9), WHITE.a(0.9), c.tone()));
                    c.fill(q, 11.0, WHITE.a(0.16));
                } else if over || editing {
                    c.fill(q, 11.0, WHITE.a(if editing { 0.13 } else { 0.07 }));
                }
                let t = anim[n].tick.x;
                let first = q.y + 7.0 + LINE / 2.0;
                let k = Rect::new(q.x + 9.0, first - 9.0, 18.0, 18.0);
                c.fill(k, 6.0, WHITE.a(if hot == Some(Hit::Tick(n)) { 0.34 } else { 0.22 }));
                c.fill(k.inset(1.5), 4.8, crate::theme::mix(Rgba(26, 22, 38, 0.75), WHITE.a(0.8), c.tone()));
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
                        c.fill(Rect::new(q.x + 36.0, y, w, 1.3), 0.6, c.ink(WHITE.a(0.55)));
                    }
                }
                if let (true, Some((_, f))) = (editing, edit) {
                    f.paint_lines(c, &Ink { size: SIZE, weight: Weight::Medium, col: ink, accent, focus }, &parts, q.x + 36.0, first, LINE);
                }
                if let Some(w) = &when[n] {
                    let y = first + count(n) as f32 * LINE - 1.0;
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
        let k = Ink { size: SIZE, weight: Weight::Medium, col: WHITE, accent, focus: typing && self.focus };
        if self.draft.is_empty() {
            hint(c, &k, "Yeni iş, örnek: 18:00 kargo", x, q.cy(), q.w - 40.0);
        } else {
            self.draft.paint(c, &k, x, q.cy(), q.w - 44.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::Go;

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
        n.key(&c, Key::Edit(Edit::Go(Go::End, false)));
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
        n.press(&c, (60.0, 30.0));
        assert!(!n.moved());
        n.drag(&c, (40.0, 50.0));
        assert_eq!(n.pos.0, x - 20.0);
        n.drag(&c, (-9000.0, -9000.0));
        assert_eq!(n.pos, (0.0, 0.0));
        assert!(matches!(n.click(&c, (0.0, 0.0), Button::Left), Some(Action::SaveNotes(d)) if d.pos == Some((0.0, 0.0))));
    }

    fn open(c: &Ctx) -> NoteBox {
        let mut n = NoteBox::new(c);
        n.height.jump(400.0);
        n.rows = (0..n.data.items.len()).map(|i| (i, Rect::new(30.0, 70.0 + 32.0 * i as f32, 260.0, 32.0))).collect();
        n
    }

    #[test]
    fn surukleyince_siralanir() {
        let c = ctx();
        let mut n = open(&c);
        n.press(&c, (120.0, 80.0));
        n.drag(&c, (120.0, 83.0));
        assert!(!n.moved(), "titreyen el siralamaz");
        n.drag(&c, (120.0, 110.0));
        assert!(n.moved() && n.data.items[1].text == "bir");
        n.drag(&c, (120.0, 900.0));
        assert!(matches!(n.click(&c, (120.0, 900.0), Button::Left), Some(Action::SaveNotes(d)) if d.items[0].text == "iki" && d.items.len() == 2));
        // Yarida kalirsa eski sirasina doner.
        let mut n = open(&c);
        n.press(&c, (120.0, 110.0));
        n.drag(&c, (120.0, 60.0));
        assert_eq!(n.data.items[0].text, "iki");
        n.cancel(&c);
        assert_eq!(n.data.items[0].text, "bir");
    }

    #[test]
    fn bosaltilan_notun_tiklamasi_komsusuna_gitmez() {
        let c = ctx();
        let mut n = open(&c);
        n.click(&c, (120.0, 80.0), Button::Left);
        n.key(&c, Key::Edit(Edit::All));
        n.key(&c, Key::Back);
        // Ayni satirin carpisi
        n.click(&c, (285.0, 80.0), Button::Left);
        assert!(n.data.items.len() == 1 && n.data.items[0].text == "iki");
        // Geri alinca ikisi de gelir.
        assert!(matches!(n.key(&c, Key::Edit(Edit::Undo)), Some(Action::SaveNotes(d)) if d.items.len() == 2));
        assert!(n.key(&c, Key::Edit(Edit::Undo)).is_none());
    }

    #[test]
    fn taslak_ve_duzenleme_kaybolmaz() {
        let mut c = ctx();
        let mut n = open(&c);
        write(&mut n, &c, "yarım");
        n.click(&c, (120.0, 80.0), Button::Left);
        n.key(&c, Key::Edit(Edit::Go(Go::End, false)));
        write(&mut n, &c, "x");
        assert_eq!(n.draft.text(), "yarım");
        // Kapatirken pencere katmani once odagi birakir.
        assert!(matches!(n.click(&c, (NoteBox::close_at(n.panel()).cx(), NoteBox::close_at(n.panel()).cy()), Button::Left), Some(Action::ToggleNotes)));
        let Some(Action::SaveNotes(d)) = n.focus(&c, false) else { panic!() };
        assert!(d.items[0].text == "birx" && d.draft == "yarım");
        c.state.notes = Notes::parse(&d.render());
        assert_eq!(NoteBox::new(&c).draft.text(), "yarım");
        assert!(n.focus(&c, false).is_none(), "degismeyen yeniden yazilmaz");
    }
}
