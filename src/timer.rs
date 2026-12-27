//! Geri sayim ve odak (calis / mola) dongusu. Burada yalnizca hesap var:
//! kalan sure saklanmaz, bitis anindan bulunur; bu yuzden saymak icin calisan bir is yoktur.

use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Duz geri sayim
    Count,
    Focus,
    Rest,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Timer {
    pub kind: Kind,
    /// Kacinci odak turu, 1'den baslar
    pub round: u32,
    total: Duration,
    /// `since` anindaki kalan sure; duraklatildiysa dogrudan kalan sure
    left: Duration,
    since: Option<Instant>,
}

const LONGEST: Duration = Duration::from_secs(12 * 3600);

fn minutes(m: u32) -> Duration {
    Duration::from_secs(m as u64 * 60)
}

impl Timer {
    pub fn new(kind: Kind, min: u32, now: Instant) -> Self {
        let d = minutes(min.max(1)).min(LONGEST);
        Self { kind, round: 1, total: d, left: d, since: Some(now) }
    }

    pub fn left(&self, now: Instant) -> Duration {
        match self.since {
            Some(t) => self.left.saturating_sub(now.saturating_duration_since(t)),
            None => self.left,
        }
    }

    /// Baslangictaki dakika
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn minutes(&self) -> u64 {
        self.total.as_secs().div_ceil(60)
    }

    pub fn running(&self) -> bool {
        self.since.is_some()
    }

    pub fn done(&self, now: Instant) -> bool {
        self.running() && self.left(now).is_zero()
    }

    /// Kalan / toplam, 0..1
    pub fn fraction(&self, now: Instant) -> f32 {
        (self.left(now).as_secs_f32() / self.total.as_secs_f32()).clamp(0.0, 1.0)
    }

    pub fn toggle(&mut self, now: Instant) {
        self.left = self.left(now);
        self.since = if self.running() { None } else { Some(now) };
    }

    /// Dakika ekler ya da cikarir. Cikarirken sure bir anda bitmesin diye en az 5 saniye kalir.
    pub fn add(&mut self, min: i32, now: Instant) {
        let left = self.left(now);
        let d = minutes(min.unsigned_abs());
        self.left = if min >= 0 {
            (left + d).min(LONGEST)
        } else {
            left.saturating_sub(d).max(Duration::from_secs(5)).min(left)
        };
        self.since = self.since.map(|_| now);
        // Cikarilan sure toplamdan da duser; yoksa halka yanlis gosterir.
        self.total = self.total.saturating_sub(left.saturating_sub(self.left)).max(self.left);
    }

    /// Bu bolum bitince ne baslar? Duz geri sayimdan sonra hicbir sey.
    /// Her dorduncu odaktan sonraki mola uc kat uzundur.
    pub fn next(&self, work: u32, rest: u32, now: Instant) -> Option<Self> {
        let (kind, min, round) = match self.kind {
            Kind::Count => return None,
            Kind::Focus => (Kind::Rest, if self.round % 4 == 0 { rest * 3 } else { rest }, self.round),
            Kind::Rest => (Kind::Focus, work, self.round + 1),
        };
        Some(Self { round, ..Self::new(kind, min, now) })
    }

    /// "24:13" ya da "1:05:00"
    pub fn text(&self, now: Instant) -> String {
        let l = self.left(now);
        let s = l.as_secs() + (l.subsec_nanos() > 0) as u64;
        if s >= 3600 {
            format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
        } else {
            format!("{}:{:02}", s / 60, s % 60)
        }
    }

    /// Ekrandaki sayi kac ms sonra degisecek? Boylece saniyede yalnizca bir kez cizilir.
    pub fn next_change(&self, now: Instant) -> u32 {
        match self.left(now).subsec_millis() {
            0 => 1000,
            n => n,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn sayar_durur_devam_eder() {
        let t = Instant::now();
        let mut a = Timer::new(Kind::Count, 10, t);
        assert_eq!(a.text(t), "10:00");
        assert_eq!(a.text(t + Duration::from_millis(1)), "10:00");
        assert_eq!(a.text(t + s(1)), "9:59");
        a.toggle(t + s(60));
        assert!(!a.running());
        assert_eq!(a.text(t + s(5000)), "9:00", "duraklatilinca saymaz");
        assert!(!a.done(t + s(5000)));
        a.toggle(t + s(5000));
        assert_eq!(a.left(t + s(5010)), s(530));
        assert!(!a.done(t + s(5539)));
        assert!(a.done(t + s(5540)));
        assert_eq!(a.text(t + s(9999)), "0:00");
        assert_eq!(a.next(25, 5, t), None);
    }

    #[test]
    fn dakika_eklenir_cikarilir() {
        let t = Instant::now();
        let mut a = Timer::new(Kind::Count, 1, t);
        a.add(1, t + s(30));
        assert_eq!(a.left(t + s(30)), s(90));
        assert_eq!(a.fraction(t + s(30)), 1.0);
        a.add(-1, t + s(30));
        assert_eq!(a.left(t + s(30)), s(30));
        a.add(-1, t + s(30));
        assert_eq!(a.left(t + s(30)), s(5), "cikarinca bir anda bitmez");
        a.add(-1, t + s(32));
        assert_eq!(a.left(t + s(32)), s(3), "kalan sureyi uzatmaz");
        let mut c = Timer::new(Kind::Count, 10, t);
        c.add(-4, t);
        assert_eq!((c.minutes(), c.fraction(t)), (6, 1.0));
        a.add(i32::MAX, t);
        assert_eq!(a.text(t), "12:00:00");
        // Duraklatilmisken eklenince saymaya baslamaz.
        let mut b = Timer::new(Kind::Count, 5, t);
        b.toggle(t);
        b.add(1, t);
        assert!(!b.running());
        assert_eq!(b.left(t + s(99)), s(360));
    }

    #[test]
    fn odak_dongusu() {
        let t = Instant::now();
        let mut a = Timer::new(Kind::Focus, 25, t);
        let mut seen = Vec::new();
        for _ in 0..8 {
            a = a.next(25, 5, t).unwrap();
            seen.push((a.kind, a.round, a.left(t).as_secs() / 60));
        }
        use Kind::*;
        assert_eq!(
            seen,
            [(Rest, 1, 5), (Focus, 2, 25), (Rest, 2, 5), (Focus, 3, 25), (Rest, 3, 5), (Focus, 4, 25), (Rest, 4, 15), (Focus, 5, 25)]
        );
    }

    #[test]
    fn saniye_sinirinda_uyanir() {
        let t = Instant::now();
        let a = Timer::new(Kind::Count, 1, t);
        assert_eq!(a.next_change(t), 1000);
        assert_eq!(a.next_change(t + Duration::from_millis(300)), 700);
    }
}
