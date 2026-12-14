//! Serbest metin satırlarını parçaya çevirme — C# PartParser.cs karşılığı.
//! "A1 1200 4", "1200x4", "Kapak;850;6" gibi satırları çözümler.

use crate::fmt::parse_num;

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
            let qty = q.round() as i32;
            let name = toks[..n - 2].join(" ");
            if l > 0.0 && qty >= 1 {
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
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2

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
=======
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
}
