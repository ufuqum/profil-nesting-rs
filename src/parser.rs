//! Serbest metin satırlarını parçaya çevirme — C# PartParser.cs karşılığı.
//! "A1 1200 4", "1200x4", "Kapak;850;6" gibi satırları çözümler.

use crate::fmt::parse_num;

<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
/// "1200x4" / "850×6" / "850*6" / "1200 x 4" biçimlerini, sayı-ayracı-sayı
/// olarak " " ile ayırır. Ayracın iki yanındaki boşluklar atlanır, böylece
/// kullanıcıların sık yazdığı boşluklu «1200 x 4» ifadesi de tanınır (H2).
fn split_between(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let is_sep = |c: char| c == 'x' || c == 'X' || c == '×' || c == '*';
    let mut out = String::new();
    for i in 0..chars.len() {
        let c = chars[i];
        if is_sep(c) {
            // Ayracın iki yanındaki ilk boşluk olmayan karakterleri bul:
            // ikisi de sayıysa bu bir çarpım ifadesidir.
            let prev = chars[..i].iter().rev().find(|c| !c.is_whitespace());
            let next = chars[i + 1..].iter().find(|c| !c.is_whitespace());
            if matches!((prev, next), (Some(p), Some(n)) if p.is_ascii_digit() && n.is_ascii_digit()) {
                out.push(' ');
                continue;
            }
        }
        out.push(c);
<<<<<<< HEAD
=======
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
/// "1200x4" / "850×6" / "850*6" biçimlerini, sayı-ayracı-sayı olarak " " ile ayırır.
fn split_between(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    for i in 0..chars.len() {
        let c = chars[i];
        if (c == 'x' || c == 'X' || c == '×' || c == '*')
            && i > 0
            && i + 1 < chars.len()
            && chars[i - 1].is_ascii_digit()
            && chars[i + 1].is_ascii_digit()
        {
            out.push(' ');
        } else {
            out.push(c);
        }
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    }
    out
}

/// Serbest satırı (ad, boy, adet) üçlüsüne çevirir. C# `TryParseLine` karşılığı.
pub fn try_parse_line(line: &str) -> Option<(String, f64, i32)> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    let line = split_between(line);
    let toks: Vec<&str> = line
        .split(|c| c == ';' || c == '\t' || c == ' ')
        .filter(|t| !t.is_empty())
        .collect();
    if toks.is_empty() {
        return None;
    }
    let n = toks.len();
    if n >= 2 {
        if let (Some(q), Some(l)) = (parse_num(toks[n - 1]), parse_num(toks[n - 2])) {
<<<<<<< HEAD
            let qty = q.round() as i32;
            let name = toks[..n - 2].join(" ");
            if l > 0.0 && qty >= 1 {
=======
<<<<<<< HEAD
            let qty = q.round() as i32;
            let name = toks[..n - 2].join(" ");
            if l > 0.0 && qty >= 1 {
=======
<<<<<<< HEAD
            let qty = q.round() as i32;
            let name = toks[..n - 2].join(" ");
            if l > 0.0 && qty >= 1 {
=======
<<<<<<< HEAD
            let qty = q.round() as i32;
            let name = toks[..n - 2].join(" ");
            if l > 0.0 && qty >= 1 {
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
            let qty = q.round();
            let name = toks[..n - 2].join(" ");
            if l > 0.0 && qty >= 1.0 {
                // Adet üst sınırı (H3): büyük değerler burada kırpılır, i32'ye
                // dönüşümde sessizce doyma (2,1 milyar) olmasın.
                let qty = (qty.min(crate::models::QTY_MAX as f64)) as i32;
<<<<<<< HEAD
=======
=======
            let qty = q.round() as i32;
            let name = toks[..n - 2].join(" ");
            if l > 0.0 && qty >= 1 {
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                return Some((name, l, qty));
            }
            return None;
        }
    }
    if let Some(l) = parse_num(toks[n - 1]) {
        let name = toks[..n - 1].join(" ");
        if l > 0.0 {
            return Some((name, l, 1));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_forms() {
        assert_eq!(try_parse_line("A1 1200 4").unwrap(), ("A1".into(), 1200.0, 4));
        assert_eq!(try_parse_line("1200x4").unwrap(), ("".into(), 1200.0, 4));
        assert_eq!(try_parse_line("Kapak;850;6").unwrap(), ("Kapak".into(), 850.0, 6));
        assert_eq!(try_parse_line("Kiriş 850x6").unwrap(), ("Kiriş".into(), 850.0, 6));
        assert_eq!(try_parse_line("850").unwrap(), ("".into(), 850.0, 1));
        assert!(try_parse_line("").is_none());
        assert!(try_parse_line("sadece kelime").is_none());
        // "20x10" profil cinsi gibi yazımlar boy-adet olarak çözülmemeli
        // (burada ayrıştırıcı yalnız boy/adet görür; profil üstteki alanlardan alınır)
    }
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da

    #[test]
    fn test_gecersiz_degerler_reddedilir() {
        // Her iki uç da sayısal ama adet sıfır/negatif ya da boy sıfır/negatif
        // olunca satır tek-sayı moduna düşmeden doğrudan reddedilmeli.
        assert!(try_parse_line("1200 0").is_none());
        assert!(try_parse_line("A1 1200 0").is_none());
        assert!(try_parse_line("A1 0 4").is_none());
        assert!(try_parse_line("A1 -50 4").is_none());
        assert!(try_parse_line("-850").is_none());
        assert!(try_parse_line("   ").is_none());
        assert!(try_parse_line("abc").is_none());
    }

    #[test]
    fn test_sayisal_ad() {
        // Ad alanı tamamen sayısal olsa bile son iki alan (boy, adet) doğru
        // seçilmeli; ad olarak kalan ilk alanlar birleştirilmeli.
        assert_eq!(try_parse_line("2024 1200 4").unwrap(), ("2024".into(), 1200.0, 4));
        assert_eq!(try_parse_line("Profil2 1200 3").unwrap(), ("Profil2".into(), 1200.0, 3));
    }

    #[test]
    fn test_ondalik_ve_ayraclar() {
        // Türkçe ondalık virgülü ve ondalıklı uzunluklar.
        assert_eq!(try_parse_line("A1 1234,5 2").unwrap(), ("A1".into(), 1234.5, 2));
        // Sekme ve noktalı virgül ayraçları.
        assert_eq!(try_parse_line("Kapak\t850\t6").unwrap(), ("Kapak".into(), 850.0, 6));
        // Fazladan boşluklar ayraç olarak yutulmalı.
        assert_eq!(try_parse_line("A1    1200    4").unwrap(), ("A1".into(), 1200.0, 4));
    }

    #[test]
    fn test_carpma_isareti_varyantlari() {
        // x / X / × / * hepsi aynı biçimde çözülmeli.
        assert_eq!(try_parse_line("1200x4").unwrap(), ("".into(), 1200.0, 4));
        assert_eq!(try_parse_line("1200X4").unwrap(), ("".into(), 1200.0, 4));
        assert_eq!(try_parse_line("1200×4").unwrap(), ("".into(), 1200.0, 4));
        assert_eq!(try_parse_line("1200*4").unwrap(), ("".into(), 1200.0, 4));
    }
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a

    #[test]
    fn test_carpma_bosluklu_yazim() {
        // H2: ayracın etrafında boşluk olsa da çarpım ifadesi tanınmalı;
        // «1200 x» adlı 4 mm'lik parça üreten eski hata burada yakalanıyor.
        assert_eq!(try_parse_line("1200 x 4").unwrap(), ("".into(), 1200.0, 4));
        assert_eq!(try_parse_line("1200 X 4").unwrap(), ("".into(), 1200.0, 4));
        assert_eq!(try_parse_line("1200 × 4").unwrap(), ("".into(), 1200.0, 4));
        assert_eq!(try_parse_line("1200 * 4").unwrap(), ("".into(), 1200.0, 4));
        assert_eq!(try_parse_line("Kapak 1200 x 4").unwrap(), ("Kapak".into(), 1200.0, 4));
        assert_eq!(try_parse_line("1.200 x 4").unwrap(), ("".into(), 1200.0, 4));
        // birden çok boşluk / sekme ile de aynı sonuç
        assert_eq!(try_parse_line("1200  x   4").unwrap(), ("".into(), 1200.0, 4));
        // ad içinde harf arasında kalan x ayrac sayılmamalı
        assert!(try_parse_line("A x B 1200 4").is_some());
        let (name, len, qty) = try_parse_line("A x B 1200 4").unwrap();
        assert_eq!(name, "A x B");
        assert_eq!((len, qty), (1200.0, 4));
    }

    #[test]
    fn test_adet_ust_siniri_kirpilir() {
        // H3: çok büyük adet i32 doymasına uğramadan sınıra kırpılmalı.
        assert_eq!(
            try_parse_line("A1 1200 999999999999").unwrap(),
            ("A1".into(), 1200.0, crate::models::QTY_MAX)
        );
        assert_eq!(
            try_parse_line("A1 1200 250000").unwrap(),
            ("A1".into(), 1200.0, 100_000)
        );
        // sınırin altındaki değerler değişmez
        assert_eq!(try_parse_line("A1 1200 4").unwrap(), ("A1".into(), 1200.0, 4));
    }
<<<<<<< HEAD
=======
=======
<<<<<<< HEAD
=======
=======
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
}
