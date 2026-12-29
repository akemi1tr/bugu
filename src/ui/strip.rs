//! Buyutulmus pencerenin ustundeki koyu cam serit. macOS'un menu cubugu gibi boydan boyadir: ada icinde
//! erir, duvar kagidi araya girmez. Yalnizca o ekranda buyuk bir pencere varken gorunur.

use super::{reserved_top, Button, Surface};
use crate::gfx::{Canvas, Glass, Rect, Rgba};
use crate::state::{Action, Ctx};

/// Seridin cami
pub fn frost(ctx: &Ctx) -> Glass {
    Glass { tint: Rgba(10, 11, 15, 0.80), clear: 0.42, blur: 0.85, lens: 0.0, shadow: 0.0, shine: 0.0, adapt: false, color: 0.0, ..ctx.glass() }
}

pub struct Strip;

impl Surface for Strip {
    fn bounds(&self, ctx: &Ctx) -> Rect {
        Rect::new(0.0, 0.0, ctx.screen.0, reserved_top(ctx).max(1.0))
    }
    fn strip(&self) -> bool {
        true
    }
    fn passive(&self) -> bool {
        true
    }
    fn each_screen(&self) -> bool {
        true
    }
    fn changed(&mut self, _: &Ctx) -> bool {
        false
    }
    fn tick(&mut self, _: &Ctx, _: f32) -> bool {
        false
    }
    fn hover(&mut self, _: &Ctx, _: Option<(f32, f32)>) -> bool {
        false
    }
    fn click(&mut self, _: &Ctx, _: (f32, f32), _: Button) -> Option<Action> {
        None
    }
    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas) {
        // Duvar kagidinin rengini gecen koyu buzlu cam.
        c.glass(self.bounds(ctx), 0.0, &ctx.back, &frost(ctx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serit_en_altta_ve_boydan_boyadir() {
        let c = Ctx::empty((1920.0, 1080.0));
        let v = super::super::every(&c);
        assert!(v[0].strip(), "ada ve bar seridin ustunde kalsin");
        assert_eq!(v.iter().filter(|s| s.strip()).count(), 1);
        let b = v[0].bounds(&c);
        assert_eq!((b.x, b.y, b.w, b.h), (0.0, 0.0, 1920.0, reserved_top(&c)));
    }
}
