//! Excel (.xlsx) çıktı/iş girişi — C# ExcelExporter.cs karşılığı.
//! Yazma: rust_xlsxwriter, Okuma: calamine.

use crate::fmt::{fmt_n, parse_num};
use crate::models::{GroupResult, NestSettings, PartItem, ReportInfo};
use calamine::{open_workbook, DataType, Reader, Xlsx};
use rust_xlsxwriter::{Format, Workbook};
use std::path::Path;

/// Başlık stili: kalın, beyaz, koyu lacivert zemin (C# HeaderColor #1E293B).
fn header_format() -> Format {
    Format::new()
        .set_bold()
        .set_font_color(rust_xlsxwriter::Color::White)
        .set_background_color(rust_xlsxwriter::Color::RGB(0x1E293B))
}

fn bold_format() -> Format {
    Format::new().set_bold()
}

fn title_format() -> Format {
    Format::new().set_bold().set_font_size(14)
}

/// İlk sayfadan parça listesini okur. Sütunlar: Ad, Profil, Kalınlık, Boy, Adet.
pub fn import_parts(path: &Path) -> Result<Vec<PartItem>, String> {
    let mut wb = open_workbook::<Xlsx<std::io::BufReader<std::fs::File>>, _>(path)
        .map_err(|e| format!("{e}"))?;
    let range = wb
        .worksheet_range_at(0)
        .ok_or(crate::i18n::t("İlk sayfa bulunamadı"))?
        .map_err(|e| e.to_string())?;

    let mut list = Vec::new();
    for row in range.rows() {
        let cell_str = |i: usize| -> String {
            row.get(i)
                .map(|c| match c {
                    calamine::Data::String(s) => s.clone(),
                    calamine::Data::Float(f) => fmt_num(*f),
                    calamine::Data::Int(i) => i.to_string(),
                    other => other.to_string(),
                })
                .unwrap_or_default()
        };
        let th = row.get(2).and_then(|c| c.as_f64()).or_else(|| parse_num(&cell_str(2)));
        let len = row.get(3).and_then(|c| c.as_f64()).or_else(|| parse_num(&cell_str(3)));
        let q = row.get(4).and_then(|c| c.as_f64()).or_else(|| parse_num(&cell_str(4)));
        let (Some(th), Some(len), Some(q)) = (th, len, q) else {
            continue; // başlık satırı veya hatalı satır
        };
        if len <= 0.0 || q < 1.0 {
            continue;
        }
        list.push(PartItem {
            name: cell_str(0).trim().to_string(),
            profile_type: cell_str(1).trim().to_string(),
            thickness: th,
            length: len,
<<<<<<< HEAD
            qty: q.round() as i32,
=======
<<<<<<< HEAD
            qty: q.round() as i32,
=======
<<<<<<< HEAD
            qty: q.round() as i32,
=======
<<<<<<< HEAD
            qty: q.round() as i32,
=======
<<<<<<< HEAD
            // H3: içe aktarılan adet üst sınırı (i32 doyması 2,1 milyar olurdu).
            qty: (q.round().min(crate::models::QTY_MAX as f64)) as i32,
=======
<<<<<<< HEAD
            // H3: içe aktarılan adet üst sınırı (i32 doyması 2,1 milyar olurdu).
            qty: (q.round().min(crate::models::QTY_MAX as f64)) as i32,
=======
            qty: q.round() as i32,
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

fn fmt_num(f: f64) -> String {
    let s = format!("{f}");
    if s.ends_with(".0") {
        s[..s.len() - 2].to_string()
    } else {
        s
    }
}

/// Kesim planını Excel (.xlsx) olarak yazar: Özet, Kesim Planı ve Parça Listesi sayfaları.
pub fn export(
    path: &Path,
    results: &[GroupResult],
    parts: &[PartItem],
    s: &NestSettings,
    info: &ReportInfo,
) -> Result<(), String> {
    let mut wb = Workbook::new();

    // ---------------- Özet
    let ws = wb.add_worksheet().set_name(crate::i18n::t("Özet")).map_err(|e| e.to_string())?;
    let hf = header_format();
    let bf = bold_format();
    let tf = title_format();
    let mut r = 0_u32;
    let title = if info.company.trim().is_empty() {
        crate::i18n::t("Profil Kesim Planı").to_string()
    } else {
        crate::tfmt!("{} – Profil Kesim Planı", "{} – Profile Cutting Plan", info.company)
    };
    ws.write(r, 0, &title).map_err(|e| e.to_string())?;
    ws.set_cell_format(r, 0, &tf).map_err(|e| e.to_string())?;
    r += 1;
    ws.write(
        r,
        0,
                    crate::tfmt!("İş No: {}    Müşteri: {}    Hazırlayan: {}    Tarih: {}", "Job No: {}    Customer: {}    Prepared by: {}    Date: {}",
            info.job_no,
            info.customer,
            info.prepared_by,
            crate::util::today_str()
        ),
    )
    .map_err(|e| e.to_string())?;
    r += 1;
    ws.write(
        r,
        0,
                    crate::tfmt!("Kerf: {} mm    Baş kırpma: {} mm    Son kırpma: {} mm{}", "Kerf: {} mm    Head trim: {} mm    Tail trim: {} mm{}",
            fmt_n(s.kerf),
            fmt_n(s.trim_start),
            fmt_n(s.trim_end),
            if s.multiplier > 1 { crate::tfmt!("    Üretim adedi: {} set", "    Production qty: {} sets", s.multiplier) } else { String::new() }
        ),
    )
    .map_err(|e| e.to_string())?;
    r += 2;

    let heads = [
        crate::i18n::t("Profil cinsi"),
        crate::i18n::t("Kalınlık (mm)"),
        crate::i18n::t("Stok boyları (mm)"),
        crate::i18n::t("Boy Profil adedi"),
        crate::i18n::t("Parça adedi"),
        crate::i18n::t("Parça toplamı (mm)"),
        crate::i18n::t("Fire (mm)"),
        crate::i18n::t("Fire %"),
        crate::i18n::t("Stok (kg)"),
        crate::i18n::t("Malzeme maliyeti (TL)"),
        crate::i18n::t("Fire (kg)"),
        crate::i18n::t("Fire maliyeti (TL)"),
    ];
    for (c, h) in heads.iter().enumerate() {
        ws.write_with_format(r, c as u16, h, &hf).map_err(|e| e.to_string())?;
    }
    r += 1;
    let head_row = r;
    for g in results {
        let mut c = 0_u16;
        ws.write(r, c, &g.profile_type).map_err(|e| e.to_string())?;
        c += 1;
        ws.write(r, c, g.thickness).map_err(|e| e.to_string())?;
        c += 1;
        ws.write(r, c, &g.stock_length_text()).map_err(|e| e.to_string())?;
        c += 1;
        ws.write(r, c, g.bar_count() as f64).map_err(|e| e.to_string())?;
        c += 1;
        ws.write(r, c, g.piece_count() as f64).map_err(|e| e.to_string())?;
        c += 1;
        ws.write(r, c, round1(g.parts_length())).map_err(|e| e.to_string())?;
        c += 1;
        ws.write(r, c, round1(g.waste_length())).map_err(|e| e.to_string())?;
        c += 1;
        ws.write(r, c, round2(g.waste_percent())).map_err(|e| e.to_string())?;
        c += 1;
        ws.write(r, c, round2(g.stock_kg())).map_err(|e| e.to_string())?;
        c += 1;
        ws.write(r, c, round2(g.stock_cost())).map_err(|e| e.to_string())?;
        c += 1;
        ws.write(r, c, round2(g.waste_kg())).map_err(|e| e.to_string())?;
        c += 1;
        ws.write(r, c, round2(g.waste_cost())).map_err(|e| e.to_string())?;
        let _ = c;
        r += 1;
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
    // TOPLAM satırı: değerler doğrudan kalın biçimle yazılır. (H1: değer yazıp
    // ardından write_with_format ile boş metin yazan eski döngü, rust_xlsxwriter'da
    // aynı hücreye ikinci yazma ilk değeri sildiği için satırı tamamen boşaltıyordu.)
    let sum_bar: f64 = results.iter().map(|g| g.bar_count()).sum::<usize>() as f64;
    let sum_piece: f64 = results.iter().map(|g| g.piece_count()).sum::<usize>() as f64;
    ws.write_with_format(r, 0, "TOPLAM", &bf).map_err(|e| e.to_string())?;
    ws.write_with_format(r, 3, sum_bar, &bf).map_err(|e| e.to_string())?;
    ws.write_with_format(r, 4, sum_piece, &bf).map_err(|e| e.to_string())?;
    ws.write_with_format(r, 9, round2(results.iter().map(|g| g.stock_cost()).sum()), &bf).map_err(|e| e.to_string())?;
    ws.write_with_format(r, 11, round2(results.iter().map(|g| g.waste_cost()).sum()), &bf).map_err(|e| e.to_string())?;
<<<<<<< HEAD
=======
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    ws.write_with_format(r, 0, "TOPLAM", &bf).map_err(|e| e.to_string())?;
    ws.write(r, 3, results.iter().map(|g| g.bar_count()).sum::<usize>() as f64).map_err(|e| e.to_string())?;
    ws.write(r, 4, results.iter().map(|g| g.piece_count()).sum::<usize>() as f64).map_err(|e| e.to_string())?;
    ws.write(r, 9, round2(results.iter().map(|g| g.stock_cost()).sum())).map_err(|e| e.to_string())?;
    ws.write(r, 11, round2(results.iter().map(|g| g.waste_cost()).sum())).map_err(|e| e.to_string())?;
    for col in 0..heads.len() as u16 {
        ws.write_with_format(r, col, "", &bf).ok();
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
    let _ = head_row;
    ws.autofit();

    // ---------------- Kesim planı
    let wp = wb.add_worksheet().set_name(crate::i18n::t("Kesim Planı")).map_err(|e| e.to_string())?;
    let ph = [crate::i18n::t("Profil cinsi"), crate::i18n::t("Kalınlık (mm)"), crate::i18n::t("Sıra"), crate::i18n::t("Aynı plan adedi"), crate::i18n::t("Stok boyu (mm)"), crate::i18n::t("Parçalar"), crate::i18n::t("Kullanılan (mm)"), crate::i18n::t("Kalan (mm)")];
    for (c, h) in ph.iter().enumerate() {
        wp.write_with_format(0, c as u16, h, &hf).map_err(|e| e.to_string())?;
    }
    let mut pr = 1_u32;
    for g in results {
        for row in g.patterns() {
            let mut c = 0_u16;
            wp.write(pr, c, &g.profile_type).map_err(|e| e.to_string())?;
            c += 1;
            wp.write(pr, c, g.thickness).map_err(|e| e.to_string())?;
            c += 1;
            wp.write(pr, c, if row.count > 1 { format!("{}–{}", row.first, row.last) } else { format!("{}", row.first) })
                .map_err(|e| e.to_string())?;
            c += 1;
            wp.write(pr, c, row.count as f64).map_err(|e| e.to_string())?;
            c += 1;
            wp.write(pr, c, row.bar.stock_length).map_err(|e| e.to_string())?;
            c += 1;
            wp.write(pr, c, &row.bar.summary()).map_err(|e| e.to_string())?;
            c += 1;
            wp.write(pr, c, round1(row.bar.used())).map_err(|e| e.to_string())?;
            c += 1;
            wp.write(pr, c, round1(row.bar.free())).map_err(|e| e.to_string())?;
            let _ = c;
            pr += 1;
        }
    }
    wp.autofit();

    // ---------------- Parça listesi
    let wl = wb.add_worksheet().set_name(crate::i18n::t("Parça Listesi")).map_err(|e| e.to_string())?;
    let lh = [crate::i18n::t("Parça adı"), crate::i18n::t("Profil cinsi"), crate::i18n::t("Kalınlık (mm)"), crate::i18n::t("Boy (mm)"), crate::i18n::t("Adet"), crate::i18n::t("Toplam boy (mm)")];
    for (c, h) in lh.iter().enumerate() {
        wl.write_with_format(0, c as u16, h, &hf).map_err(|e| e.to_string())?;
    }
    let mut lr = 1_u32;
    for p in parts {
        wl.write(lr, 0, &p.name).map_err(|e| e.to_string())?;
        wl.write(lr, 1, &p.profile_type).map_err(|e| e.to_string())?;
        wl.write(lr, 2, p.thickness).map_err(|e| e.to_string())?;
        wl.write(lr, 3, p.length).map_err(|e| e.to_string())?;
        wl.write(lr, 4, p.qty as f64).map_err(|e| e.to_string())?;
        wl.write(lr, 5, p.total_length()).map_err(|e| e.to_string())?;
        lr += 1;
    }
    wl.autofit();

    wb.save(path).map_err(|e| e.to_string())
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine;
    use crate::models::StockSetting;

    #[test]
    fn test_excel_roundtrip() {
        let parts = vec![
            PartItem { name: "A1".into(), profile_type: "20x10".into(), thickness: 2.0, length: 1200.0, qty: 4 },
            PartItem { name: "A2".into(), profile_type: "20x10".into(), thickness: 2.0, length: 850.0, qty: 6 },
        ];
        let stocks = vec![StockSetting { profile_type: "20x10".into(), thickness: 2.0, stock_length: 6000.0, ..Default::default() }];
        let results = engine::run(&parts, &stocks, &NestSettings::default());
        let p = std::env::temp_dir().join("pn_test.xlsx");
        export(&p, &results, &parts, &NestSettings::default(), &ReportInfo::default()).unwrap();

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
        // H1: Özet sayfasındaki TOPLAM satırı dolu gelmeli — eski hata, satırı
        // biçim döngüsü nedeniyle tamamen boşaltıyordu.
        let total_bar: usize = results.iter().map(|g| g.bar_count()).sum();
        let total_piece: usize = results.iter().map(|g| g.piece_count()).sum();
        {
            let mut wb = open_workbook::<Xlsx<std::io::BufReader<std::fs::File>>, _>(&p).unwrap();
            let range = wb.worksheet_range_at(0).unwrap().unwrap(); // 0 = Özet
            let mut found = false;
            for row in range.rows() {
                let label = row.first().and_then(|c| c.as_string());
                if label.as_deref() == Some("TOPLAM") {
                    found = true;
                    let bars = row.get(3).and_then(|c| c.as_f64());
                    let pieces = row.get(4).and_then(|c| c.as_f64());
                    assert_eq!(bars, Some(total_bar as f64), "TOPLAM satırındaki Boy Profil adedi boş/yanlış");
                    assert_eq!(pieces, Some(total_piece as f64), "TOPLAM satırındaki parça adedi boş/yanlış");
                    assert!(total_bar > 0 && total_piece > 0);
                }
            }
            assert!(found, "Özet sayfasında TOPLAM satırı bulunamadı");
        }

        // Özet sayfası ilk sırada; Parça Listesi 3. sayfada → import ilk sayfadan okur (başlık atlanır)
        assert!(results.len() >= 1);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn test_excel_import_qty_clamped() {
        // H3: dev adet hücresi içe aktarımda QTY_MAX'a kırpılmalı; i32'ye
        // dönüşümde 2.147.483.647'de sessizce doymamalı.
        let p = std::env::temp_dir().join("pn_test_qty.xlsx");
        let mut wb = Workbook::new();
        let ws = wb.add_worksheet();
        let _ = ws.write_string(0, 0, "Ad");
        let _ = ws.write_string(0, 1, "Profil");
        let _ = ws.write_string(0, 2, "Kalinlik");
        let _ = ws.write_string(0, 3, "Boy");
        let _ = ws.write_string(0, 4, "Adet");
        let _ = ws.write_string(1, 0, "A1");
        let _ = ws.write_string(1, 1, "20x10");
        let _ = ws.write_number(1, 2, 2.0);
        let _ = ws.write_number(1, 3, 1200.0);
        let _ = ws.write_number(1, 4, 99_999_999_999.0);
        wb.save(&p).unwrap();
        let imported = import_parts(&p).unwrap();
        assert_eq!(imported.len(), 1);
        assert_eq!(imported[0].qty, crate::models::QTY_MAX);
<<<<<<< HEAD
=======
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        let imported = import_parts(&p).unwrap();
        // Özet sayfası ilk sırada; Parça Listesi 3. sayfada → import ilk sayfadan okur (başlık atlanır)
        assert!(results.len() >= 1);
        let _ = imported;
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
        let _ = std::fs::remove_file(&p);
    }
}
