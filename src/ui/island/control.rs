//! Ada sayfasi: ses ve mikrofon sutunlari, en cok kullanilan dugmeler.

use super::Page;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx, Panel};
use crate::text::Weight;
use crate::ui::bar::MIC_OFF;
use crate::ui::center;

const DARK: Rgba = Rgba(20, 16, 30, 1.0);
const VOLUME: usize = 0;
const TILE: usize = 2;

pub struct Control {
    /// Tutulan sutun
    grab: Option<usize>,
}

impl Control {
    pub fn new() -> Self {
        Self { grab: None }
    }
}

fn column(r: Rect, n: usize) -> Rect {
    Rect::new(r.x + 12.0 + n as f32 * 56.0, r.y + 8.0, 48.0, 113.0)
}
fn tile(r: Rect, n: usize) -> Rect {
    let x = r.x + 128.0;
    let w = (r.x + r.w - 6.0 - x - 16.0) / 3.0;
    Rect::new(x + (n % 3) as f32 * (w + 8.0), r.y + 8.0 + (n / 3) as f32 * 60.5, w, 52.5)
}
fn level(r: Rect, n: usize, y: f32) -> f32 {
    let q = column(r, n);
    // Uclara rahat ulasilsin.
    (1.0 - (y - q.y - 6.0) / (q.h - 12.0)).clamp(0.0, 1.0)
}
fn set(n: usize, v: f32) -> Action {
    if n == VOLUME { Action::SetVolume(v) } else { Action::SetMic(v) }
}

impl Page for Control {
    fn icon(&self) -> Icon {
        Icon::Sliders
    }
    fn spot(&self, ctx: &Ctx, r: Rect, p: (f32, f32)) -> Option<usize> {
        let ok = [ctx.state.volume.is_some(), ctx.state.mic.is_some()];
        (0..2).find(|n| ok[*n] && column(r, *n).has(p)).or_else(|| (0..6).find(|n| tile(r, *n).has(p)).map(|n| n + TILE))
    }
    fn press(&mut self, ctx: &Ctx, r: Rect, p: (f32, f32)) {
        self.grab = self.spot(ctx, r, p).filter(|n| *n < TILE);
    }
    fn drag(&mut self, _: &Ctx, r: Rect, p: (f32, f32)) -> Option<Action> {
        self.grab.map(|n| set(n, level(r, n, p.1)))
    }
    fn grabbed(&self) -> bool {
        self.grab.is_some()
    }
    fn release(&mut self) -> Option<Action> {
        self.grab = None;
        None
    }
    fn click(&mut self, _: &Ctx, _: Rect, _: (f32, f32), spot: usize) -> Option<Action> {
        Some(match spot.checked_sub(TILE)? {
            0 => Action::ToggleDark,
            1 => Action::ToggleMic,
            2 => Action::ToggleGame,
            3 => Action::ToggleAwake,
            4 => Action::Screenshot,
            _ => Action::Panel(Panel::Quick),
        })
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect, hot: Option<usize>) {
        let s = &ctx.state;
        let accent = ctx.cfg.accent;
        let vol = s.volume.map(|v| (v.level, v.muted));
        let icons = [
            if vol.is_some_and(|v| v.1 || v.0 < 0.005) { Icon::VolMute } else { Icon::VolHigh },
            if s.mic_off { Icon::MicOff } else { Icon::Mic },
        ];
        for (n, v) in [vol, s.mic.map(|m| (m, s.mic_off))].into_iter().enumerate() {
            let q = column(r, n);
            c.fill(q, 16.0, WHITE.a(if hot == Some(n) { 0.17 } else { 0.11 }));
            let Some((v, off)) = v else {
                c.icon(icons[n], (q.cx(), q.cy()), 18.0, WHITE.a(0.4));
                continue;
            };
            let h = (q.h * v).max(32.0);
            c.fill(Rect::new(q.x, q.y + q.h - h, q.w, h), 16.0, if off { WHITE.a(0.3) } else { WHITE.a(0.94) });
            let l = c.text.line_tabular(&format!("{:.0}", v * 100.0), 12.0 * c.s, Weight::Bold);
            c.draw(&l, q.cx() - l.width / c.s / 2.0, q.y + 15.0, if h > q.h - 12.0 && !off { DARK } else { WHITE.a(0.9) });
            c.icon(icons[n], (q.cx(), q.y + q.h - 18.0), 18.0, if off { MIC_OFF } else { DARK });
        }
        let tiles = [
            (Icon::Moon, "Karanlık", s.dark),
            (icons[1], "Mikrofon", !s.mic_off),
            (Icon::Gamepad, "Oyun", s.game),
            (Icon::Coffee, "Uyanık", s.awake),
            (Icon::Shot, "Görüntü", false),
            (Icon::Grid, "Hepsi", false),
        ];
        for (n, (i, name, on)) in tiles.into_iter().enumerate() {
            let q = tile(r, n);
            let over = hot == Some(n + TILE);
            c.fill(q, 14.0, if on { accent.a(if over { 1.0 } else { 0.9 }) } else { WHITE.a(if over { 0.17 } else { 0.09 }) });
            let ink = if on { DARK } else { WHITE };
            c.icon(i, (q.cx(), q.y + 19.0), 18.0, ink.a(0.95));
            center(c, name, q.cx(), q.y + 39.0, 11.0, Weight::SemiBold, ink.a(0.85));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Volume;

    #[test]
    fn sutun_surukleme_ve_dugmeler() {
        let mut x = Ctx::empty((1920.0, 1080.0));
        x.state.volume = Some(Volume { level: 0.5, muted: false });
        let r = Rect::new(0.0, 0.0, 388.0, 128.0);
        let mut p = Control::new();
        let q = column(r, VOLUME);
        p.press(&x, r, (q.cx(), q.cy()));
        assert!(p.grabbed());
        assert_eq!(p.drag(&x, r, (0.0, -50.0)), Some(Action::SetVolume(1.0)));
        assert_eq!(p.drag(&x, r, (0.0, 900.0)), Some(Action::SetVolume(0.0)));
        p.release();
        assert_eq!(p.spot(&x, r, (column(r, 1).cx(), 60.0)), None, "mikrofon yoksa sutunu tutulmaz");
        let t = tile(r, 2);
        assert_eq!(p.spot(&x, r, (t.cx(), t.cy())), Some(TILE + 2));
        assert_eq!(p.click(&x, r, (0.0, 0.0), TILE + 2), Some(Action::ToggleGame));
        assert!(tile(r, 5).x + tile(r, 5).w <= r.w);
    }
}
