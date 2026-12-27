//! Aramadaki hesap makinesi. "250*18", "1.250,50 + 3", "200 + %18", "kök(16)", "2^10".
//! Hesap degilse None doner; arama normal isine devam eder.

/// Sonuc: ekranda gorunen hali ("4.500,5") ve panoya giden hali ("4500,5").
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub shown: String,
    pub plain: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Op(char),
    Open,
    Close,
    Percent,
    Root,
}

pub fn answer(src: &str) -> Option<Answer> {
    let v = eval(src)?;
    Some(Answer { shown: write(v, true), plain: write(v, false) })
}

fn eval(src: &str) -> Option<f64> {
    let mut t = tokens(src.trim().trim_end_matches('=').trim())?;
    // Yazmaya devam ediyor olabilir: "250*18+" icin "250*18" gosterilir.
    while matches!(t.last(), Some(Tok::Op(_) | Tok::Open | Tok::Root)) {
        t.pop();
    }
    // Tek basina bir sayi hesap degildir.
    let work = t.iter().enumerate().any(|(n, k)| matches!(k, Tok::Root | Tok::Percent) || (n > 0 && matches!(k, Tok::Op(_))));
    if !work || !t.iter().any(|k| matches!(k, Tok::Num(_))) {
        return None;
    }
    let mut p = Parser { t: &t, i: 0, depth: 0 };
    let v = p.sum()?;
    (p.i == t.len() && v.0.is_finite()).then_some(v.0)
}

fn tokens(s: &str) -> Option<Vec<Tok>> {
    let c: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let k = c[i];
        i += 1;
        out.push(match k {
            ' ' | '\u{a0}' => continue,
            '0'..='9' | ',' | '.' => {
                let from = i - 1;
                while i < c.len() && matches!(c[i], '0'..='9' | ',' | '.') {
                    i += 1;
                }
                Tok::Num(number(&c[from..i].iter().collect::<String>())?)
            }
            '+' => Tok::Op('+'),
            '-' | '−' | '–' => Tok::Op('-'),
            '*' if c.get(i) == Some(&'*') => {
                i += 1;
                Tok::Op('^')
            }
            '*' | 'x' | 'X' | '×' | '·' => Tok::Op('*'),
            '/' | ':' | '÷' => Tok::Op('/'),
            '^' => Tok::Op('^'),
            '%' => Tok::Percent,
            '(' => Tok::Open,
            ')' => Tok::Close,
            '√' => Tok::Root,
            'π' => Tok::Num(std::f64::consts::PI),
            'k' | 'K' if matches!(c.get(i), Some('o' | 'ö' | 'O' | 'Ö')) && matches!(c.get(i + 1), Some('k' | 'K')) => {
                i += 2;
                Tok::Root
            }
            _ => return None,
        });
    }
    Some(out)
}

/// Turkce yazim: nokta binlik, virgul ondalik. "1.5" gibi tek ve uc haneli olmayan nokta ondalik sayilir.
fn number(s: &str) -> Option<f64> {
    let (dots, commas) = (s.matches('.').count(), s.matches(',').count());
    // Binlik ayraclari uc haneli gruplar halinde olmali.
    let grouped = |s: &str, k: char| {
        let mut g = s.split(k);
        g.next().is_some_and(|f| (1..=3).contains(&f.len()) && f != "0") && g.all(|x| x.len() == 3)
    };
    let clean = match (dots, commas) {
        (0, 0) => s.to_string(),
        (0, 1) => s.replace(',', "."),
        (_, 1) => {
            let (d, c) = (s.rfind('.')?, s.find(',')?);
            if d < c {
                // 1.250,50
                if !grouped(&s[..c], '.') {
                    return None;
                }
                s.replace('.', "").replace(',', ".")
            } else if dots == 1 && grouped(&s[..d], ',') {
                // 1,250.50
                s.replace(',', "")
            } else {
                return None;
            }
        }
        (1, 0) if !grouped(s, '.') => s.to_string(),
        (_, 0) if grouped(s, '.') => s.replace('.', ""),
        (0, _) if grouped(s, ',') => s.replace(',', ""),
        _ => return None,
    };
    if clean == "." { None } else { clean.parse().ok() }
}

struct Parser<'a> {
    t: &'a [Tok],
    i: usize,
    depth: u32,
}

/// Deger ve "yalin bir yuzde mi" bilgisi: 200 + %18, 200'un yuzde 18'ini ekler.
type Part = (f64, bool);

impl Parser<'_> {
    fn peek(&self) -> Option<Tok> {
        self.t.get(self.i).copied()
    }
    fn eat(&mut self, t: Tok) -> bool {
        let ok = self.peek() == Some(t);
        self.i += ok as usize;
        ok
    }
    fn sum(&mut self) -> Option<Part> {
        let mut a = self.product()?;
        while let Some(Tok::Op(o @ ('+' | '-'))) = self.peek() {
            self.i += 1;
            let b = self.product()?;
            let b = if b.1 { a.0 * b.0 } else { b.0 };
            a = (if o == '+' { a.0 + b } else { a.0 - b }, false);
        }
        Some(a)
    }
    fn product(&mut self) -> Option<Part> {
        let mut a = self.signed()?;
        loop {
            let b = match self.peek() {
                Some(Tok::Op(o @ ('*' | '/'))) => {
                    self.i += 1;
                    let b = self.signed()?.0;
                    if o == '*' { a.0 * b } else { a.0 / b }
                }
                // 2(3+4)
                Some(Tok::Open | Tok::Root) => a.0 * self.power()?.0,
                _ => return Some(a),
            };
            a = (b, false);
        }
    }
    fn signed(&mut self) -> Option<Part> {
        self.depth += 1;
        if self.depth > 60 {
            return None;
        }
        let v = if self.eat(Tok::Op('-')) {
            let v = self.signed()?;
            (-v.0, v.1)
        } else if self.eat(Tok::Op('+')) {
            self.signed()?
        } else {
            self.power()?
        };
        self.depth -= 1;
        Some(v)
    }
    fn power(&mut self) -> Option<Part> {
        let a = self.atom()?;
        if self.eat(Tok::Op('^')) {
            let b = self.signed()?;
            return Some((a.0.powf(b.0), false));
        }
        Some(a)
    }
    fn atom(&mut self) -> Option<Part> {
        // %18
        if self.eat(Tok::Percent) {
            return Some((self.atom()?.0 / 100.0, true));
        }
        if self.eat(Tok::Root) {
            return Some((self.atom()?.0.sqrt(), false));
        }
        let v = match self.peek()? {
            Tok::Num(n) => {
                self.i += 1;
                n
            }
            Tok::Open => {
                self.i += 1;
                self.depth += 1;
                if self.depth > 60 {
                    return None;
                }
                let v = self.sum()?.0;
                self.depth -= 1;
                // Kapanmamis parantez yazmaya devam ediliyor demektir.
                if self.i < self.t.len() && !self.eat(Tok::Close) {
                    return None;
                }
                v
            }
            _ => return None,
        };
        // 18%
        if self.eat(Tok::Percent) { Some((v / 100.0, true)) } else { Some((v, false)) }
    }
}

fn write(v: f64, group: bool) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let big = v.abs().log10().floor();
    if !(-9.0..15.0).contains(&big) {
        let (m, e) = (v / 10f64.powf(big), big as i32);
        let m = format!("{m:.6}");
        let m = m.trim_end_matches('0').trim_end_matches('.').replace('.', ",");
        return if group { format!("{m} × 10^{e}") } else { format!("{m}E{e}") };
    }
    // 12 anlamli hane: 0,1 + 0,2 = 0,3
    let places = (11 - big as i32).clamp(0, 10) as usize;
    let s = format!("{:.*}", places, v.abs());
    let (whole, part) = s.split_once('.').unwrap_or((&s, ""));
    let part = part.trim_end_matches('0');
    let mut out = String::new();
    if v < 0.0 && (whole != "0" || !part.is_empty()) {
        out.push('-');
    }
    for (n, c) in whole.chars().enumerate() {
        if group && n > 0 && (whole.len() - n) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    if !part.is_empty() {
        out.push(',');
        out += part;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(q: &str) -> String {
        answer(q).map(|a| a.shown).unwrap_or_else(|| "yok".into())
    }

    #[test]
    fn hesaplar() {
        for (q, a) in [
            ("250*18", "4.500"),
            ("250x18", "4.500"),
            ("2+3*4", "14"),
            ("(2+3)*4", "20"),
            ("2(3+4)", "14"),
            ("0,1+0,2", "0,3"),
            ("0.1 + 0.2", "0,3"),
            ("10/4", "2,5"),
            ("10/3", "3,3333333333"),
            ("2^10", "1.024"),
            ("2**3**2", "512"),
            ("-2^2", "-4"),
            ("-5+3", "-2"),
            ("3-5", "-2"),
            ("5*-3", "-15"),
            ("kök(16)", "4"),
            ("√2^2", "2"),
            ("1.250,50+1", "1.251,5"),
            ("1.250*2", "2.500"),
            ("1.5*2", "3"),
            ("1.234.567+1", "1.234.568"),
            ("1,250.50*2", "2.501"),
            ("0.250*4", "1"),
            ("200+%18", "236"),
            ("200 + 18%", "236"),
            ("200-%10", "180"),
            ("250*%18", "45"),
            ("%18", "0,18"),
            ("99999*99999", "9.999.800.001"),
            ("10^20", "1 × 10^20"),
            ("1/8=", "0,125"),
            ("1-1", "0"),
        ] {
            assert_eq!(s(q), a, "{q}");
        }
    }

    #[test]
    fn yarim_yazilan_hesap_onceki_sonucu_gosterir() {
        assert_eq!(s("250*18+"), "4.500");
        assert_eq!(s("2*(3+4"), "14");
        assert_eq!(s("250*"), "yok");
        assert_eq!(s("2*("), "yok");
    }

    #[test]
    fn hesap_olmayan_aramaya_karismaz() {
        for q in ["", " ", "250", "-5", "discord", "7-zip", "a+b", "c++", "3d", "x", "1/0", "1.2.3+1", "5 5", ")(", ".", "...+1", "%"] {
            assert_eq!(s(q), "yok", "{q}");
        }
        // Cok derin ic ice yazi programi dusurmesin.
        assert_eq!(s(&"(".repeat(5000)), "yok");
        assert_eq!(s(&format!("{}1+1", "-".repeat(5000))), "yok");
    }

    #[test]
    fn panoya_binlik_noktasi_gitmez() {
        let a = answer("1000*4,5").unwrap();
        assert_eq!((a.shown.as_str(), a.plain.as_str()), ("4.500", "4500"));
        assert_eq!(answer("9001/2").unwrap().plain, "4500,5");
    }
}
