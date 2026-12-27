//! Sayac bitince calan kisa, yumusak tek bir ses. Dosya yok; gerektiginde bellekte uretilir.
#![cfg_attr(not(windows), allow(dead_code))]

const RATE: u32 = 22_050;
const LONG: f32 = 1.1;

/// Tek kanalli 16 bit WAV. `up`: ince (hadi basla), degilse daha pes (dinlen).
pub fn chime(up: bool) -> Vec<u8> {
    let note = if up { 523.25 } else { 392.0 };
    let n = (RATE as f32 * LONG) as usize;
    let mut v = Vec::with_capacity(44 + n * 2);
    let size = (n * 2) as u32;
    v.extend(b"RIFF");
    v.extend((36 + size).to_le_bytes());
    v.extend(b"WAVEfmt ");
    v.extend(16u32.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(RATE.to_le_bytes());
    v.extend((RATE * 2).to_le_bytes());
    v.extend(2u16.to_le_bytes());
    v.extend(16u16.to_le_bytes());
    v.extend(b"data");
    v.extend(size.to_le_bytes());
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        // Kalin ve yuvarlak: altinda bir oktav pesi var, tiz tarafi neredeyse bos.
        let w = std::f32::consts::TAU * note * t;
        let tone = w.sin() * (-t * 5.5).exp()
            + 0.35 * (0.5 * w).sin() * (-t * 7.0).exp()
            + 0.05 * (2.0 * w).sin() * (-t * 14.0).exp();
        let rise = (t / 0.018).min(1.0);
        let s = tone * rise * rise * (3.0 - 2.0 * rise);
        let end = ((LONG - t) / 0.05).min(1.0);
        v.extend(((s * end * 0.22 * 32767.0) as i16).to_le_bytes());
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ses_dosyasi_duzgun() {
        for up in [true, false] {
            let v = chime(up);
            let u = |o: usize| u32::from_le_bytes(v[o..o + 4].try_into().unwrap()) as usize;
            assert_eq!((&v[..4], &v[8..12]), (&b"RIFF"[..], &b"WAVE"[..]));
            assert_eq!((u(4) + 8, u(40) + 44), (v.len(), v.len()));
            let s: Vec<i32> = v[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as i32).collect();
            let top = s.iter().map(|x| x.abs()).max().unwrap();
            assert!((6000..10000).contains(&top), "ne cok kisik ne patlak: {top}");
            assert!(s[0].abs() < 50 && s.last().unwrap().abs() < 50, "bas ve son citlamaz");
        }
    }
}
