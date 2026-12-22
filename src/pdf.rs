//! PDF üretimi — C# PdfExporter / CutSheetExporter / QuoteExporter karşılığı.
//! printpdf 0.13 üzerine, PDFsharp'ın TopLeft metin modelini taklit eden küçük bir
//! çizim katmanı kurar; metin ölçümü fontdue ile yapılır (Liberation Sans = Arial
//! metrik uyumlu, gömülür). Layout koordinatları nokta (pt) cinsindendir, üst-sol
//! köşe orijinlidir (C# XGraphics ile aynı).

use crate::fmt::{fmt_n, fmt_n1, fmt_n2};
use crate::fonts;
use crate::models::{Bar, ColorMap, CutPiece, GroupResult, NestSettings, ReportInfo};
use crate::quote::{QuoteInfo, MaterialSupplier, PriceMode, QuoteResult, RoundMode};
use printpdf::*;
use std::collections::HashMap;
use std::path::Path;

/// pt ↔ renk yardımcıları
fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(Rgb::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, None))
}

#[derive(Clone, Copy, PartialEq)]
pub enum F {
    Regular,
    Bold,
}

struct Fonts {
    reg_id: FontId,
    bold_id: FontId,
    freg: fontdue::Font,
    fbold: fontdue::Font,
}

impl Fonts {
    /// fontdue ölçüm fontlarını yükler, TTF'leri VERİLEN dokümana gömer.
    fn load_into(doc: &mut PdfDocument) -> Result<Self, String> {
<<<<<<< HEAD
        let (reg_ttf, bold_ttf) = fonts::pair()?;
=======
<<<<<<< HEAD
        let (reg_ttf, bold_ttf) = fonts::pair()?;
=======
<<<<<<< HEAD
        let (reg_ttf, bold_ttf) = fonts::pair()?;
=======
<<<<<<< HEAD
        let (reg_ttf, bold_ttf) = fonts::pair()?;
=======
<<<<<<< HEAD
        let (reg_ttf, bold_ttf) = fonts::pair()?;
=======
<<<<<<< HEAD
        let (reg_ttf, bold_ttf) = fonts::pair()?;
=======
<<<<<<< HEAD
        let (reg_ttf, bold_ttf) = fonts::pair()?;
=======
<<<<<<< HEAD
        let (reg_ttf, bold_ttf) = fonts::pair()?;
=======
        let (reg_ttf, bold_ttf) = fonts::pair();
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        let freg = fontdue::Font::from_bytes(
            reg_ttf,
            fontdue::FontSettings {
                collection_index: 0,
                scale: 48.0,
                load_substitutions: true,
            },
        )
        .map_err(|e| e.to_string())?;
        let fbold = fontdue::Font::from_bytes(
            bold_ttf,
            fontdue::FontSettings {
                collection_index: 0,
                scale: 48.0,
                load_substitutions: true,
            },
        )
        .map_err(|e| e.to_string())?;
        let mut warn: Vec<PdfFontParseWarning> = Vec::new();
        let reg_id_font = ParsedFont::from_bytes(reg_ttf, 0, &mut warn).ok_or("regular font parse")?;
        let bold_id_font = ParsedFont::from_bytes(bold_ttf, 0, &mut warn).ok_or("bold font parse")?;
        let reg_id = doc.add_font(&reg_id_font);
        let bold_id = doc.add_font(&bold_id_font);
        Ok(Self { reg_id, bold_id, freg, fbold })
    }
}

/// PDFsharp'ın XGraphics modelini taklit eden çizim katmanı.
pub struct PdfDoc {
    doc: PdfDocument,
    fonts: Fonts,
    ops: Vec<Op>,
    pages: Vec<PdfPage>,
    /// Sayfa genişliği (pt)
    pub w: f32,
    /// Sayfa yüksekliği (pt)
    pub h: f32,
    /// Sayfa boyutu (mm)
    pw_mm: f32,
    ph_mm: f32,
    /// İmleç y (üst-sol ölçüsü, pt)
    pub y: f32,
    pub m: f32,
    page_count: usize,
    image_cache: HashMap<String, (XObjectId, usize, usize)>,
    title: String,
}

impl PdfDoc {
    pub fn new(title: impl Into<String>, landscape: bool) -> Result<Self, String> {
        let (w, h, pw_mm, ph_mm) = if landscape {
            (841.89_f32, 595.28_f32, 297.0_f32, 210.0_f32)
        } else {
            (595.28_f32, 841.89_f32, 210.0_f32, 297.0_f32)
        };
        let title = title.into();
        let mut doc = PdfDocument::new(&title);
        let fonts = Fonts::load_into(&mut doc)?;
        Ok(Self {
            doc,
            fonts,
            ops: Vec::new(),
            pages: Vec::new(),
            w,
            h,
            pw_mm,
            ph_mm,
            y: 0.0,
            m: 36.0,
            page_count: 0,
            image_cache: HashMap::new(),
            title: title.to_string(),
        })
    }

    /// Yeni sayfa; alt bilgi çizgisini ve sayfa numarasını çizer.
    pub fn new_page(&mut self, footer_left: impl Into<String>) {
        // önceki sayfayı kaydet (C# NewPage her zaman yeni sayfa ekler)
        if self.page_count > 0 {
            let ops = std::mem::take(&mut self.ops);
            let (pw, ph) = (self.pw_mm, self.ph_mm);
            self.pages.push(PdfPage::new(Mm(pw), Mm(ph), ops));
        }
        self.page_count += 1;
        self.ops.clear();
        self.y = self.m;
        let m = self.m;
        let (w, h) = (self.w, self.h);
        self.line(m, h - 28.0, w - m, h - 28.0, rgb(205, 212, 225), 0.5);
        self.t(footer_left, F::Regular, 8.0, rgb(128, 128, 128), m, h - 24.0);
        let pn = crate::tfmt!("Sayfa {}", "Page {}", self.page_count);
        self.tr(&pn, F::Regular, 8.0, rgb(128, 128, 128), w - m, h - 24.0);
    }

    /// Yeterli boşluk yoksa yeni sayfa açar (C# Ensure karşılığı).
    pub fn ensure(&mut self, need_h: f32, footer_left: impl Into<String>) {
        if self.y + need_h > self.h - self.m - 8.0 {
            self.new_page(footer_left);
        }
    }

    pub fn finish(mut self, path: &Path) -> Result<(), String> {
        // son sayfayı kaydet
        let ops = std::mem::take(&mut self.ops);
        let (pw, ph) = (self.pw_mm, self.ph_mm);
        self.pages.push(PdfPage::new(Mm(pw), Mm(ph), ops));
        self.doc.metadata.info.document_title = self.title.clone();
        self.doc.with_pages(self.pages.clone());
        let mut warnings = Vec::new();
        let bytes = self.doc.save(&PdfSaveOptions::default(), &mut warnings);
        std::fs::write(path, bytes).map_err(|e| e.to_string())
    }

    // ------------------------------------------------------------ ölçüm
    pub fn measure(&self, s: impl Into<String>, f: F, size: f32) -> f32 {
        let s = s.into();
        let font = match f {
            F::Regular => &self.fonts.freg,
            F::Bold => &self.fonts.fbold,
        };
        let mut w = 0.0_f32;
        for ch in s.chars() {
            let m = font.metrics(ch, size);
            w += m.advance_width;
        }
        w
    }

    fn ascent(&self, f: F, size: f32) -> f32 {
        let font = match f {
            F::Regular => &self.fonts.freg,
            F::Bold => &self.fonts.fbold,
        };
        font.vertical_line_metrics(size).map(|l| l.ascent).unwrap_or(size * 0.9)
    }

    // ------------------------------------------------------------ metin
    /// PDFsharp DrawString(TopLeft) karşılığı: üst-sol köşe hizalı metin.
    pub fn t(&mut self, s: impl Into<String>, f: F, size: f32, col: Color, x: f32, y_top: f32) {
        let s = s.into();
        let font_id = match f {
            F::Regular => self.fonts.reg_id.clone(),
            F::Bold => self.fonts.bold_id.clone(),
        };
        let baseline = self.h - y_top - self.ascent(f, size);
        self.ops.push(Op::StartTextSection);
        self.ops.push(Op::SetTextCursor {
            pos: Point { x: Pt(x), y: Pt(baseline) },
        });
        self.ops.push(Op::SetFont { font: PdfFontHandle::External(font_id), size: Pt(size) });
        self.ops.push(Op::SetFillColor { col });
        self.ops.push(Op::ShowText { items: vec![TextItem::Text(s.to_string())] });
        self.ops.push(Op::EndTextSection);
    }

    /// Sağa hizalı metin (TopRight).
    pub fn tr(&mut self, s: impl Into<String>, f: F, size: f32, col: Color, right_x: f32, y_top: f32) {
        let s = s.into();
        let w = self.measure(&s, f, size);
        self.t(&s, f, size, col, right_x - w, y_top);
    }

    /// Yatay ortalanmış metin (TopCenter).
    pub fn tc(&mut self, s: impl Into<String>, f: F, size: f32, col: Color, cx: f32, y_top: f32) {
        let s = s.into();
        let w = self.measure(&s, f, size);
        self.t(&s, f, size, col, cx - w / 2.0, y_top);
    }

    // ------------------------------------------------------------ şekiller
    pub fn rect_fill(&mut self, x: f32, y_top: f32, w: f32, h: f32, col: Color) {
        self.ops.push(Op::SetFillColor { col });
        self.ops.push(Op::DrawRectangle {
            rectangle: Rect {
                x: Pt(x),
                y: Pt(self.h - y_top - h),
                width: Pt(w),
                height: Pt(h),
                mode: Some(PaintMode::Fill),
                winding_order: None,
            },
        });
    }

    pub fn rect_stroke(&mut self, x: f32, y_top: f32, w: f32, h: f32, col: Color, lw: f32) {
        self.ops.push(Op::SetOutlineColor { col });
        self.ops.push(Op::SetOutlineThickness { pt: Pt(lw) });
        self.ops.push(Op::DrawRectangle {
            rectangle: Rect {
                x: Pt(x),
                y: Pt(self.h - y_top - h),
                width: Pt(w),
                height: Pt(h),
                mode: Some(PaintMode::Stroke),
                winding_order: None,
            },
        });
    }

    pub fn rect_fill_stroke(&mut self, x: f32, y_top: f32, w: f32, h: f32, fill: Color, stroke: Color, lw: f32) {
        self.ops.push(Op::SetFillColor { col: fill });
        self.ops.push(Op::SetOutlineColor { col: stroke });
        self.ops.push(Op::SetOutlineThickness { pt: Pt(lw) });
        self.ops.push(Op::DrawRectangle {
            rectangle: Rect {
                x: Pt(x),
                y: Pt(self.h - y_top - h),
                width: Pt(w),
                height: Pt(h),
                mode: Some(PaintMode::FillStroke),
                winding_order: None,
            },
        });
    }

    pub fn line(&mut self, x1: f32, y1_top: f32, x2: f32, y2_top: f32, col: Color, lw: f32) {
        self.ops.push(Op::SetOutlineColor { col });
        self.ops.push(Op::SetOutlineThickness { pt: Pt(lw) });
        self.ops.push(Op::DrawLine {
            line: Line {
                points: vec![
                    LinePoint { p: Point { x: Pt(x1), y: Pt(self.h - y1_top) }, bezier: false },
                    LinePoint { p: Point { x: Pt(x2), y: Pt(self.h - y2_top) }, bezier: false },
                ],
                is_closed: false,
            },
        });
    }

    /// Logo çizer (PNG/JPG/BMP). Genişlik/yüksekliği verilen kutuya sığdırır; dönen değer
    /// çizilen logo yüksekliğidir. Hata olursa 0 döner.
    pub fn draw_image_file(&mut self, path: &str, x: f32, y_top: f32, max_w: f32, max_h: f32) -> f32 {
        let Ok(bytes) = std::fs::read(path) else { return 0.0 };
        let key = path.to_string();
        let (id, pw, ph) = if let Some(v) = self.image_cache.get(&key) {
            v.clone()
        } else {
            let mut warn = Vec::new();
            let raw = match RawImage::decode_from_bytes(&bytes, &mut warn) {
                Ok(r) => r,
                Err(_) => return 0.0,
            };
            let (pw, ph) = (raw.width as usize, raw.height as usize);
            let id = self.doc.add_image(&raw);
            self.image_cache.insert(key.clone(), (id.clone(), pw, ph));
            (id, pw, ph)
        };
        if pw == 0 || ph == 0 {
            return 0.0;
        }
        let ratio = (max_w / pw as f32).min(max_h / ph as f32);
        let _lw = pw as f32 * ratio;
        let lh = ph as f32 * ratio;
        let dpi = if lh > 0.0 { ph as f32 * 72.0 / lh } else { 300.0 };
        self.ops.push(Op::UseXobject {
            id,
            transform: XObjectTransform {
                translate_x: Some(Pt(x)),
                translate_y: Some(Pt(self.h - y_top - lh)),
                dpi: Some(dpi),
                ..Default::default()
            },
        });
        lh
    }

    /// Öğeleri verilen genişliğe sığdırarak satırlara böler (C# Wrap karşılığı).
    pub fn wrap_items(&self, items: &[String], sep: &str, f: F, size: f32, width: f32) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        let mut cur = String::new();
        for it in items {
            let trial = if cur.is_empty() { it.clone() } else { format!("{cur}{sep}{it}") };
            if !cur.is_empty() && self.measure(&trial, f, size) > width {
                lines.push(cur);
                cur = it.clone();
            } else {
                cur = trial;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        lines
    }

    /// Serbest metni kelimelere bölerek sarar (C# QuoteExporter.Wrap karşılığı).
    pub fn wrap_text(&self, text: impl Into<String>, f: F, size: f32, width: f32) -> Vec<String> {
        let text = text.into();
        let mut lines: Vec<String> = Vec::new();
        let mut cur = String::new();
        for word in text.split(' ').filter(|w| !w.is_empty()) {
            let trial = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if !cur.is_empty() && self.measure(&trial, f, size) > width {
                lines.push(cur);
                cur = word.to_string();
            } else {
                cur = trial;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        lines
    }

    /// Metni verilen genişliğe sığdırmak için kısaltır ("…" ekler).
    pub fn fit(&self, text: impl Into<String>, f: F, size: f32, width: f32) -> String {
        let text = text.into();
        if self.measure(&text, f, size) <= width {
            return text.to_string();
        }
        let mut t = text.to_string();
        while t.chars().count() > 1 && self.measure(&format!("{t}…"), f, size) > width {
            t.pop();
        }
        format!("{t}…")
    }
}

const NAVY: (u8, u8, u8) = (28, 40, 64);
const LIGHT: (u8, u8, u8) = (232, 237, 246);
const LINE_C: (u8, u8, u8) = (205, 212, 225);

fn c(t: (u8, u8, u8)) -> Color {
    rgb(t.0, t.1, t.2)
}

// ============================================================================
// 1) Kesim planı PDF'i (C# PdfExporter) — A4 yatay
// ============================================================================

/// Kesim planını A4 yatay PDF olarak yazar (Boy Profil, parça adı, boy, adet, maliyet bilgileriyle).
pub fn export_plan(
    path: &Path,
    results: &[GroupResult],
    s: &NestSettings,
    project_title: &str,
    info: &ReportInfo,
) -> Result<(), String> {
    let mut b = PdfDoc::new(project_title, true)?;
    b.m = 36.0;
    let foot = if info.company.trim().is_empty() {
        crate::i18n::t("Profil Kesim Planı").to_string()
    } else {
        crate::tfmt!("{}  •  Profil Kesim Planı", "{}  •  Profile Cutting Plan", info.company)
    };
    b.new_page(&foot);
    draw_plan_header(&mut b, s, project_title, info);
    draw_overview(&mut b, results, &foot);
    draw_cost_table(&mut b, results, &foot);

    let mut colors = ColorMap::default();
    for grp in results {
        b.new_page(&foot);
        draw_group(&mut b, grp, &foot, &mut colors);
    }
    b.finish(path)
}

fn draw_plan_header(b: &mut PdfDoc, s: &NestSettings, title: impl Into<String>, info: &ReportInfo) {
    let m = b.m;
    let w = b.w;
    let start_y = b.y;
    let mut logo_h = 0.0;
    if !info.logo_path.trim().is_empty() && Path::new(&info.logo_path).exists() {
        logo_h = b.draw_image_file(&info.logo_path, w - m - 140.0, b.y, 140.0, 56.0);
    }

    if !info.company.trim().is_empty() {
        b.t(&info.company, F::Bold, 10.5, rgb(105, 105, 105), m, b.y);
        b.y += 16.0;
    }
    b.t(title, F::Bold, 18.0, rgb(0, 0, 0), m, b.y);
    b.y += 28.0;

    let mut meta: Vec<String> = Vec::new();
    if !info.job_no.trim().is_empty() {
        meta.push(crate::tfmt!("İş No: {}", "Job No: {}", info.job_no));
    }
    if !info.customer.trim().is_empty() {
        meta.push(crate::tfmt!("Müşteri: {}", "Customer: {}", info.customer));
    }
    if !info.prepared_by.trim().is_empty() {
        meta.push(crate::tfmt!("Hazırlayan: {}", "Prepared by: {}", info.prepared_by));
    }
    meta.push(crate::tfmt!("Tarih: {}", "Date: {}", crate::util::now_str()));
    b.t(&meta.join("      "), F::Regular, 9.0, rgb(0, 0, 0), m, b.y);
    b.y += 16.0;
    let mut settings_line =         crate::tfmt!("Kerf: {} mm      Baş kırpma: {} mm      Son kırpma: {} mm", "Kerf: {} mm      Head trim: {} mm      Tail trim: {} mm",
        fmt_n(s.kerf),
        fmt_n(s.trim_start),
        fmt_n(s.trim_end)
    );
    if s.multiplier > 1 {
        settings_line += &crate::tfmt!("      Üretim adedi: {} set", "      Production qty: {} sets", s.multiplier);
    }
    b.t(&settings_line, F::Regular, 9.0, rgb(105, 105, 105), m, b.y);
    b.y += 16.0;

    if !info.note.trim().is_empty() {
        let words: Vec<String> = info
            .note
            .replace('\r', " ")
            .replace('\n', " ")
            .split(' ')
            .filter(|x| !x.is_empty())
            .map(|x| x.to_string())
            .collect();
        for ln in b.wrap_items(&words, " ", F::Regular, 8.0, w - 2.0 * m) {
            b.t(&ln, F::Regular, 8.0, rgb(105, 105, 105), m, b.y);
            b.y += 11.0;
        }
    }
    b.y = b.y.max(start_y + logo_h) + 12.0;
}

fn draw_table_header(b: &mut PdfDoc, heads: &[String], cx: &[f32]) {
    b.rect_fill(b.m, b.y, b.w - 2.0 * b.m, 18.0, c(NAVY));
    for (i, h) in heads.iter().enumerate() {
        b.t(h, F::Bold, 9.0, rgb(255, 255, 255), cx[i] + 4.0, b.y + 4.0);
    }
    b.y += 20.0;
}

fn draw_overview(b: &mut PdfDoc, results: &[GroupResult], foot: &str) {
    b.t(crate::i18n::t("GENEL ÖZET"), F::Bold, 10.5, rgb(0, 0, 0), b.m, b.y);
    b.y += 18.0;

    let m = b.m;
    let cx = [
        m,
        m + 105.0,
        m + 175.0,
        m + 262.0,
        m + 362.0,
        m + 482.0,
        m + 600.0,
    ];
    let heads = [
        crate::i18n::t("Profil cinsi"),
        crate::i18n::t("Kalınlık (mm)"),
        crate::i18n::t("Stok boyu (mm)"),
        crate::i18n::t("Boy Profil adedi"),
        crate::i18n::t("Parça adedi"),
        crate::i18n::t("Parça toplamı (mm)"),
        crate::i18n::t("Fire %"),
    ];
    draw_table_header(b, &heads, &cx);

    let (mut total_bars, mut total_pieces) = (0usize, 0usize);
    for (row, g) in results.iter().enumerate() {
        b.ensure(18.0, foot);
        if row % 2 == 1 {
            b.rect_fill(m, b.y, b.w - 2.0 * m, 17.0, rgb(244, 246, 251));
        }
        let v = [
            g.profile_type.clone(),
            fmt_n(g.thickness),
            g.stock_length_text(),
            g.bar_count().to_string(),
            g.piece_count().to_string(),
            fmt_n(g.parts_length()),
            fmt_n1(g.waste_percent()),
        ];
        for (i, s) in v.iter().enumerate() {
            b.t(s, F::Regular, 9.0, rgb(0, 0, 0), cx[i] + 4.0, b.y + 4.0);
        }
        b.y += 17.0;
        total_bars += g.bar_count();
        total_pieces += g.piece_count();
    }
    b.line(m, b.y + 1.0, b.w - m, b.y + 1.0, c(LINE_C), 0.8);
    b.y += 6.0;
    b.ensure(20.0, foot);
    let total_txt = crate::tfmt!("Toplam: {total_bars} Boy Profil, {total_pieces} parça", "Total: {total_bars} stock bars, {total_pieces} parts");
    b.t(&total_txt, F::Bold, 9.0, rgb(0, 0, 0), m, b.y);
    b.y += 24.0;
}

fn draw_cost_table(b: &mut PdfDoc, results: &[GroupResult], foot: &str) {
    if !results.iter().any(|g| g.has_cost()) {
        return;
    }
    b.ensure(60.0, foot);
    b.t(crate::i18n::t("MALİYET VE AĞIRLIK ÖZETİ"), F::Bold, 10.5, rgb(0, 0, 0), b.m, b.y);
    b.y += 18.0;
    let m = b.m;
    let cx = [
        m,
        m + 100.0,
        m + 165.0,
        m + 220.0,
        m + 305.0,
        m + 370.0,
        m + 440.0,
        m + 545.0,
        m + 615.0,
    ];
    let heads = [
        crate::i18n::t("Profil cinsi"),
        crate::i18n::t("Kalınlık"),
        "kg/m".to_string(),
        crate::i18n::t("Fiyat (TL/m)"),
        crate::i18n::t("Stok (m)"),
        crate::i18n::t("Stok (kg)"),
        crate::i18n::t("Malzeme (TL)"),
        crate::i18n::t("Fire (kg)"),
        crate::i18n::t("Fire (TL)"),
    ];
    draw_table_header(b, &heads, &cx);

    let (mut sum_kg, mut sum_cost, mut sum_waste_kg, mut sum_waste_cost) = (0.0, 0.0, 0.0, 0.0);
    for (row, g) in results.iter().filter(|g| g.has_cost()).enumerate() {
        b.ensure(18.0, foot);
        if row % 2 == 1 {
            b.rect_fill(m, b.y, b.w - 2.0 * m, 17.0, rgb(244, 246, 251));
        }
        let v = [
            g.profile_type.clone(),
            fmt_n(g.thickness),
            fmt_n(g.kg_per_meter),
            fmt_n2(g.price_per_meter),
            fmt_n2(g.total_stock() / 1000.0),
            fmt_n2(g.stock_kg()),
            fmt_n2(g.stock_cost()),
            fmt_n2(g.waste_kg()),
            fmt_n2(g.waste_cost()),
        ];
        for (i, s) in v.iter().enumerate() {
            b.t(s, F::Regular, 9.0, rgb(0, 0, 0), cx[i] + 4.0, b.y + 4.0);
        }
        b.y += 17.0;
        sum_kg += g.stock_kg();
        sum_cost += g.stock_cost();
        sum_waste_kg += g.waste_kg();
        sum_waste_cost += g.waste_cost();
    }
    b.line(m, b.y + 1.0, b.w - m, b.y + 1.0, c(LINE_C), 0.8);
    b.y += 6.0;
    b.ensure(20.0, foot);
    b.t(
        &            crate::tfmt!("Toplam malzeme: {} kg, {} TL      Toplam fire: {} kg, {} TL", "Total material: {} kg, {} TL      Total waste: {} kg, {} TL",
            fmt_n2(sum_kg),
            fmt_n2(sum_cost),
            fmt_n2(sum_waste_kg),
            fmt_n2(sum_waste_cost)
        ),
        F::Bold,
        9.0,
        rgb(0, 0, 0),
        m,
        b.y,
    );
    b.y += 22.0;
}

fn draw_group_header(b: &mut PdfDoc, grp: &GroupResult, cont: bool) {
    b.rect_fill(b.m, b.y, b.w - 2.0 * b.m, 22.0, c(NAVY));
    let mut title = grp.title();
    if cont {
        title += crate::i18n::t("   (devam)").as_str();
    }
    b.t(&title, F::Bold, 10.5, rgb(255, 255, 255), b.m + 8.0, b.y + 5.0);
    b.y += 30.0;
}

fn draw_group(b: &mut PdfDoc, grp: &GroupResult, foot: &str, colors: &mut ColorMap) {
    draw_group_header(b, grp, false);
    let m = b.m;
    let bar_w = b.w - 2.0 * m;
    let max_len = grp.bars.iter().map(|b| b.stock_length).fold(1.0_f64, f64::max).max(1.0);
    for row in grp.patterns() {
        let mut items = row.bar.summary_items();
        items.push(crate::tfmt!("Kalan: {} mm", "Remaining: {} mm", fmt_n(row.bar.free())));
        let lines = b.wrap_items(&items, "   •   ", F::Regular, 8.0, bar_w);
        let need = 16.0 + 30.0 + 4.0 + lines.len() as f32 * 11.0 + 10.0;
        if b.y + need > b.h - b.m - 8.0 {
            b.new_page(foot);
            draw_group_header(b, grp, true);
        }
        b.t(&row.label(), F::Bold, 9.0, rgb(0, 0, 0), m, b.y);
        b.y += 16.0;
        draw_bar(b, &row.bar, m, b.y, bar_w, 30.0, max_len, colors);
        b.y += 34.0;
        for ln in &lines {
            b.t(ln, F::Regular, 8.0, rgb(105, 105, 105), m, b.y);
            b.y += 11.0;
        }
        b.y += 10.0;
    }

    // Parça tablosu
    let summary = grp.part_summary();
    if b.y + 70.0 > b.h - b.m - 8.0 {
        b.new_page(foot);
        draw_group_header(b, grp, true);
    }
    b.t(crate::i18n::t("PARÇA LİSTESİ (yerleştirilen)"), F::Bold, 9.0, rgb(0, 0, 0), m, b.y);
    b.y += 16.0;
    let cx = [m, m + 220.0, m + 330.0];
    b.rect_fill(m, b.y, 420.0, 16.0, c(LIGHT));
    b.t(crate::i18n::t("Parça adı"), F::Bold, 9.0, rgb(0, 0, 0), cx[0] + 4.0, b.y + 3.0);
    b.t(crate::i18n::t("Uzunluk (mm)"), F::Bold, 9.0, rgb(0, 0, 0), cx[1] + 4.0, b.y + 3.0);
    b.t(crate::i18n::t("Adet"), F::Bold, 9.0, rgb(0, 0, 0), cx[2] + 4.0, b.y + 3.0);
    b.y += 18.0;
    for (r, p) in summary.iter().enumerate() {
        if b.y + 16.0 > b.h - b.m - 8.0 {
            b.new_page(foot);
            draw_group_header(b, grp, true);
        }
        if r % 2 == 1 {
            b.rect_fill(m, b.y, 420.0, 14.0, rgb(246, 248, 252));
        }
        b.t(&p.name, F::Regular, 9.0, rgb(0, 0, 0), cx[0] + 4.0, b.y + 2.0);
        b.t(&fmt_n(p.length), F::Regular, 9.0, rgb(0, 0, 0), cx[1] + 4.0, b.y + 2.0);
        b.t(&p.qty.to_string(), F::Regular, 9.0, rgb(0, 0, 0), cx[2] + 4.0, b.y + 2.0);
        b.y += 14.0;
    }
    b.y += 8.0;
    b.ensure(36.0, foot);
    let mut tot =         crate::tfmt!("Toplam parça: {}      Kullanılan Boy Profil: {}", "Total parts: {}      Stock bars used: {}",
        grp.piece_count(),
        grp.bar_count()
    );
    tot += &crate::tfmt!("      Fire: {} mm (%{})", "      Waste: {} mm ({})%", fmt_n(grp.waste_length()), fmt_n1(grp.waste_percent()));
    b.t(&tot, F::Bold, 9.0, rgb(0, 0, 0), m, b.y);
    b.y += 16.0;
    if grp.has_cost() {
        b.t(
            &                crate::tfmt!("Malzeme: {} kg, {} TL      Fire: {} kg, {} TL", "Material: {} kg, {} TL      Waste: {} kg, {} TL",
                fmt_n2(grp.stock_kg()),
                fmt_n2(grp.stock_cost()),
                fmt_n2(grp.waste_kg()),
                fmt_n2(grp.waste_cost())
            ),
            F::Regular,
            9.0,
            rgb(105, 105, 105),
            m,
            b.y,
        );
        b.y += 16.0;
    }

    if !grp.rejected.is_empty() {
        b.ensure(30.0, foot);
        let rej: Vec<String> = grp
            .rejected
            .iter()
            .map(|x| format!("{} {} mm", x.name, fmt_n(x.length)))
            .collect();
        b.t(
            &crate::tfmt!("SIĞMAYAN PARÇALAR: {}", "PARTS THAT DO NOT FIT: {}", rej.join(", ")),
            F::Bold,
            9.0,
            rgb(178, 34, 34),
            m,
            b.y,
        );
        b.y += 16.0;
    }
}

fn draw_bar(b: &mut PdfDoc, bar: &Bar, x: f32, y: f32, w: f32, h: f32, max_len: f64, colors: &mut ColorMap) {
    let sc = w / max_len as f32;
    let w = (bar.stock_length as f32 * sc).max(1.0);
    b.rect_fill(x, y, w, h, rgb(255, 255, 255));
    if bar.trim_start > 0.0 {
        b.rect_fill(x, y, (bar.trim_start as f32 * sc).max(0.0), h, rgb(190, 190, 190));
    }
    if bar.trim_end > 0.0 {
        b.rect_fill(x + w - (bar.trim_end as f32 * sc).max(0.0), y, (bar.trim_end as f32 * sc).max(0.0), h, rgb(190, 190, 190));
    }

    let mut pos = bar.trim_start;
    for (i, p) in bar.pieces.iter().enumerate() {
        let px = x + pos as f32 * sc;
        let pw = (p.length as f32 * sc).max(0.5);
        let cc = colors.get(&p.name);
        b.rect_fill_stroke(px, y, pw, h, rgb(cc.0, cc.1, cc.2), rgb(0, 0, 0), 0.5);

        let name = &p.name;
        let len = fmt_n(p.length);
        let nw = b.measure(name, F::Regular, 7.0);
        let lw = b.measure(&len, F::Regular, 7.0);
        if nw <= pw - 2.0 && lw <= pw - 2.0 {
            b.tc(name, F::Regular, 7.0, rgb(0, 0, 0), px + pw / 2.0, y + h / 2.0 - 9.0);
            b.tc(&len, F::Regular, 7.0, rgb(0, 0, 0), px + pw / 2.0, y + h / 2.0 + 1.0);
        } else if lw <= pw - 2.0 {
            b.tc(&len, F::Regular, 7.0, rgb(0, 0, 0), px + pw / 2.0, y + h / 2.0 - 4.0);
        }

        pos += p.length;
        if i < bar.pieces.len() - 1 {
            let kw = (bar.kerf as f32 * sc).max(0.8);
            b.rect_fill(x + pos as f32 * sc, y, kw, h, rgb(255, 0, 0));
            pos += bar.kerf;
        }
    }

    let fx = x + pos as f32 * sc;
    let fw = x + w - bar.trim_end as f32 * sc - fx;
    if fw > 1.0 {
        b.rect_fill_stroke(fx, y, fw, h, rgb(225, 225, 225), rgb(128, 128, 128), 0.5);
        let t = crate::tfmt!("Kalan {}", "Remaining {}", fmt_n(bar.free()));
        if b.measure(&t, F::Regular, 7.0) <= fw - 2.0 {
            b.tc(&t, F::Regular, 7.0, rgb(105, 105, 105), fx + fw / 2.0, y + h / 2.0 - 4.0);
        }
    }
    b.rect_stroke(x, y, w, h, rgb(0, 0, 0), 0.5);
}

// ============================================================================
// 2) Kesim föyü + etiketler (C# CutSheetExporter)
// ============================================================================

/// Atölye için kesim föyü (adım adım kesim ölçüleri) — A4 yatay.
pub fn export_cut_sheet(path: &Path, results: &[GroupResult], s: &NestSettings, info: &ReportInfo) -> Result<(), String> {
    let mut b = PdfDoc::new(crate::i18n::t("Kesim Föyü"), true)?;
    b.m = 36.0;
    let m = b.m;
    let foot = crate::i18n::t("Kesim Föyü").to_string();
    b.new_page(&foot);

    if !info.company.trim().is_empty() {
        b.t(&info.company, F::Bold, 10.5, rgb(105, 105, 105), m, b.y);
        b.y += 16.0;
    }
    b.t(crate::i18n::t("KESİM FÖYÜ"), F::Bold, 16.0, rgb(0, 0, 0), m, b.y);
    b.y += 26.0;

    let mut meta: Vec<String> = Vec::new();
    if !info.job_no.trim().is_empty() {
        meta.push(crate::tfmt!("İş No: {}", "Job No: {}", info.job_no));
    }
    if !info.customer.trim().is_empty() {
        meta.push(crate::tfmt!("Müşteri: {}", "Customer: {}", info.customer));
    }
    if !info.prepared_by.trim().is_empty() {
        meta.push(crate::tfmt!("Hazırlayan: {}", "Prepared by: {}", info.prepared_by));
    }
    meta.push(crate::tfmt!("Tarih: {}", "Date: {}", crate::util::now_str()));
    b.t(&meta.join("      "), F::Regular, 9.0, rgb(0, 0, 0), m, b.y);
    b.y += 16.0;
    let mut settings_line =         crate::tfmt!("Kerf: {} mm      Baş kırpma: {} mm      Son kırpma: {} mm", "Kerf: {} mm      Head trim: {} mm      Tail trim: {} mm",
        fmt_n(s.kerf),
        fmt_n(s.trim_start),
        fmt_n(s.trim_end)
    );
    if s.multiplier > 1 {
        settings_line += &crate::tfmt!("      Üretim adedi: {} set", "      Production qty: {} sets", s.multiplier);
    }
    b.t(&settings_line, F::Regular, 9.0, rgb(105, 105, 105), m, b.y);
    b.y += 14.0;
    b.t(
        crate::i18n::t("Kesim ölçüsü: profilin başından, ilgili parçanın bittiği noktaya kadar olan ölçüdür (kerf dahil hesaplanmıştır)."),
        F::Regular,
        8.0,
        rgb(105, 105, 105),
        m,
        b.y,
    );
    b.y += 22.0;

    for grp in results {
        if b.y + 120.0 > b.h - b.m - 8.0 {
            b.new_page(&foot);
        }
        // Band
        b.rect_fill(m, b.y, b.w - 2.0 * m, 22.0, c(NAVY));
        b.t(&grp.title(), F::Bold, 10.5, rgb(255, 255, 255), m + 8.0, b.y + 5.0);
        b.y += 30.0;

        for row in grp.patterns() {
            let bar = &row.bar;
            let need = 18.0 + 17.0 + if bar.trim_start > 0.0 { 13.0 } else { 0.0 } + bar.pieces.len() as f32 * 14.0 + 20.0;
            if b.y + need > b.h - b.m - 8.0 {
                b.new_page(&foot);
                b.rect_fill(m, b.y, b.w - 2.0 * m, 22.0, c(NAVY));
                b.t(&crate::tfmt!("{}   (devam)", "{}   (cont.)", grp.title()), F::Bold, 10.5, rgb(255, 255, 255), m + 8.0, b.y + 5.0);
                b.y += 30.0;
            }
            draw_sheet_pattern(&mut b, &row);
        }
        b.y += 8.0;
    }
    b.finish(path)
}

fn draw_sheet_pattern(b: &mut PdfDoc, row: &crate::models::PatternRow) {
    let bar = &row.bar;
    let m = b.m;
    b.t(&row.label(), F::Bold, 9.0, rgb(0, 0, 0), m, b.y);
    b.y += 16.0;

    let cx = [m, m + 40.0, m + 230.0, m + 320.0, m + 470.0];
    b.rect_fill(m, b.y, 520.0, 15.0, c(LIGHT));
    b.t(crate::i18n::t("Sıra"), F::Bold, 9.0, rgb(0, 0, 0), cx[0] + 4.0, b.y + 3.0);
    b.t(crate::i18n::t("Parça adı"), F::Bold, 9.0, rgb(0, 0, 0), cx[1] + 4.0, b.y + 3.0);
    b.t(crate::i18n::t("Boy (mm)"), F::Bold, 9.0, rgb(0, 0, 0), cx[2] + 4.0, b.y + 3.0);
    b.t(crate::i18n::t("Kesim ölçüsü (mm)"), F::Bold, 9.0, rgb(0, 0, 0), cx[3] + 4.0, b.y + 3.0);
    b.t(crate::i18n::t("Yapıldı"), F::Bold, 9.0, rgb(0, 0, 0), cx[4] + 4.0, b.y + 3.0);
    b.y += 17.0;

    if bar.trim_start > 0.0 {
        b.t(&crate::tfmt!("Baş kırpma: {} mm", "Head trim: {} mm", fmt_n(bar.trim_start)), F::Regular, 8.0, rgb(105, 105, 105), cx[1] + 4.0, b.y);
        b.y += 13.0;
    }

    let mut pos = bar.trim_start;
    for (i, p) in bar.pieces.iter().enumerate() {
        pos += p.length;
        b.t(&(i + 1).to_string(), F::Regular, 9.0, rgb(0, 0, 0), cx[0] + 4.0, b.y);
        b.t(&p.name, F::Regular, 9.0, rgb(0, 0, 0), cx[1] + 4.0, b.y);
        b.t(&fmt_n(p.length), F::Regular, 9.0, rgb(0, 0, 0), cx[2] + 4.0, b.y);
        b.t(&fmt_n(pos), F::Bold, 9.0, rgb(0, 0, 0), cx[3] + 4.0, b.y);
        b.rect_stroke(cx[4] + 12.0, b.y + 1.0, 9.0, 9.0, rgb(128, 128, 128), 0.7);
        pos += bar.kerf;
        b.y += 14.0;
    }

    let mut tail = crate::tfmt!("Kalan: {} mm", "Remaining: {} mm", fmt_n(bar.free()));
    if bar.trim_end > 0.0 {
        tail += &crate::tfmt!("      Son kırpma: {} mm", "      Tail trim: {} mm", fmt_n(bar.trim_end));
    }
    b.t(&tail, F::Regular, 8.0, rgb(105, 105, 105), cx[1] + 4.0, b.y);
    b.y += 20.0;
}

/// Parça etiketleri — A4 dikey, 3 sütun × 9 satır.
pub fn export_labels(path: &Path, results: &[GroupResult], info: &ReportInfo) -> Result<(), String> {
    let mut b = PdfDoc::new(crate::i18n::t("Parça Etiketleri"), false)?;
    b.m = 24.0;
    let cols = 3.0_f32;
    let rows = 9.0_f32;
    let cw = (b.w - 2.0 * b.m) / cols;
    let ch = (b.h - 2.0 * b.m) / rows;
    let m = b.m;
    let mut colors = ColorMap::default();
    let mut n = 0_usize;

    let mut placed_any = false;
    for grp in results {
        for (bar, idx) in grp.numbered_bars() {
            for p in bar.pieces.clone() {
                let k = (n % (cols * rows) as usize) as f32;
                if k == 0.0 {
                    b.new_page(crate::i18n::t("Parça Etiketleri"));
                }
                let col = k % cols;
                let row = (k / cols).floor();
                let x = m + col * cw;
                let yy = m + row * ch;
                b.rect_stroke(x + 2.0, yy + 2.0, cw - 4.0, ch - 4.0, c(LINE_C), 0.6);
                let cc = colors.get(&p.name);
                b.rect_fill(x + 2.0, yy + 2.0, 7.0, ch - 4.0, rgb(cc.0, cc.1, cc.2));

                let name = b.fit(&p.name, F::Bold, 13.0, cw - 30.0);
                b.t(&name, F::Bold, 13.0, rgb(0, 0, 0), x + 16.0, yy + 9.0);
                let sub = b.fit(&format!("{}  •  {} mm", grp.profile_type, fmt_n(grp.thickness)), F::Regular, 8.5, cw - 30.0);
                b.t(&sub, F::Regular, 8.5, rgb(105, 105, 105), x + 16.0, yy + 29.0);
                b.t(&crate::tfmt!("Boy: {} mm", "Length: {} mm", fmt_n(p.length)), F::Bold, 12.0, rgb(0, 0, 0), x + 16.0, yy + 43.0);
                let mut src = crate::tfmt!("{idx}. Boy Profil", "Stock bar #{idx}");
                if !info.job_no.trim().is_empty() {
                    src += &crate::tfmt!("   |   İş: {}", "   |   Job: {}", info.job_no);
                }
                let src = b.fit(&src, F::Regular, 8.5, cw - 30.0);
                b.t(&src, F::Regular, 8.5, rgb(105, 105, 105), x + 16.0, yy + ch - 22.0);
                n += 1;
                placed_any = true;
            }
        }
    }
    if !placed_any {
        b.new_page(crate::i18n::t("Parça Etiketleri"));
    }
    b.finish(path)
}

// ============================================================================
// 3) Teklif PDF'i (C# QuoteExporter) — A4 dikey
// ============================================================================

/// Teklifi A4 dikey PDF olarak yazar: Malzeme Ücreti, Kesim Ücreti, iskonto, KDV ve genel toplam.
pub fn export_quote(
    path: &Path,
    _results: &[GroupResult],
    q: &QuoteInfo,
    r: &QuoteResult,
    info: &ReportInfo,
) -> Result<(), String> {
    let mut b = PdfDoc::new(crate::i18n::t("Teklif"), false)?;
    b.m = 40.0;
    let m = b.m;
    let foot = format!(
        "{}{}",
        if info.company.trim().is_empty() { crate::tfmt!("Teklif", "Quote") } else { crate::tfmt!("{}  •  Teklif", "{}  •  Quote", info.company) },
        if q.quote_no.trim().is_empty() { String::new() } else { format!("  •  {}", q.quote_no) }
    );

    let cur: String = if q.currency.trim().is_empty() { "TL".into() } else { q.currency.clone() };
    let money = |v: f64| format!("{} {}", fmt_n2(v), cur);

    // koordinatlar
    let x_no = m + 4.0;
    let x_desc = m + 30.0;
    let x_amt_r = b.w - m - 4.0;
    let x_price_r = b.w - m - 72.0;
    let x_unit = b.w - m - 206.0;
    let x_qty_r = b.w - m - 214.0;
    let desc_w = x_qty_r - 56.0 - x_desc;

    let new_page = |b: &mut PdfDoc| {
        b.new_page(&foot);
        // koordinatlar sayfa boyutuyla değişmez (A4 dikey sabit)
    };

    // ------------------------------------------------------------ başlık
    new_page(&mut b);
    {
        let top = b.y;
        let mut logo_h = 0.0;
        if !info.logo_path.trim().is_empty() && Path::new(&info.logo_path).exists() {
            logo_h = b.draw_image_file(&info.logo_path, m, b.y, 130.0, 52.0);
        }
        let mut text_y = top + if logo_h > 0.0 { logo_h + 6.0 } else { 0.0 };
        if !info.company.trim().is_empty() {
            b.t(&info.company, F::Bold, 15.0, c(NAVY), m, text_y);
            text_y += 22.0;
        }
        if !info.company_address.trim().is_empty() {
            let lines = b.wrap_text(&info.company_address.replace('\r', " ").replace('\n', " "), F::Regular, 8.0, (b.w - 2.0 * m) / 2.0 - 10.0);
            for ln in &lines {
                b.t(ln, F::Regular, 8.0, rgb(105, 105, 105), m, text_y);
                text_y += 11.0;
            }
        }
        let mut contact: Vec<String> = Vec::new();
        if !info.company_phone.trim().is_empty() {
            contact.push(crate::tfmt!("Tel: {}", "Phone: {}", info.company_phone));
        }
        if !info.company_email.trim().is_empty() {
            contact.push(crate::tfmt!("E-posta: {}", "E-mail: {}", info.company_email));
        }
        if !contact.is_empty() {
            b.t(&contact.join("   •   "), F::Regular, 8.0, rgb(105, 105, 105), m, text_y);
            text_y += 12.0;
        }

        b.tr(crate::i18n::t("TEKLİF"), F::Bold, 22.0, c(NAVY), b.w - m, top);
        let mut ry = top + 30.0;
        if !q.quote_no.trim().is_empty() {
            b.tr(&crate::tfmt!("Teklif No: {}", "Quote No: {}", q.quote_no), F::Regular, 9.0, rgb(0, 0, 0), b.w - m, ry);
            ry += 13.0;
        }
        b.tr(&crate::tfmt!("Tarih: {}", "Date: {}", crate::util::today_str()), F::Regular, 9.0, rgb(0, 0, 0), b.w - m, ry);
        ry += 13.0;
        b.tr(
            &crate::tfmt!("Geçerlilik: {}", "Validity: {}", crate::util::date_after(q.valid_days.max(1))),
            F::Regular,
            9.0,
            rgb(0, 0, 0),
            b.w - m,
            ry,
        );
        ry += 13.0;

        b.y = text_y.max(ry) + 6.0;
        b.line(m, b.y, b.w - m, b.y, c(NAVY), 1.2);
        b.y += 12.0;
    }

    // ------------------------------------------------------------ taraflar
    {
        let mut lines: Vec<String> = Vec::new();
        if !info.customer.trim().is_empty() {
            lines.push(crate::tfmt!("Müşteri: {}", "Customer: {}", info.customer));
        }
        let mut cc: Vec<String> = Vec::new();
        if !info.customer_phone.trim().is_empty() {
            cc.push(crate::tfmt!("Telefon: {}", "Phone: {}", info.customer_phone));
        }
        if !info.customer_email.trim().is_empty() {
            cc.push(crate::tfmt!("E-posta: {}", "E-mail: {}", info.customer_email));
        }
        if !cc.is_empty() {
            lines.push(cc.join("      "));
        }
        if !info.job_no.trim().is_empty() {
            lines.push(crate::tfmt!("İş / Sipariş No: {}", "Job / Order No: {}", info.job_no));
        }
        if !info.prepared_by.trim().is_empty() {
            lines.push(crate::tfmt!("Hazırlayan: {}", "Prepared by: {}", info.prepared_by));
        }
        if !lines.is_empty() {
            let h = lines.len() as f32 * 14.0 + 12.0;
            b.rect_fill(m, b.y, b.w - 2.0 * m, h, rgb(241, 245, 249));
            let mut ly = b.y + 7.0;
            for ln in &lines {
                b.t(ln, F::Regular, 9.0, rgb(0, 0, 0), m + 10.0, ly);
                ly += 14.0;
            }
            b.y += h + 14.0;
        }
    }

    // ------------------------------------------------------------ kalemler
    let mut table_header = |b: &mut PdfDoc| {
        b.rect_fill(m, b.y, b.w - 2.0 * m, 18.0, c(NAVY));
        b.t(crate::i18n::t("No"), F::Bold, 9.0, rgb(255, 255, 255), x_no, b.y + 4.0);
        b.t(crate::i18n::t("Açıklama"), F::Bold, 9.0, rgb(255, 255, 255), x_desc, b.y + 4.0);
        b.tr(crate::i18n::t("Miktar"), F::Bold, 9.0, rgb(255, 255, 255), x_qty_r, b.y + 4.0);
        b.t(crate::i18n::t("Birim"), F::Bold, 9.0, rgb(255, 255, 255), x_unit, b.y + 4.0);
        b.tr(crate::i18n::t("Birim Fiyat"), F::Bold, 9.0, rgb(255, 255, 255), x_price_r, b.y + 4.0);
        b.tr(&crate::tfmt!("Tutar ({cur})", "Amount ({cur})"), F::Bold, 9.0, rgb(255, 255, 255), x_amt_r, b.y + 4.0);
        b.y += 20.0;
    };

    {
        let ensure80 = |b: &mut PdfDoc, th: &mut dyn FnMut(&mut PdfDoc)| {
            if b.y + 80.0 > b.h - b.m - 14.0 {
                new_page(b);
                th(b);
            }
        };
        ensure80(&mut b, &mut table_header);
        let mut no = 1_i32;

        for (section, title, total_caption) in
            [
                ("Malzeme", crate::i18n::t("MALZEME ÜCRETİ"), crate::i18n::t("Malzeme Ücreti Toplamı")),
                ("Kesim", crate::i18n::t("KESİM ÜCRETİ"), crate::i18n::t("Kesim Ücreti Toplamı")),
                ("Ek", crate::i18n::t("EK KALEMLER"), crate::i18n::t("Ek Kalemler Toplamı")),
            ]
        {
            let lines: Vec<&QuoteResultLine> = r.lines.iter().filter(|l| l.section == section).collect();
            let customer_supplied = section == "Malzeme" && q.supplier == MaterialSupplier::Customer;
            if lines.is_empty() && !customer_supplied {
                continue;
            }
            if b.y + 40.0 > b.h - b.m - 14.0 {
                new_page(&mut b);
                table_header(&mut b);
            }
            b.rect_fill(m, b.y, b.w - 2.0 * m, 16.0, rgb(241, 245, 249));
            b.t(title, F::Bold, 9.0, c(NAVY), x_no, b.y + 3.5);
            b.y += 18.0;

            if customer_supplied {
                b.t(
                    crate::i18n::t("Malzeme müşteri tarafından temin edilecektir; teklife malzeme bedeli dahil değildir."),
                    F::Regular,
                    8.0,
                    rgb(105, 105, 105),
                    x_desc,
                    b.y + 2.0,
                );
                b.y += 18.0;
                continue;
            }

            let mut zebra = 0;
            for l in &lines {
                let desc = b.wrap_text(&l.description, F::Regular, 9.0, desc_w);
                let row_h = desc.len() as f32 * 11.0 + 6.0;
                if b.y + row_h > b.h - b.m - 14.0 {
                    new_page(&mut b);
                    table_header(&mut b);
                }
                if zebra % 2 == 1 {
                    b.rect_fill(m, b.y, b.w - 2.0 * m, row_h, rgb(249, 250, 252));
                }
                zebra += 1;
                b.t(&no.to_string(), F::Regular, 9.0, rgb(0, 0, 0), x_no, b.y + 3.0);
                let mut dy = b.y + 3.0;
                for d in &desc {
                    b.t(d, F::Regular, 9.0, rgb(0, 0, 0), x_desc, dy);
                    dy += 11.0;
                }
                b.tr(&fmt_n2(l.qty), F::Regular, 9.0, rgb(0, 0, 0), x_qty_r, b.y + 3.0);
                b.t(&l.unit, F::Regular, 9.0, rgb(0, 0, 0), x_unit, b.y + 3.0);
                b.tr(&fmt_n2(l.unit_price), F::Regular, 9.0, rgb(0, 0, 0), x_price_r, b.y + 3.0);
                b.tr(&fmt_n2(l.amount), F::Regular, 9.0, rgb(0, 0, 0), x_amt_r, b.y + 3.0);
                b.y += row_h;
                no += 1;
            }

            b.line(m, b.y + 1.0, b.w - m, b.y + 1.0, c(LINE_C), 0.8);
            let sec_total: f64 = lines.iter().map(|l| l.amount).sum();
            b.tr(total_caption, F::Bold, 9.0, rgb(0, 0, 0), x_price_r, b.y + 5.0);
            b.tr(&fmt_n2(sec_total), F::Bold, 9.0, rgb(0, 0, 0), x_amt_r, b.y + 5.0);
            b.y += 24.0;
        }
    }

    // ------------------------------------------------------------ toplamlar
    {
        let gross_mode = q.price_mode == PriceMode::ManualGross;
        let mut rows: Vec<(String, String, bool)> = Vec::new();
        if r.manual_mode {
            // Toplam ücret elle girildi: kalemler kapsam bilgisi, ana satır yazılan tutar.
            let cap = if gross_mode { crate::i18n::t("Teklif Tutarı (KDV dahil)") } else { crate::i18n::t("Teklif Tutarı (KDV hariç)") };
            rows.push((cap.into(), money(if gross_mode { r.gross } else { r.tax_base }), true));
            if gross_mode {
                rows.push((crate::i18n::t("İçindeki KDV Matrahı").into(), money(r.tax_base), false));
            }
        } else {
            if q.supplier == MaterialSupplier::Company {
                rows.push((crate::i18n::t("Malzeme Ücreti").into(), money(r.material_total), false));
            }
            rows.push((crate::i18n::t("Kesim Ücreti").into(), money(r.cut_total), false));
            if r.extras_total > 0.0 {
                rows.push((crate::i18n::t("Ek Kalemler").into(), money(r.extras_total), false));
            }
            rows.push((crate::i18n::t("Ara Toplam").into(), money(r.subtotal), true));
            if r.discount > 0.0 {
                rows.push((crate::tfmt!("İskonto (%{})", "Discount (%{})", fmt_n(q.discount_pct)), format!("-{}", money(r.discount)), false));
            }
            rows.push((crate::i18n::t("KDV Matrahı").into(), money(r.tax_base), false));
        }
        rows.push((crate::tfmt!("KDV (%{})", "VAT (%{})", fmt_n(q.vat_pct)), money(r.vat), false));
        if r.withholding_ratio > 0.0 {
            rows.push((crate::i18n::t("Toplam (KDV dahil)").into(), money(r.gross), false));
            rows.push((crate::tfmt!("KDV Tevkifatı ({})", "VAT Withholding ({})", q.withholding), format!("-{}", money(r.withholding)), false));
        }
        if r.round_diff != 0.0 {
            let dir = match q.round_mode {
                RoundMode::Up => crate::i18n::t("yukarı"),
                RoundMode::Nearest => crate::i18n::t("en yakın"),
                RoundMode::Down => crate::i18n::t("aşağı"),
            };
            rows.push((
                crate::tfmt!("Yuvarlama ({} {})", "Rounding ({} {})", fmt_n(q.round_to), dir),
                format!("{}{}", if r.round_diff > 0.0 { "+" } else { "-" }, money(r.round_diff.abs())),
                false,
            ));
        }

        if b.y + rows.len() as f32 * 16.0 + 40.0 > b.h - b.m - 14.0 {
            new_page(&mut b);
        }
        let x0 = b.w - m - 250.0;
        b.y += 4.0;
        for (cap, val, bold) in &rows {
            let f = if *bold { F::Bold } else { F::Regular };
            b.t(cap, f, 9.0, rgb(0, 0, 0), x0, b.y);
            b.tr(val, f, 9.0, rgb(0, 0, 0), b.w - m - 4.0, b.y);
            b.y += 16.0;
        }
        b.y += 2.0;
        b.rect_fill(x0 - 6.0, b.y, b.w - m - x0 + 6.0, 24.0, c(NAVY));
        b.t(
            if r.withholding_ratio > 0.0 { crate::i18n::t("ÖDENECEK TOPLAM") } else { crate::i18n::t("GENEL TOPLAM") },
            F::Bold,
            10.0,
            rgb(255, 255, 255),
            x0,
            b.y + 6.0,
        );
        b.tr(&money(r.total), F::Bold, 10.0, rgb(255, 255, 255), b.w - m - 6.0, b.y + 6.0);
        b.y += 38.0;
    }

    // ------------------------------------------------------------ malzeme tedariki
    {
        let text = if q.supplier == MaterialSupplier::Company {
            crate::i18n::t("Malzeme firmamız tarafından temin edilecektir.").to_string()
        } else {
            crate::i18n::t("Malzeme müşteri tarafından temin edilecektir (yalnızca kesim hizmeti).").to_string()
        };
        let lines = b.wrap_text(&text, F::Regular, 9.0, b.w - 2.0 * m);
        if b.y + lines.len() as f32 * 11.0 + 34.0 > b.h - b.m - 14.0 {
            new_page(&mut b);
        }
        b.t(crate::i18n::t("MALZEME TEDARİKİ"), F::Bold, 10.0, c(NAVY), m, b.y);
        b.y += 16.0;
        for ln in &lines {
            b.t(ln, F::Regular, 9.0, rgb(0, 0, 0), m, b.y);
            b.y += 11.0;
        }
        b.y += 14.0;
    }

    // ------------------------------------------------------------ koşullar
    {
        let mut items: Vec<(String, String)> = Vec::new();
        if !q.delivery.trim().is_empty() {
            items.push((crate::i18n::t("Teslim süresi").into(), q.delivery.clone()));
        }
        if !q.payment.trim().is_empty() {
            items.push((crate::i18n::t("Ödeme şartları").into(), q.payment.clone()));
        }
        items.push((
            crate::i18n::t("Geçerlilik").into(),
            crate::tfmt!("Bu teklif {} gün geçerlidir. Tutarlar {cur} cinsindendir; birim fiyatlara KDV dahil değildir.", "This quote is valid for {} days. Amounts are in {cur}; unit prices exclude VAT.", q.valid_days.max(1)),
        ));
        if r.withholding_ratio > 0.0 {
            items.push((
                crate::i18n::t("KDV tevkifatı").into(),
                crate::tfmt!("{} oranında KDV tevkifatı uygulanmıştır; tevkif edilen KDV alıcı tarafından beyan edilir ve ödenir.", "VAT withholding of {} has been applied; the withheld VAT is declared and paid by the buyer.", q.withholding),
            ));
        }
        if !q.note.trim().is_empty() {
            items.push(("Notlar".into(), q.note.replace('\r', " ").replace('\n', " ")));
        }

        if b.y + 30.0 + items.len() as f32 * 26.0 > b.h - b.m - 14.0 {
            new_page(&mut b);
        }
        b.t(crate::i18n::t("KOŞULLAR"), F::Bold, 10.0, c(NAVY), m, b.y);
        b.y += 16.0;
        for (cap, text) in &items {
            let lines = b.wrap_text(text, F::Regular, 9.0, b.w - 2.0 * m - 100.0);
            if b.y + lines.len() as f32 * 11.0 + 6.0 > b.h - b.m - 14.0 {
                new_page(&mut b);
            }
            b.t(&format!("{cap}:"), F::Bold, 9.0, rgb(0, 0, 0), m, b.y);
            for ln in &lines {
                b.t(ln, F::Regular, 9.0, rgb(0, 0, 0), m + 96.0, b.y);
                b.y += 11.0;
            }
            b.y += 5.0;
        }
        b.y += 8.0;
    }

    // ------------------------------------------------------------ imzalar
    {
        if b.y + 90.0 > b.h - b.m - 14.0 {
            new_page(&mut b);
        }
        b.y += 24.0;
        let w = 170.0;
        b.line(m, b.y, m + w, b.y, rgb(128, 128, 128), 0.7);
        b.line(b.w - m - w, b.y, b.w - m, b.y, rgb(128, 128, 128), 0.7);
        b.t(crate::i18n::t("Teklifi Hazırlayan"), F::Regular, 8.0, rgb(105, 105, 105), m, b.y + 4.0);
        if !info.prepared_by.trim().is_empty() {
            b.t(&info.prepared_by, F::Regular, 9.0, rgb(0, 0, 0), m, b.y + 16.0);
        }
        b.t(crate::i18n::t("Müşteri Onayı (Kaşe / İmza)"), F::Regular, 8.0, rgb(105, 105, 105), b.w - m - w, b.y + 4.0);
    }

    b.finish(path)
}

type QuoteResultLine = crate::quote::QuoteLine;

// ---------------------------------------------------------------------------
/// Çizim testleri ve örnekleme için parça listesi yapısı (etiket çiziminde kullanılır)
#[allow(dead_code)]
fn _unused(_: &CutPiece) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine;
    use crate::models::{NestSettings, PartItem, StockSetting};
    use crate::quote::QuoteInfo;

    fn sample_results() -> Vec<GroupResult> {
        let parts = vec![
            PartItem { name: "A1".into(), profile_type: "20x10".into(), thickness: 2.0, length: 1200.0, qty: 4 },
            PartItem { name: "A2".into(), profile_type: "20x10".into(), thickness: 2.0, length: 850.0, qty: 6 },
            PartItem { name: "B1".into(), profile_type: "40x40".into(), thickness: 3.0, length: 2400.0, qty: 3 },
            PartItem { name: "Uzun".into(), profile_type: "40x40".into(), thickness: 3.0, length: 9000.0, qty: 1 },
        ];
        let stocks = vec![
            StockSetting { profile_type: "20x10".into(), thickness: 2.0, stock_length: 6000.0, kg_per_meter: 1.5, price_per_meter: 95.5, ..Default::default() },
            StockSetting { profile_type: "40x40".into(), thickness: 3.0, stock_length: 6000.0, extra_lengths: "6500;12000".into(), ..Default::default() },
        ];
        engine::run(&parts, &stocks, &NestSettings::default())
    }

    #[test]
    fn test_export_plan_pdf() {
        let results = sample_results();
        let p = std::env::temp_dir().join("pn_plan.pdf");
        let info = ReportInfo {
            company: "Test Metal Ltd.".into(),
            job_no: "İş 2026-42".into(),
            customer: "Müşteri A.Ş.".into(),
            prepared_by: "Ahmet Yılmaz".into(),
            note: "Kesim toleransı ±1 mm.".into(),
            ..Default::default()
        };
        export_plan(&p, &results, &NestSettings::default(), "Profil Kesim Planı", &info).unwrap();
        let bytes = std::fs::read(&p).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        assert!(bytes.len() > 3000, "PDF gövdesi boş kalmasın");
        // Türkçe metin PDF içinde şifreli olur; pdftotext ile ayrıca doğrulanır
        
    }

    #[test]
    fn test_export_cut_sheet_and_labels() {
        let results = sample_results();
        let p1 = std::env::temp_dir().join("pn_foy.pdf");
        let p2 = std::env::temp_dir().join("pn_etiket.pdf");
        export_cut_sheet(&p1, &results, &NestSettings::default(), &ReportInfo::default()).unwrap();
        export_labels(&p2, &results, &ReportInfo::default()).unwrap();
        for p in [&p1, &p2] {
            let b = std::fs::read(&p).unwrap();
            assert!(b.starts_with(b"%PDF"));
            assert!(b.len() > 2500);
            let _ = std::fs::remove_file(p);
        }
    }

    #[test]
    fn test_export_quote_pdf() {
        let results = sample_results();
        let q = QuoteInfo {
            quote_no: "TKF-2026-001".into(),
            cut_unit_price: 4.5,
            min_cut_charge: 50.0,
            withholding: "5/10".into(),
            ..Default::default()
        };
        let r = crate::quote::compute(&results, &q);
        let p = std::env::temp_dir().join("pn_teklif.pdf");
        export_quote(&p, &results, &q, &r, &ReportInfo::default()).unwrap();
        let b = std::fs::read(&p).unwrap();
        assert!(b.starts_with(b"%PDF"));
        assert!(b.len() > 2500);
        let _ = std::fs::remove_file(&p);
    }
}
