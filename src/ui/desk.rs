//! Sag alt kose: tiklayinca butun pencereler iner, masaustu gorunur; bir daha tiklayinca geri gelirler.

use super::{edge, Button, Surface};
use crate::anim::Spring;
use crate::gfx::{Canvas, Rect, WHITE};
use crate::state::{Action, Ctx};

/// Kosenin eni ve boyu
const W: f32 = 9.0;
const H: f32 = 48.0;

pub struct Corner {
    glow: Spring,
}

impl Corner {
    pub fn new() -> Self {
        Self { glow: Spring::new(0.0, 0.16, 0.0) }
    }
}

impl Surface for Corner {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        Rect::new(ctx.screen.0 - W, ctx.screen.1 - H, W, H)
    }
    fn each_screen(&self) -> bool {
        true
    }
    fn reserves(&self) -> bool {
        false
    }
    fn changed(&mut self, _: &Ctx) -> bool {
        false
    }
    fn tick(&mut self, ctx: &Ctx, dt: f32) -> bool {
        self.glow.step(dt * ctx.cfg.speed)
    }
    fn hover(&mut self, _: &Ctx, p: Option<(f32, f32)>) -> bool {
        self.glow.to(p.is_some() as u8 as f32);
        self.glow.moving()
    }
    fn click(&mut self, _: &Ctx, _: (f32, f32), b: Button) -> Option<Action> {
        match b {
            Button::Left => Some(Action::ShowDesktop),
            Button::Right => Some(Action::MainMenu),
            Button::Middle => None,
        }
    }
    fn paint(&mut self, _: &Ctx, c: &mut Canvas) {
        edge(c, Rect::new(0.0, 0.0, W, H));
        let t = self.glow.x.clamp(0.0, 1.0);
        c.fill(Rect::new(W - 5.0, H / 2.0 - 11.0 * t, 3.0, 22.0 * t), 1.5, WHITE.a(0.75 * t));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kose_masaustunu_gosterir() {
        let c = Ctx::empty((1920.0, 1080.0));
        let mut k = Corner::new();
        let b = k.bounds(&c);
        assert_eq!((b.x + b.w, b.y + b.h), (1920.0, 1080.0), "ekranin son pikseline dayanir");
        assert_eq!(k.click(&c, (W - 1.0, H - 1.0), Button::Left), Some(Action::ShowDesktop));
        assert!(k.each_screen() && !k.reserves());
    }
}
