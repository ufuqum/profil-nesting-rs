//! Proje dosyası G/Ç — C# ProjectIO.cs karşılığı.
//! Format C# sürümüyle birebir uyumludur: PascalCase alan adları, girintili JSON,
//! .pnest uzantısı, CSV içe/dışa aktarma (Ad;Profil;Kalinlik;Boy;Adet, UTF-8 BOM).

use crate::fmt::parse_num;
use crate::models::{NestSettings, PartItem, ReportInfo, StockSetting};
use crate::quote::QuoteInfo;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct ProjectData {
    #[serde(default)]
    pub parts: Vec<PartItem>,
    #[serde(default)]
    pub stocks: Vec<StockSetting>,
    #[serde(default)]
    pub report: ReportInfo,
    #[serde(default)]
    pub quote: QuoteInfo,
    #[serde(default)]
    pub settings: NestSettings,
}

pub fn to_json(d: &ProjectData) -> String {
    serde_json::to_string_pretty(d).unwrap_or_else(|_| "{}".into())
}

pub fn from_json(json: &str) -> ProjectData {
    serde_json::from_str(json).unwrap_or_default()
}

<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
/// Yalnız "Kesim ayarları" bölmesindeki değerleri (kerf, kırpmalar, stok boyu,
/// üretim adedi, optimizasyon seçeneği) ayrı, taşınabilir bir dosyaya kaydeder.
/// `.pnest` proje dosyasından farklıdır ve C# sürümüyle paylaşılan formatı
/// (ProjectData) ETKİLEMEZ — birden fazla makinede/kullanıcıda aynı kesim
/// ayarlarını paylaşmak içindir.
pub fn export_settings_profile(path: &Path, settings: &NestSettings) -> Result<(), String> {
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

/// `export_settings_profile` ile kaydedilmiş bir ayar dosyasını okur.
pub fn import_settings_profile(path: &Path) -> Result<NestSettings, String> {
    let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&txt).map_err(|e| e.to_string())
}

<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
pub fn save(path: &Path, data: &ProjectData) -> Result<(), String> {
    let json = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

pub fn load(path: &Path) -> Result<ProjectData, String> {
    let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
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
    // C#/Windows araçlarının bırakabildiği UTF-8 BOM'unu temizle.
    let txt = txt.trim_start_matches('\u{feff}');
    // O3: bozuk/kesik JSON artık sessizce boş proje olarak açılmaz; açık hata
    // döner ve arayüz kullanıcıya bildirir. Eksik alanlar serde `default`
    // ile dolmaya, C# dosyalarındaki bilinmeyen alanlar yok sayılmaya devam
    // eder; dev adetler `deserialize_qty_clamped` ile kırpılır (H3).
    let d: ProjectData = serde_json::from_str(txt).map_err(|e| format!("{e}"))?;
    Ok(d)
}

/// Parça listesini CSV'ye yazar (UTF-8 BOM ile, ';' ayracı).
/// Alanlar RFC-4180 kurallarına göre kaçışlanır (O2): ayraç/tırnak/satır sonu
/// içeren adlar çift tırnağa alınır, içerideki tırnak («"") ikiye katlanır —
/// böylece «Kapak;Ozel» gibi adlar CSV'yi bozmaz, Excel de dosyayı doğru okur.
<<<<<<< HEAD
=======
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    serde_json::from_str(&txt)
        .map_err(|e| format!("{e}"))
        .or_else(|_| Ok(from_json(&txt)))
}

/// Parça listesini CSV'ye yazar (UTF-8 BOM ile, ';' ayracı).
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
pub fn export_csv(path: &Path, parts: &[PartItem]) -> Result<(), String> {
    let mut sb = String::new();
    sb.push_str("Ad;Profil;Kalinlik;Boy;Adet\n");
    for p in parts {
        sb.push_str(&format!(
            "{};{};{};{};{}\n",
<<<<<<< HEAD
            p.name,
            p.profile_type,
=======
<<<<<<< HEAD
            p.name,
            p.profile_type,
=======
<<<<<<< HEAD
            p.name,
            p.profile_type,
=======
<<<<<<< HEAD
            p.name,
            p.profile_type,
=======
<<<<<<< HEAD
            csv_field(&p.name),
            csv_field(&p.profile_type),
=======
<<<<<<< HEAD
            csv_field(&p.name),
            csv_field(&p.profile_type),
=======
            p.name,
            p.profile_type,
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            fmt_invariant(p.thickness),
            fmt_invariant(p.length),
            p.qty
        ));
    }
    let mut out = vec![0xEF, 0xBB, 0xBF];
    out.extend_from_slice(sb.as_bytes());
    std::fs::write(path, out).map_err(|e| e.to_string())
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
/// CSV alanını gerekirse RFC-4180 biçiminde tırnaklar.
fn csv_field(s: &str) -> String {
    if s.chars().any(|c| matches!(c, ';' | ',' | '\t' | '"' | '\r' | '\n')) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

<<<<<<< HEAD
=======
=======
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
fn fmt_invariant(v: f64) -> String {
    // CultureInfo.InvariantCulture genel gösterimi ("1200", "1.5")
    let s = format!("{v}");
    if s.ends_with(".0") {
        s[..s.len() - 2].to_string()
    } else {
        s
    }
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
/// Windows-1254 (Türkçe) baytlarını UTF-8 metne çevirir. 0x00-0x7F ASCII ile aynıdır;
/// 0xA0-0xFF ISO-8859-1 ile aynıdır, yalnızca Türkçe'ye özgü 6 harf farklıdır
/// (Ğ ğ İ ş Ş ı); 0x80-0x9F aralığı ise Latin-1'in denetim karakterleri yerine
/// Windows'un kendi noktalama/sembol kümesini kullanır (Windows-1252 ile ortak).
/// Not: bayt değerini doğrudan kod noktası sayan eski kod ("byte as char") bu farkları
/// yok sayıp Türkçe harfleri bozuyordu; bu tablo gerçek CP1254 eşlemesini uygular.
fn decode_cp1254(bytes: &[u8]) -> String {
    const HIGH: [char; 32] = [
        '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
        '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
        '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
        '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
    ];
    bytes
        .iter()
        .map(|&b| match b {
            0x80..=0x9F => HIGH[(b - 0x80) as usize],
            0xD0 => 'Ğ',
            0xDD => 'İ',
            0xDE => 'Ş',
            0xF0 => 'ğ',
            0xFD => 'ı',
            0xFE => 'ş',
            _ => b as char, // 0x00-0x7F ve kalan 0xA0-0xFF: ISO-8859-1 ile birebir
        })
        .collect()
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
/// İlk veri satırından (tırnak içindekiler sayılmadan) CSV ayracını sezer: ';', '\t' veya ','.
fn sniff_sep(content: &str) -> char {
    for line in content.lines().take(3) {
        if line.trim().is_empty() {
            continue;
        }
        let mut in_q = false;
        let (mut n_semi, mut n_tab, mut n_comma) = (0_usize, 0_usize, 0_usize);
        for ch in line.chars() {
            match ch {
                '"' => in_q = !in_q,
                ';' if !in_q => n_semi += 1,
                '\t' if !in_q => n_tab += 1,
                ',' if !in_q => n_comma += 1,
                _ => {}
            }
        }
        if n_semi > 0 {
            return ';';
        }
        if n_tab > 0 {
            return '\t';
        }
        if n_comma > 0 {
            return ',';
        }
        break;
    }
    ';'
}

/// RFC-4180 uyumlu kayıt ayrıştırıcı (O2): tırnak içindeki ayraç, tırnak ve satır
/// sonu karakterleri alan parçası sayılır; «""» tek tırnağa iner. Alan içinde
/// satır sonu taşıyan kayıtlar bile doğru bölünür.
fn parse_records(content: &str, sep: char) -> Vec<Vec<String>> {
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = content.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c); // ayraç/satır sonu dahil her şey alana yazılır
            }
            continue;
        }
        match c {
            '"' => in_quotes = true, // açılış tırnağı alana yazılmaz
            c if c == sep => {
                record.push(field.trim().to_string());
                field.clear();
            }
            '\r' | '\n' => {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                if !field.is_empty() || !record.is_empty() {
                    record.push(field.trim().to_string());
                    records.push(std::mem::take(&mut record));
                    field.clear();
                }
            }
            c => field.push(c),
        }
    }
    if !field.is_empty() || !record.is_empty() {
        record.push(field.trim().to_string());
        records.push(record);
    }
    records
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
/// CSV'den parça listesi okur. Ayraç: ';' veya '\t' veya ','. Başlık/hatalı satırlar atlanır.
pub fn import_csv(path: &Path) -> Result<Vec<PartItem>, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    // UTF-8 BOM temizle
    let content = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        String::from_utf8_lossy(&bytes[3..]).into_owned()
    } else if let Ok(s) = String::from_utf8(bytes.clone()) {
        s
    } else {
<<<<<<< HEAD
        // Windows-1254 (Türkçe) fallback: Excel'in "CSV (ANSI)" olarak kaydettiği dosyalar.
        decode_cp1254(&bytes)
    };
=======
<<<<<<< HEAD
        // Windows-1254 (Türkçe) fallback: Excel'in "CSV (ANSI)" olarak kaydettiği dosyalar.
        decode_cp1254(&bytes)
    };
=======
<<<<<<< HEAD
        // Windows-1254 (Türkçe) fallback: Excel'in "CSV (ANSI)" olarak kaydettiği dosyalar.
        decode_cp1254(&bytes)
    };
=======
<<<<<<< HEAD
        // Windows-1254 (Türkçe) fallback: Excel'in "CSV (ANSI)" olarak kaydettiği dosyalar.
        decode_cp1254(&bytes)
    };
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
        // Windows-1254 (Türkçe) fallback: Excel'in "CSV (ANSI)" olarak kaydettiği dosyalar.
        decode_cp1254(&bytes)
    };
    let sep = sniff_sep(&content);
    let mut list = Vec::new();
    for c in parse_records(&content, sep) {
        if c.len() < 5 {
            continue;
        }
        let (Some(th), Some(len), Some(qty)) = (parse_num(&c[2]), parse_num(&c[3]), parse_num(&c[4])) else {
<<<<<<< HEAD
=======
=======
<<<<<<< HEAD
        // Windows-1254 (Türkçe) fallback: Excel'in "CSV (ANSI)" olarak kaydettiği dosyalar.
        decode_cp1254(&bytes)
=======
<<<<<<< HEAD
        // Windows-1254 (Türkçe) fallback: Excel'in "CSV (ANSI)" olarak kaydettiği dosyalar.
        decode_cp1254(&bytes)
=======
        // Windows-1254 / Latin5 fallback (Türkçe CSV'ler için kabaca)
        bytes.iter().map(|&b| b as char).collect()
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
    };
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    let mut list = Vec::new();
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let sep = if line.contains(';') {
            ';'
        } else if line.contains('\t') {
            '\t'
        } else {
            ','
        };
        let c: Vec<&str> = line.split(sep).collect();
        if c.len() < 5 {
            continue;
        }
        let (Some(th), Some(len), Some(qty)) = (parse_num(c[2]), parse_num(c[3]), parse_num(c[4])) else {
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
            continue; // başlık satırı veya hatalı satır
        };
        list.push(PartItem {
            name: c[0].trim().to_string(),
            profile_type: c[1].trim().to_string(),
            thickness: th,
            length: len,
<<<<<<< HEAD
            qty: qty.round() as i32,
=======
<<<<<<< HEAD
            qty: qty.round() as i32,
=======
<<<<<<< HEAD
            qty: qty.round() as i32,
=======
<<<<<<< HEAD
            qty: qty.round() as i32,
=======
<<<<<<< HEAD
            // H3: içe aktarılan adet üst sınırı (i32 doyması 2,1 milyar olurdu).
            qty: (qty.round().min(crate::models::QTY_MAX as f64)) as i32,
=======
<<<<<<< HEAD
            // H3: içe aktarılan adet üst sınırı (i32 doyması 2,1 milyar olurdu).
            qty: (qty.round().min(crate::models::QTY_MAX as f64)) as i32,
=======
            qty: qty.round() as i32,
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        });
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quote::QuoteInfo;

    #[test]
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    fn test_settings_profile_roundtrip() {
        let p = std::env::temp_dir().join("pn_test_settings_profile.json");
        let mut s = NestSettings::default();
        s.kerf = 2.5;
        s.trim_start = 15.0;
        s.trim_end = 20.0;
        s.default_stock_length = 5800.0;
        s.multiplier = 3;
        export_settings_profile(&p, &s).unwrap();
        let back = import_settings_profile(&p).unwrap();
        assert_eq!(back.kerf, 2.5);
        assert_eq!(back.trim_start, 15.0);
        assert_eq!(back.trim_end, 20.0);
        assert_eq!(back.default_stock_length, 5800.0);
        assert_eq!(back.multiplier, 3);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    fn test_json_roundtrip_pascal_case() {
        let d = ProjectData {
            parts: vec![PartItem {
                name: "A1".into(),
                profile_type: "20x10".into(),
                thickness: 1.5,
                length: 1200.0,
                qty: 4,
            }],
            settings: NestSettings::default(),
            quote: QuoteInfo::default(),
            ..Default::default()
        };
        let j = to_json(&d);
        assert!(j.contains("\"Name\""));
        assert!(j.contains("\"ProfileType\""));
        assert!(j.contains("\"DefaultStockLength\""));
        let d2 = from_json(&j);
        assert_eq!(d2.parts.len(), 1);
        assert_eq!(d2.parts[0].name, "A1");
        assert_eq!(d2.settings.kerf, 3.0);
    }

    #[test]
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
    fn test_decode_cp1254() {
        // ASCII 'G' + Ÿ(0x9F) + Ğ(0xD0) İ(0xDD) Ş(0xDE) ğ(0xF0) ı(0xFD) ş(0xFE) ç(0xE7) ö(0xF6) ü(0xFC)
        let raw: Vec<u8> = vec![b'G', 0x9F, 0xD0, 0xDD, 0xDE, 0xF0, 0xFD, 0xFE, 0xE7, 0xF6, 0xFC];
        let s = decode_cp1254(&raw);
        assert_eq!(s, "GŸĞİŞğışçöü");
    }

    #[test]
    fn test_import_csv_cp1254_fallback() {
        // UTF-8 olmayan (CP1254) bir CSV dosyası: "Kiriş" adı ş=0xFE baytıyla kodlanmış.
        let p = std::env::temp_dir().join("pn_test_cp1254.csv");
        let mut bytes = b"Kiri".to_vec();
        bytes.push(0xFE); // ş
        bytes.extend_from_slice(b";20x10;2;850;6\n");
        std::fs::write(&p, &bytes).unwrap();
        let back = import_csv(&p).unwrap();
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].name, "Kiriş");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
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
=======
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    fn test_csv_roundtrip() {
        let parts = vec![
            PartItem { name: "A1".into(), profile_type: "20x10".into(), thickness: 1.5, length: 1200.0, qty: 4 },
            PartItem { name: "B".into(), profile_type: "40x40".into(), thickness: 2.0, length: 850.5, qty: 2 },
        ];
        let p = std::env::temp_dir().join("pn_test.csv");
        export_csv(&p, &parts).unwrap();
        let back = import_csv(&p).unwrap();
        assert_eq!(back.len(), 2);
        assert_eq!(back[0].length, 1200.0);
        assert_eq!(back[1].length, 850.5);
        assert_eq!(back[0].qty, 4);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn test_import_csv_header_skipped() {
        let p = std::env::temp_dir().join("pn_test2.csv");
        std::fs::write(&p, "Ad;Profil;Kalinlik;Boy;Adet\nA1;20x10;2;1200;4\n").unwrap();
        let back = import_csv(&p).unwrap();
        assert_eq!(back.len(), 1);
        let _ = std::fs::remove_file(&p);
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
    fn test_load_corrupt_file_is_error() {
        // O3: kesik/geçersiz JSON sessizce boş proje olarak açılmamalı.
        let p = std::env::temp_dir().join("pn_corrupt.pnest");
        std::fs::write(&p, "{\"Parts\": [{\"Name\": \"A1\"").unwrap();
        assert!(load(&p).is_err());
        std::fs::write(&p, "bu bir json değil").unwrap();
        assert!(load(&p).is_err());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn test_load_strips_bom() {
        // C#/Windows editörlerinin bıraktığı UTF-8 BOM dosyayı bozmamalı.
        let p = std::env::temp_dir().join("pn_bom.pnest");
        let mut bytes: Vec<u8> = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(b"{\"Parts\":[],\"Stocks\":[],\"Settings\":{\"Kerf\":3.5}}");
        std::fs::write(&p, bytes).unwrap();
        let d = load(&p).unwrap();
        assert_eq!(d.settings.kerf, 3.5);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn test_load_clamps_huge_qty() {
        // H3: elle şişirilmiş .pnest dosyasındaki dev adet sınıra kırpılmalı.
        let p = std::env::temp_dir().join("pn_bigqty.pnest");
        std::fs::write(
            &p,
            r#"{"Parts":[{"Name":"A1","ProfileType":"20x10","Thickness":2,"Length":1200,"Qty":999999999999}]}"#,
        )
        .unwrap();
        let d = load(&p).unwrap();
        assert_eq!(d.parts[0].qty, crate::models::QTY_MAX);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn test_csv_special_chars_roundtrip() {
        // O2: ayraç, tırnak ve satır sonu içeren adlar RFC-4180 kaçışlamasıyla
        // kaydedilip geri okunabilmeli (eski kod «Kapak;Ozel» adını bozuyordu).
        let parts = vec![
            PartItem { name: "Kapak;Ozel".into(), profile_type: "20x10".into(), thickness: 2.0, length: 850.0, qty: 3 },
            PartItem { name: "Oem\"X".into(), profile_type: "20x10".into(), thickness: 2.0, length: 850.0, qty: 2 },
            PartItem { name: "Sıra 1, çift".into(), profile_type: "40x40".into(), thickness: 2.0, length: 700.0, qty: 1 },
        ];
        let p = std::env::temp_dir().join("pn_test_ozel.csv");
        export_csv(&p, &parts).unwrap();
        let back = import_csv(&p).unwrap();
        assert_eq!(back.len(), 3);
        assert_eq!(back[0].name, "Kapak;Ozel");
        assert_eq!(back[1].name, "Oem\"X");
        assert_eq!(back[2].name, "Sıra 1, çift");
        assert_eq!(back[0].qty, 3);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn test_import_csv_quoted_comma_separated() {
        // Virgül ayraçlı + tırnaklı alan içeren (başka araçlardan gelen) dosya.
        let p = std::env::temp_dir().join("pn_test_comma.csv");
        std::fs::write(&p, "\"Ad, Kısa\",\"20x10\",2,850,6\n").unwrap();
        let back = import_csv(&p).unwrap();
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].name, "Ad, Kısa");
        assert_eq!(back[0].profile_type, "20x10");
        assert_eq!(back[0].thickness, 2.0);
        assert_eq!(back[0].length, 850.0);
        assert_eq!(back[0].qty, 6);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn test_import_csv_qty_clamped() {
        // H3: CSV'den gelen dev adet sınıra kırpılmalı.
        let p = std::env::temp_dir().join("pn_test_qty.csv");
        std::fs::write(&p, "Ad;Profil;Kalinlik;Boy;Adet\nA1;20x10;2;1200;999999999999\n").unwrap();
        let back = import_csv(&p).unwrap();
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].qty, crate::models::QTY_MAX);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn test_import_csv_newline_in_quoted_field() {
        // Alan içinde satır sonu taşıyan kayıt tek parça olarak okunmalı.
        let p = std::env::temp_dir().join("pn_test_nl.csv");
        std::fs::write(&p, "\"Satır 1\nSatır 2\";20x10;2;850;1\n").unwrap();
        let back = import_csv(&p).unwrap();
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].name, "Satır 1\nSatır 2");
        assert_eq!(back[0].length, 850.0);
        let _ = std::fs::remove_file(&p);
    }
<<<<<<< HEAD
=======
=======
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
}

#[cfg(test)]
mod csharp_compat_tests {
    use super::*;

    /// C# WinForms sürümünün System.Text.Json ile kaydettiği .pnest dosyası biçimi
    /// (PascalCase, enum'lar sayı, girintili). Birebir örnek.
    /// Not: eski dosyalardaki "Offcuts" dizisi (artık stoğu kaldırıldı) yok sayılır —
    /// eski .pnest dosyaları aynen açılmaya devam eder.
    const CSHARP_PNEST: &str = r#"{
  "Parts": [
    {
      "Name": "Kolon A1",
      "ProfileType": "20x10",
      "Thickness": 1.5,
      "Length": 1200,
      "Qty": 4
    },
    {
      "Name": "Kiriş B2",
      "ProfileType": "40×40",
      "Thickness": 3,
      "Length": 2400.5,
      "Qty": 2
    }
  ],
  "Stocks": [
    {
      "ProfileType": "20x10",
      "Thickness": 1.5,
      "StockLength": 6000,
      "ExtraLengths": "6500;12000",
      "KgPerMeter": 1.27,
      "PricePerMeter": 95.5,
      "Kerf": 0
    }
  ],
  "Offcuts": [
    {
      "ProfileType": "20x10",
      "Thickness": 1.5,
      "Length": 850,
      "Qty": 2
    }
  ],
  "Report": {
    "Company": "Metal İş Ltd. Şti.",
    "CompanyAddress": "Organize Sanayi Bölgesi, 5. Cadde No:12",
    "CompanyPhone": "+90 212 000 00 00",
    "CompanyEmail": "info@firmam.com",
    "JobNo": "İş-2026-042",
    "Customer": "Yapı Market A.Ş.",
    "CustomerPhone": "+90 555 000 00 00",
    "CustomerEmail": "satinalma@musteri.com",
    "PreparedBy": "Ahmet Yılmaz",
    "Note": "Rapor notu",
    "LogoPath": "C:\\logo.png"
  },
  "Quote": {
    "QuoteNo": "TKF-2026-001",
    "ValidDays": 15,
    "Delivery": "3 hafta",
    "Payment": "Siparişte %50 peşin, kalan tutar teslimatta ödenir.",
    "Note": "Notlar",
    "Currency": "TL",
    "Supplier": 0,
    "Basis": 1,
    "MaterialMarkupPct": 10,
    "Method": 2,
    "CutMode": 1,
    "CutUnitPrice": 4.5,
    "LaserUnitPrice": 12,
    "MinCutCharge": 50,
    "DiscountPct": 5,
    "VatPct": 20,
    "Withholding": "5/10"
  },
  "Settings": {
    "Kerf": 3.5,
    "TrimStart": 10,
    "TrimEnd": 20,
    "DefaultStockLength": 6000,
    "Multiplier": 2,
    "Optimize": true,
    "MinOffcut": 250
  }
}"#;

    #[test]
    fn test_load_csharp_pnest_file() {
        let d = from_json(CSHARP_PNEST);
        assert_eq!(d.parts.len(), 2);
        assert_eq!(d.parts[0].name, "Kolon A1");
        assert_eq!(d.parts[1].profile_type, "40×40");
        assert_eq!(d.stocks[0].extra_lengths, "6500;12000");
        assert_eq!(d.stocks[0].kg_per_meter, 1.27);
        assert_eq!(d.report.company, "Metal İş Ltd. Şti.");
        assert_eq!(d.report.customer_email, "satinalma@musteri.com");
        // enum'lar sayı olarak: Supplier=0 (Company), Basis=1 (PartsOnly), Method=2 (Both), CutMode=1 (PerMeter)
        assert_eq!(d.quote.supplier, crate::quote::MaterialSupplier::Company);
        assert_eq!(d.quote.basis, crate::quote::MaterialBasis::PartsOnly);
        assert_eq!(d.quote.method, crate::quote::CutMethod::Both);
        assert_eq!(d.quote.cut_mode, crate::quote::CutPricing::PerMeter);
        assert_eq!(d.quote.withholding, "5/10");
        assert_eq!(d.settings.kerf, 3.5);
        assert_eq!(d.settings.multiplier, 2);
        assert_eq!(d.settings.trim_start, 10.0);
    }

    #[test]
    fn test_rust_output_readable_by_csharp_shape() {
        // Rust tarafında kaydedilen JSON, C# tarafının beklediği PascalCase alan adlarını içermeli
        let d = ProjectData {
            parts: vec![PartItem { name: "A".into(), profile_type: "20x10".into(), thickness: 2.0, length: 1000.0, qty: 1 }],
            stocks: vec![StockSetting::default()],
            report: ReportInfo::default(),
            settings: NestSettings::default(),
            quote: QuoteInfo::default(),
        };
        let j = to_json(&d);
        for key in [
            "\"Parts\"", "\"Stocks\"", "\"Report\"", "\"Quote\"", "\"Settings\"",
            "\"Name\"", "\"ProfileType\"", "\"Thickness\"", "\"Length\"", "\"Qty\"",
            "\"StockLength\"", "\"ExtraLengths\"", "\"KgPerMeter\"", "\"PricePerMeter\"", "\"Kerf\"",
            "\"QuoteNo\"", "\"ValidDays\"", "\"Currency\"", "\"Supplier\"", "\"Basis\"",
            "\"Method\"", "\"CutMode\"", "\"CutUnitPrice\"", "\"LaserUnitPrice\"", "\"MinCutCharge\"",
            "\"DiscountPct\"", "\"VatPct\"", "\"Withholding\"", "\"DefaultStockLength\"",
            "\"Multiplier\"", "\"Optimize\"", "\"MinOffcut\"", "\"Company\"", "\"JobNo\"",
        ] {
            assert!(j.contains(key), "JSON'da {key} eksik (C# uyumsuz)");
        }
        // boş alanlar da yazılmalı (C# System.Text.Json tüm özellikleri yazar)
        assert!(j.contains("\"CompanyAddress\""));
    }

    #[test]
    fn test_partial_json_defaults() {
        // Eksik alanlı (eski sürüm) dosya yüklenirse varsayılanlar dolmalı
        let partial = r#"{"Parts":[{"Name":"X","ProfileType":"20x10","Thickness":2,"Length":500,"Qty":1}]}"#;
        let d = from_json(partial);
        assert_eq!(d.parts.len(), 1);
        assert_eq!(d.settings.kerf, 3.0);
        assert_eq!(d.settings.default_stock_length, 6000.0);
        assert_eq!(d.quote.vat_pct, 20.0);
        assert_eq!(d.quote.currency, "TL");
    }
}
