//! Yay animasyonu. Hedefe varinca `step` false doner ve cizim tamamen durur.

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub x: f32,
    v: f32,
    pub target: f32,
    stiffness: f32,
    damping: f32,
}

impl Spring {
    /// `bounce` 0 = hic sekmez, 0.3 = hafif seker.
    pub fn new(x: f32, response: f32, bounce: f32) -> Self {
        let w = std::f32::consts::TAU / response.max(0.05);
        Self { x, v: 0.0, target: x, stiffness: w * w, damping: 2.0 * w * (1.0 - bounce) }
    }

    pub fn to(&mut self, target: f32) {
        self.target = target;
    }

    pub fn jump(&mut self, x: f32) {
        self.x = x;
        self.target = x;
        self.v = 0.0;
    }

    /// Elle tasinirken: hedefi degistirmeden bu yere koyar.
    pub fn put(&mut self, x: f32) {
        self.x = x;
        self.v = 0.0;
    }

    pub fn moving(&self) -> bool {
        (self.x - self.target).abs() > 0.001 || self.v.abs() > 0.01
    }

    /// Hala hareket varsa true.
    pub fn step(&mut self, dt: f32) -> bool {
        if !self.moving() {
            self.x = self.target;
            self.v = 0.0;
            return false;
        }
        // Dusuk FPS'te bile kararli kalsin diye kucuk adimlar.
        let mut left = dt.clamp(0.0, 0.1);
        while left > 0.0 {
            let h = left.min(1.0 / 240.0);
            let a = (self.target - self.x) * self.stiffness - self.v * self.damping;
            self.v += a * h;
            self.x += self.v * h;
            left -= h;
        }
        true
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hedefe_varir_ve_durur() {
        for fps in [15.0, 60.0, 240.0] {
            let mut s = Spring::new(0.0, 0.35, 0.2);
            s.to(1.0);
            let mut n = 0;
            while s.step(1.0 / fps) {
                n += 1;
                assert!(n < 2000, "yay durmadi ({fps} fps)");
                assert!(s.x > -0.5 && s.x < 1.5);
            }
            assert_eq!(s.x, 1.0);
        }
    }
}
