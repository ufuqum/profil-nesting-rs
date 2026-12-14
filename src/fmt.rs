//! Türkçe sayı biçimlendirme ve metin yardımcıları (C# Fmt sınıfının karşılığı).

/// C# `Fmt.N` ("0.##" + tr-TR) karşılığı: en fazla 2 ondalık, sondaki sıfırlar kırpılır,
/// ondalık ayırıcı virgül. Ör. 1250.0 → "1250", 850.5 → "850,5".
pub fn fmt_n(v: f64) -> String {
    if v.is_nan() || v.is_infinite() {
        return "–".to_string();
    }
    let neg = v < 0.0;
    let r = (v.abs() * 100.0).round() / 100.0;
    let s = format!("{r:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    let s = if s.is_empty() || s == "." { "0".to_string() } else { s };
    let s = s.replace('.', ",");
    if neg && r != 0.0 {
        format!("-{s}")
    } else {
        s
    }
}

/// C# `Fmt.N2` ("#,0.00" + tr-TR) karşılığı: binlik ayırıcı nokta, 2 ondalık virgülle.
/// Ör. 1234567.891 → "1.234.567,89".
pub fn fmt_n2(v: f64) -> String {
    if v.is_nan() || v.is_infinite() {
        return "–".to_string();
    }
    let neg = v < 0.0;
    let r = (v.abs() * 100.0).round() / 100.0;
    let int_part = r.trunc() as i128;
    let frac = ((r - r.trunc()) * 100.0).round() as i128;
    let int_s = insert_thousands(&int_part.to_string(), '.');
    let out = format!("{int_s},{frac:02}");
    if neg && r != 0.0 {
        format!("-{out}")
    } else {
        out
    }
}

/// C# `("0.0")` biçimi: 1 ondalık (fire yüzdesi vb.).
pub fn fmt_n1(v: f64) -> String {
    format!("{:.1}", v).replace('.', ",")
}

fn insert_thousands(s: &str, sep: char) -> String {
    let digits: Vec<char> = s.chars().collect();
    let nd = digits.len();
    let mut out = String::new();
    for (i, d) in digits.iter().enumerate() {
        out.push(*d);
        let rem = nd - i - 1;
        if rem > 0 && rem % 3 == 0 {
            out.push(sep);
        }
    }
    out
}

/// Türkçe binlik ayraç noktalarını siler. Bir nokta yalnızca önünde 1-3 hane ve
/// arkasında tam 3 hane varsa ve ne öncesi ne sonrası bir ondalık grupla bitişikse
/// binlik ayracıdır: "1.200" → "1200", "1.234.500" → "1234500", "45.000" → "45000".
/// Ondalık yazımlar korunur: "850.5" → "850.5", "850.55" → "850.55", "1234.567" → "1234.567".
pub fn strip_thousands(t: &str) -> String {
    let chars: Vec<char> = t.chars().collect();
    let n = chars.len();
    let run_before = |i: usize| -> usize {
        let mut k = 0;
        while k < i && k < 3 && chars[i - 1 - k].is_ascii_digit() {
            k += 1;
        }
        k
    };
    let run_after = |i: usize| -> usize {
        let mut k = 0;
        while i + 1 + k < n && chars[i + 1 + k].is_ascii_digit() {
            k += 1;
        }
        k
    };
    let mut out = String::with_capacity(n);
    for (i, c) in chars.iter().enumerate() {
        if *c == '.' {
            let before = run_before(i);
            let after = run_after(i);
            let head_clean = i == before || !chars[i - before - 1].is_ascii_digit();
            let tail_clean = i + 1 + after >= n || !chars[i + 1 + after].is_ascii_digit();
            if (1..=3).contains(&before) && after == 3 && head_clean && tail_clean {
                continue; // binlik ayıracı — yazma
            }
        }
        out.push(*c);
    }
    out
}

/// Kullanıcı girişini (Türkçe yazımlar dahil) sayıya çevirir. C# tr-TR `TryParse`
/// karşılığı: ondalık virgül ("1,5"), binlik ayraç nokta ("1.200", "45.000",
/// "1.234.567,89"). Yalnız noktalı yazımda nokta, binlik örüntüsüne uymuyorsa
/// ondalıktır ("850.5" → 850,5).
pub fn parse_num(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let cleaned = strip_thousands(t).replace(',', ".");
    cleaned.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// C# `Norm` karşılığı: boşlukları sil, küçük harf, × ve * yerine x.
pub fn norm(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .replace(' ', "")
        .replace('×', "x")
        .replace('*', "x")
}

/// Türkçe sıralama için kabaca büyük/küçük harf duyarsız anahtar.
pub fn cmp_ignore_case(a: &str, b: &str) -> std::cmp::Ordering {
    let la = a.to_lowercase();
    let lb = b.to_lowercase();
    la.cmp(&lb)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fmt_n() {
        assert_eq!(fmt_n(1250.0), "1250");
        assert_eq!(fmt_n(850.5), "850,5");
        assert_eq!(fmt_n(1.234), "1,23");
        assert_eq!(fmt_n(0.0), "0");
    }

    #[test]
    fn test_fmt_n2() {
        assert_eq!(fmt_n2(1234567.891), "1.234.567,89");
        assert_eq!(fmt_n2(0.0), "0,00");
        assert_eq!(fmt_n2(42.5), "42,50");
    }

    #[test]
    fn test_parse() {
        assert_eq!(parse_num("1,5"), Some(1.5));
        assert_eq!(parse_num(" 1200 "), Some(1200.0));
        assert_eq!(parse_num("abc"), None);
        // Türkçe binlik ayraç noktası
        assert_eq!(parse_num("45.000"), Some(45000.0));
        assert_eq!(parse_num("1.200"), Some(1200.0));
        assert_eq!(parse_num("1.234.500"), Some(1234500.0));
        assert_eq!(parse_num("1.234.567,89"), Some(1234567.89));
        // ondalık nokta binlik sanılmamalı
        assert_eq!(parse_num("850.5"), Some(850.5));
        assert_eq!(parse_num("1.27"), Some(1.27));
        assert_eq!(parse_num("1234.567"), Some(1234.567));
        assert_eq!(parse_num("0,5"), Some(0.5));
    }
}
