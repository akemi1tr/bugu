//! Ada sayfasi: mikrofonu ve kamerayi kim kullaniyor. Yalnizca kullanan varken ya da mikrofon susturulmusken cikar.

use super::Page;
use crate::gfx::{Canvas, Rect, Rgba, WHITE};
use crate::icons::Icon;
use crate::state::{Action, Ctx};
use crate::text::Weight;
use crate::ui::bar::{CAM, MIC, MIC_OFF};
use crate::ui::center;

pub struct Live;

fn button(r: Rect) -> (f32, f32) {
    (r.x + 64.0, r.y + 54.0)
}

pub fn busy(ctx: &Ctx) -> bool {
    ctx.state.mic_off || !ctx.state.uses.is_empty()
}

impl Page for Live {
    fn icon(&self) -> Icon {
        Icon::Mic
    }

    fn shown(&self, ctx: &Ctx) -> bool {
        busy(ctx)
    }

    fn spot(&self, _: &Ctx, r: Rect, p: (f32, f32)) -> Option<usize> {
        let b = button(r);
        ((p.0 - b.0).hypot(p.1 - b.1) < 36.0).then_some(0)
    }

    fn click(&mut self, _: &Ctx, _: Rect, _: (f32, f32), _: usize) -> Option<Action> {
        Some(Action::ToggleMic)
    }

    fn paint(&mut self, ctx: &Ctx, c: &mut Canvas, r: Rect, hot: Option<usize>) {
        let s = &ctx.state;
        let off = s.mic_off;
        let b = button(r);
        let col = if off { MIC_OFF } else if s.mic_used() { MIC } else { WHITE.a(0.18) };
        let k = Rect::new(b.0 - 30.0, b.1 - 30.0, 60.0, 60.0);
        if hot.is_some() {
            c.fill(k.inset(-5.0), 35.0, WHITE.a(0.14));
        }
        c.fill(k, 30.0, col);
        let ink = if off || s.mic_used() { Rgba(20, 16, 30, 1.0) } else { WHITE.a(0.9) };
        c.icon(if off { Icon::MicOff } else { Icon::Mic }, b, 27.0, ink);
        center(c, if off { "Aç" } else { "Sustur" }, b.0, r.y + 104.0, 12.0, Weight::SemiBold, WHITE.a(0.7));

        let x = r.x + 122.0;
        let w = r.w - 122.0 - 12.0;
        let (head, sub) = match (off, s.mic_used(), s.cam_used()) {
            (true, ..) => ("Mikrofonun kapalı", "Kimse seni duymuyor"),
            (_, true, true) => ("Mikrofon ve kamera açık", "Kullanan uygulamalar"),
            (_, true, _) => ("Mikrofonun açık", "Dinleyen uygulamalar"),
            (_, _, true) => ("Kameran açık", "İzleyen uygulamalar"),
            _ => ("Şu an kullanan yok", "Mikrofon ve kamera boşta"),
        };
        c.label_fit(head, x, r.y + 24.0, 16.0, Weight::Bold, WHITE, w);
        c.label_fit(sub, x, r.y + 44.0, 12.5, Weight::Medium, WHITE.a(0.62), w);
        let room = if s.uses.len() > 3 { 2 } else { 3 };
        for (n, u) in s.uses.iter().take(room).enumerate() {
            let y = r.y + 68.0 + n as f32 * 20.0;
            let mut at = x + 7.0;
            for (on, i, k) in [(u.mic, Icon::Mic, if off { MIC_OFF } else { MIC }), (u.cam, Icon::Camera, CAM)] {
                if on {
                    c.icon(i, (at, y), 14.0, k);
                    at += 19.0;
                }
            }
            c.label_fit(&u.name, at - 2.0, y, 13.0, Weight::SemiBold, WHITE.a(0.94), x + w - at + 2.0);
        }
        if s.uses.len() > room {
            let t = format!("ve {} uygulama daha", s.uses.len() - room);
            c.label(&t, x, r.y + 108.0, 12.0, Weight::Medium, WHITE.a(0.6));
        }
    }
}
