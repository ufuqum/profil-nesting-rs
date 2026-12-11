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

pub fn save(path: &Path, data: &ProjectData) -> Result<(), String> {
    let json = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

pub fn load(path: &Path) -> Result<ProjectData, String> {
    let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&txt)
        .map_err(|e| format!("{e}"))
        .or_else(|_| Ok(from_json(&txt)))
}

/// Parça listesini CSV'ye yazar (UTF-8 BOM ile, ';' ayracı).
pub fn export_csv(path: &Path, parts: &[PartItem]) -> Result<(), String> {
    let mut sb = String::new();
    sb.push_str("Ad;Profil;Kalinlik;Boy;Adet\n");
    for p in parts {
        sb.push_str(&format!(
            "{};{};{};{};{}\n",
            p.name,
            p.profile_type,
            fmt_invariant(p.thickness),
            fmt_invariant(p.length),
            p.qty
        ));
    }
    let mut out = vec![0xEF, 0xBB, 0xBF];
    out.extend_from_slice(sb.as_bytes());
    std::fs::write(path, out).map_err(|e| e.to_string())
}

fn fmt_invariant(v: f64) -> String {
    // CultureInfo.InvariantCulture genel gösterimi ("1200", "1.5")
    let s = format!("{v}");
    if s.ends_with(".0") {
        s[..s.len() - 2].to_string()
    } else {
        s
    }
}

/// CSV'den parça listesi okur. Ayraç: ';' veya '\t' veya ','. Başlık/hatalı satırlar atlanır.
pub fn import_csv(path: &Path) -> Result<Vec<PartItem>, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    // UTF-8 BOM temizle
    let content = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        String::from_utf8_lossy(&bytes[3..]).into_owned()
    } else if let Ok(s) = String::from_utf8(bytes.clone()) {
        s
    } else {
        // Windows-1254 / Latin5 fallback (Türkçe CSV'ler için kabaca)
        bytes.iter().map(|&b| b as char).collect()
    };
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
            continue; // başlık satırı veya hatalı satır
        };
        list.push(PartItem {
            name: c[0].trim().to_string(),
            profile_type: c[1].trim().to_string(),
            thickness: th,
            length: len,
            qty: qty.round() as i32,
        });
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quote::QuoteInfo;

    #[test]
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
