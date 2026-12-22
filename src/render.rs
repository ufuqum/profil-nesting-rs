//! Plan görselinin (PNG) yazılımla çizilmesi — C# PlanPanel.RenderToBitmap(1800) karşılığı.
//! tiny-skia ile raster, fontdue ile metin (Liberation Sans; ekran/PDF ile aynı renkler).

use crate::fmt::fmt_n;
use crate::fonts;
use crate::models::{Bar, ColorMap, GroupResult};
use fontdue::{Font, FontSettings};
use std::path::Path;

/// Çizim yardımcıları: dikdörtgen + metin + metin ölçümü.
struct Canvas {
    pixmap: tiny_skia::Pixmap,
    freg: Font,
    fbold: Font,
}

impl Canvas {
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
    fn new(w: u32, h: u32) -> Result<Self, String> {
        let (reg, bold) = fonts::pair()?;
        let freg = Font::from_bytes(reg, FontSettings { collection_index: 0, scale: 40.0, load_substitutions: true })
            .map_err(|e| e.to_string())?;
        let fbold = Font::from_bytes(bold, FontSettings { collection_index: 0, scale: 40.0, load_substitutions: true })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            pixmap: tiny_skia::Pixmap::new(w.max(1), h.max(1)).ok_or("geçersiz pixmap boyutu")?,
            freg,
            fbold,
        })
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
    fn new(w: u32, h: u32) -> Self {
        let (reg, bold) = fonts::pair();
        let freg = Font::from_bytes(reg, FontSettings { collection_index: 0, scale: 40.0, load_substitutions: true })
            .expect("regular font");
        let fbold = Font::from_bytes(bold, FontSettings { collection_index: 0, scale: 40.0, load_substitutions: true })
            .expect("bold font");
        Self {
            pixmap: tiny_skia::Pixmap::new(w.max(1), h.max(1)).unwrap(),
            freg,
            fbold,
        }
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    }

    fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, rgba: (u8, u8, u8, u8)) {
        let rect = tiny_skia::Rect::from_xywh(x, y, w.max(0.0), h.max(0.0));
        if let Some(r) = rect {
            let p = tiny_skia::Paint {
                shader: tiny_skia::Shader::SolidColor(tiny_skia::Color::from_rgba8(rgba.0, rgba.1, rgba.2, rgba.3)),
                ..Default::default()
            };
            self.pixmap.fill_rect(r, &p, tiny_skia::Transform::identity(), None);
        }
    }

    fn stroke(&mut self, x: f32, y: f32, w: f32, h: f32, rgba: (u8, u8, u8, u8), lw: f32) {
        if tiny_skia::Rect::from_xywh(x, y, w.max(0.0), h.max(0.0)).is_some() {
            let hw = lw / 2.0;
            // 4 kenar
            self.fill(x - hw, y - hw, w + lw, lw, rgba);
            self.fill(x - hw, y + h - hw, w + lw, lw, rgba);
            self.fill(x - hw, y, lw, h, rgba);
            self.fill(x + w - hw, y, lw, h, rgba);
        }
    }

    fn measure(&self, text: &str, bold: bool, size: f32) -> f32 {
        let font = if bold { &self.fbold } else { &self.freg };
        let mut w = 0.0_f32;
        for ch in text.chars() {
            w += font.metrics(ch, size).advance_width;
        }
        w
    }

    /// Metni üst-sol köşeye çizer (PDFsharp TopLeft gibi).
    /// fontdue'da `ymin` glifin ALT kenarının tabana göre ofsetidir (y-yukarı);
    /// ekran koordinatında (y-aşağı) glifin üst kenarı: baseline − ymin − height.
    ///
    /// Kalite: glif 4 kat büyük puntoda rasterleştirilip 4×4 bloklar halinde
    /// ortalanarak küçültülür (süperörnekleme). Böylece küçük puntolarda (7.5–9.5 px)
    /// kenarlar pürüzsüz çıkar; tek geçişte rasterleştirilen glifler çamurlaşıyordu.
    /// Ortalamadan sonra gamma eğrisi (0.65) uygulanır: fontdue hinting yapmadığı
    /// için küçük puntolarda ince gövdeler yıkanır; gamma ile kaplama alanı
    /// koyulaştırılırak ClearType'a yakın dolgun bir görünüm elde edilir.
    fn text(&mut self, text: &str, bold: bool, size: f32, x: f32, y: f32, rgba: (u8, u8, u8, u8)) {
        const SS: usize = 4;
        const GAMMA: f64 = 0.85;
        let ssf = SS as f32;
        let font = if bold { &self.fbold } else { &self.freg };
        let metrics = font.vertical_line_metrics(size);
        let ascent = metrics.map(|m| m.ascent).unwrap_or(size * 0.9);
        let mut cx = x;
        // gamma LUT: 0..255 kaplama -> koyulaştırılmış kaplama (metin başına bir kez)
        let lut: Vec<u8> = (0..256)
            .map(|v| ((v as f64 / 255.0).powf(GAMMA) * 255.0).round().clamp(0.0, 255.0) as u8)
            .collect();
        for ch in text.chars() {
            let (m, bitmap) = font.rasterize(ch, size * ssf);
            // tavana yuvarla: büyük glifin son tam olmayan 4'lü bloğu atılmasın
            // (aksi halde dikey beyaz şeritler oluşuyordu)
            let w2 = (m.width + SS - 1) / SS;
            let h2 = (m.height + SS - 1) / SS;
            if w2 > 0 && h2 > 0 {
                let mut small = vec![0u8; w2 * h2];
                for r in 0..h2 {
                    for cc in 0..w2 {
                        let mut sum = 0u32;
                        let mut cnt = 0u32;
                        for dy in 0..SS {
                            let br = r * SS + dy;
                            if br >= m.height {
                                continue;
                            }
                            for dx in 0..SS {
                                let bc = cc * SS + dx;
                                if bc < m.width {
                                    sum += bitmap[br * m.width + bc] as u32;
                                    cnt += 1;
                                }
                            }
                        }
                        if cnt > 0 {
                            small[r * w2 + cc] = lut[(sum / cnt) as usize];
                        }
                    }
                }
                // büyük glifin konumundan küçük glifin konumu türetilir
                let top = y + ascent - (m.ymin as f32 + m.height as f32) / ssf;
                let gx = cx + m.xmin as f32 / ssf;
                draw_glyph(&mut self.pixmap, &small, w2, h2, gx, top, rgba);
            }
            cx += m.advance_width / ssf;
        }
    }

    fn wrap_items(&self, items: &[String], sep: &str, bold: bool, size: f32, width: f32) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        let mut cur = String::new();
        for it in items {
            let trial = if cur.is_empty() { it.clone() } else { format!("{cur}{sep}{it}") };
            if !cur.is_empty() && self.measure(&trial, bold, size) > width {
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

    #[allow(dead_code)]
    fn wrap_text(&self, text: &str, bold: bool, size: f32, width: f32) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        let mut cur = String::new();
        for word in text.split(' ').filter(|w| !w.is_empty()) {
            let trial = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if !cur.is_empty() && self.measure(&trial, bold, size) > width {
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
}

fn draw_glyph(pixmap: &mut tiny_skia::Pixmap, bitmap: &[u8], w: usize, h: usize, x: f32, y: f32, rgba: (u8, u8, u8, u8)) {
    let xi = x.round() as i32;
    let yi = y.round() as i32;
    for row in 0..h {
        for col in 0..w {
            let a = bitmap[row * w + col] as u32;
            if a == 0 {
                continue;
            }
            let px = xi + col as i32;
            let py = yi + row as i32;
            if px < 0 || py < 0 || px >= pixmap.width() as i32 || py >= pixmap.height() as i32 {
                continue;
            }
            let idx = (py as u32 * pixmap.width() + px as u32) as usize * 4;
            if idx + 3 >= pixmap.data().len() {
                continue;
            }
            // alfa harmanlama
            let af = a as f32 / 255.0;
            let base = &mut pixmap.data_mut()[idx..idx + 4];
            base[0] = (rgba.0 as f32 * af + base[0] as f32 * (1.0 - af)) as u8;
            base[1] = (rgba.1 as f32 * af + base[1] as f32 * (1.0 - af)) as u8;
            base[2] = (rgba.2 as f32 * af + base[2] as f32 * (1.0 - af)) as u8;
            base[3] = base[3].max(a.min(255) as u8);
        }
    }
}

/// Uygulama simgesinin RGBA piksellerini üretir (C# AppIcon.Draw karşılığı):
/// koyu zemin üzerinde kesim planını andıran renkli profil çubukları.
pub fn app_icon_rgba(size: u32) -> (u32, u32, Vec<u8>) {
    let s = size as i32;
    let mut buf = vec![0u8; (s * s * 4) as usize];
    let set = |buf: &mut [u8], x: i32, y: i32, c: (u8, u8, u8, u8)| {
        if x < 0 || y < 0 || x >= s || y >= s {
            return;
        }
        let i = ((y * s + x) * 4) as usize;
        buf[i] = c.0;
        buf[i + 1] = c.1;
        buf[i + 2] = c.2;
        buf[i + 3] = c.3;
    };
    let get = |buf: &[u8], x: i32, y: i32| -> (u8, u8, u8, u8) {
        if x < 0 || y < 0 || x >= s || y >= s {
            return (0, 0, 0, 0);
        }
        let i = ((y * s + x) * 4) as usize;
        (buf[i], buf[i + 1], buf[i + 2], buf[i + 3])
    };
    let lerp = |a: (f32, f32, f32), b: (f32, f32, f32), t: f32| -> (u8, u8, u8) {
        (
            (a.0 + (b.0 - a.0) * t) as u8,
            (a.1 + (b.1 - a.1) * t) as u8,
            (a.2 + (b.2 - a.2) * t) as u8,
        )
    };
    let dark = (15.0, 23.0, 42.0);
    let blue = (37.0, 99.0, 235.0);
    let radius = (s as f32 * 0.22) as i32;

    // zemin: 45° koyu→mavi gradyan, yuvarlatılmış köşe
    for y in 0..s {
        for x in 0..s {
            // yuvarlatılmış köşe testi
            let inside = {
                let mut dx = 0;
                let mut dy = 0;
                if x < radius && y < radius {
                    dx = radius - x;
                    dy = radius - y;
                } else if x >= s - radius && y < radius {
                    dx = x - (s - 1 - radius);
                    dy = radius - y;
                } else if x < radius && y >= s - radius {
                    dx = radius - x;
                    dy = y - (s - 1 - radius);
                } else if x >= s - radius && y >= s - radius {
                    dx = x - (s - 1 - radius);
                    dy = y - (s - 1 - radius);
                }
                dx == 0 || dy == 0 || dx * dx + dy * dy <= radius * radius
            };
            if inside {
                let t = ((x + y) as f32) / (2.0 * s as f32);
                let c = lerp(dark, blue, t);
                set(&mut buf, x, y, (c.0, c.1, c.2, 255));
            }
        }
    }

    // renkli çubuklar (C# Bars verisi)
    let bars: [(f32, Vec<(f32, f32, (u8, u8, u8))>); 3] = [
        (0.30, vec![(0.16, 0.50, (245, 158, 11)), (0.53, 0.84, (56, 189, 248))]),
        (0.50, vec![(0.16, 0.62, (34, 197, 94)), (0.65, 0.84, (251, 113, 133))]),
        (0.70, vec![(0.16, 0.36, (167, 139, 250)), (0.39, 0.84, (245, 158, 11))]),
    ];
    let h = 0.12 * size as f32;
    for (by, segs) in bars {
        for (x0, x1, cc) in segs {
            let bx = (x0 * size as f32).round() as i32;
            let bw = ((x1 - x0) * size as f32).round() as i32;
            let bh = h.round() as i32;
            let cy = (by * size as f32).round() as i32;
            let ry = (bh as f32 * 0.3).round().max(2.0) as i32;
            for yy in (cy - bh / 2)..(cy - bh / 2 + bh) {
                for xx in bx..(bx + bw) {
                    // yuvarlatılmış uçlar için basit test
                    let inside_bar = {
                        let mut dx = 0;
                        let mut dy = 0;
                        let y0 = cy - bh / 2;
                        let x_end = bx + bw - 1;
                        let y_end = y0 + bh - 1;
                        if xx < bx + ry && yy < y0 + ry {
                            dx = bx + ry - xx;
                            dy = y0 + ry - yy;
                        } else if xx > x_end - ry && yy < y0 + ry {
                            dx = xx - (x_end - ry);
                            dy = y0 + ry - yy;
                        } else if xx < bx + ry && yy > y_end - ry {
                            dx = bx + ry - xx;
                            dy = yy - (y_end - ry);
                        } else if xx > x_end - ry && yy > y_end - ry {
                            dx = xx - (x_end - ry);
                            dy = yy - (y_end - ry);
                        }
                        dx == 0 || dy == 0 || dx * dx + dy * dy <= ry * ry
                    };
                    if inside_bar {
                        let (r0, g0, b0, a0) = get(&buf, xx, yy);
                        let af = cc.0 as f32 / 255.0;
                        let mut r = cc.0;
                        let mut g = cc.1;
                        let mut b = cc.2;
                        if a0 < 255 {
                            r = (cc.0 as f32 * af + r0 as f32 * (1.0 - af)) as u8;
                            g = (cc.1 as f32 * af + g0 as f32 * (1.0 - af)) as u8;
                            b = (cc.2 as f32 * af + b0 as f32 * (1.0 - af)) as u8;
                        }
                        set(&mut buf, xx, yy, (r, g, b, 255));
                    }
                }
            }
        }
    }
    (size, size, buf)
}

/// Tüm planı (filtreden bağımsız) verilen genişlikte çizer ve PNG olarak kaydeder.
/// C# PlanPanel.RenderToBitmap(1800) karşılığı.
pub fn render_plan_png(results: &[GroupResult], width: u32) -> Result<Vec<u8>, String> {
    if results.is_empty() {
        return Err(crate::i18n::t("Henüz hesaplama yapılmadı.").into());
    }
    const PAD: f32 = 12.0;
    let w = width as f32;
    let inner_w = w - 2.0 * PAD;

    // ---- ölçüm geçişi (yüksekliği hesapla)
    let measure_only = |c: &Canvas| -> f32 {
        let mut y = PAD;
        for grp in results {
            y += 34.0;
            for row in grp.patterns() {
                y += 18.0; // etiket
                y += 44.0; // çubuk
                let items = {
                    let mut it = row.bar.summary_items();
                    it.push(crate::tfmt!("Kalan: {} mm", "Remaining: {} mm", fmt_n(row.bar.free())));
                    it
                };
                let lines = c.wrap_items(&items, "   •   ", false, 8.5, inner_w);
                y += lines.len() as f32 * 12.0 + 10.0;
            }
            let parts: Vec<String> = grp
                .part_summary()
                .iter()
                .map(|p| format!("{} {} mm × {}", p.name, fmt_n(p.length), p.qty))
                .collect();
            let plines = c.wrap_items(&parts, "   •   ", false, 9.0, inner_w);
            y += plines.len() as f32 * 13.0 + 4.0;
            if !grp.rejected.is_empty() {
                let rej: Vec<String> = grp
                    .rejected
                    .iter()
                    .map(|r| format!("{} {} mm", r.name, fmt_n(r.length)))
                    .collect();
                let rlines = c.wrap_items(&rej, ", ", true, 9.0, inner_w);
                y += rlines.len() as f32 * 13.0 + 4.0;
            }
            y += 20.0;
        }
        y + PAD
    };

    // ölçüm için geçici kanvas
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
    let tmp = Canvas::new(inner_w.max(1.0) as u32, 10)?;
    let total_h = measure_only(&tmp);

    let mut c = Canvas::new(width, (total_h.ceil() as u32).max(1))?;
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
    let tmp = Canvas::new(inner_w.max(1.0) as u32, 10);
    let total_h = measure_only(&tmp);

    let mut c = Canvas::new(width, (total_h.ceil() as u32).max(1));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    c.pixmap.data_mut().fill(255); // beyaz zemin

    let mut colors = ColorMap::default();
    let mut y = PAD;
    for grp in results {
        // grup başlığı bandı
        c.fill(PAD, y, inner_w, 26.0, (30, 41, 59, 255));
        let title = grp.title();
        c.text(&title, true, 9.5, PAD + 8.0, y + 7.0, (255, 255, 255, 255));
        y += 34.0;

        let max_len = grp.bars.iter().map(|b| b.stock_length).fold(1.0_f64, f64::max).max(1.0);
        for row in grp.patterns() {
            c.text(&row.label(), true, 9.5, PAD, y, (0, 0, 0, 255));
            y += 18.0;
            draw_bar_png(&mut c, &row.bar, PAD, y, inner_w, 40.0, max_len, &mut colors);
            y += 44.0;

            let mut items = row.bar.summary_items();
            items.push(crate::tfmt!("Kalan: {} mm", "Remaining: {} mm", fmt_n(row.bar.free())));
            let lines = c.wrap_items(&items, "   •   ", false, 8.5, inner_w);
            for ln in &lines {
                c.text(ln, false, 8.5, PAD, y, (105, 105, 105, 255));
                y += 12.0;
            }
            y += 10.0;
        }

        let parts: Vec<String> = grp
            .part_summary()
            .iter()
            .map(|p| format!("{} {} mm × {}", p.name, fmt_n(p.length), p.qty))
            .collect();
        let plines = c.wrap_items(&parts, "   •   ", false, 9.0, inner_w);
        for ln in &plines {
            c.text(ln, false, 9.0, PAD, y, (0, 0, 0, 255));
            y += 13.0;
        }
        y += 4.0;

        if !grp.rejected.is_empty() {
            let rej: Vec<String> = grp
                .rejected
                .iter()
                .map(|r| format!("{} {} mm", r.name, fmt_n(r.length)))
                .collect();
            let rlines = c.wrap_items(&rej, ", ", true, 9.0, inner_w);
            for ln in &rlines {
                c.text(ln, true, 9.0, PAD, y, (178, 34, 34, 255));
                y += 13.0;
            }
            y += 4.0;
        }
        y += 20.0;
    }

    c.pixmap
        .encode_png()
        .map_err(|e| e.to_string())
}

fn draw_bar_png(c: &mut Canvas, bar: &Bar, x: f32, y: f32, w: f32, h: f32, max_len: f64, colors: &mut ColorMap) {
    let sc = w / max_len as f32;
    let w = (bar.stock_length as f32 * sc).max(1.0);
    c.fill(x, y, w, h, (255, 255, 255, 255));
    if bar.trim_start > 0.0 {
        c.fill(x, y, (bar.trim_start as f32 * sc).max(0.0), h, (203, 213, 225, 255));
    }
    if bar.trim_end > 0.0 {
        c.fill(x + w - (bar.trim_end as f32 * sc).max(0.0), y, (bar.trim_end as f32 * sc).max(0.0), h, (203, 213, 225, 255));
    }

    let mut pos = bar.trim_start;
    let n = bar.pieces.len();
    for (i, p) in bar.pieces.iter().enumerate() {
        let px = x + pos as f32 * sc;
        let pw = (p.length as f32 * sc).max(0.5);
        let cc = colors.get(&p.name);
        c.fill(px, y, pw, h, (cc.0, cc.1, cc.2, 255));
        c.stroke(px, y, pw, h, (0, 0, 0, 255), 1.0);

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
        // O5: ad ve boy satırları PDF/ekran çizimiyle aynı biçimde AYRI AYRI
        // ölçülür. Eski kod "ad\nboy" bütününü ölçüyordu; ölçüm fonksiyonu iki
        // satırı yan yana saydığından bazı etiketler ekranda ve PDF'te görünürken
        // PNG'de görüntülenmiyordu.
        let len_only = fmt_n(p.length);
        let w1 = c.measure(&p.name, false, 7.5);
        let w2 = c.measure(&len_only, false, 7.5);
        if w1 <= pw - 2.0 && w2 <= pw - 2.0 {
            // iki satırlı metin
            let cx = px + pw / 2.0;
            c.text(&p.name, false, 7.5, cx - w1 / 2.0, y + h / 2.0 - 8.0, (0, 0, 0, 255));
            c.text(&len_only, false, 7.5, cx - w2 / 2.0, y + h / 2.0 + 2.0, (0, 0, 0, 255));
        } else if w2 <= pw - 2.0 {
            let cx = px + pw / 2.0;
            c.text(&len_only, false, 7.5, cx - w2 / 2.0, y + h / 2.0 - 4.0, (0, 0, 0, 255));
<<<<<<< HEAD
=======
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        let full = format!("{}\n{}", p.name, fmt_n(p.length));
        let len_only = fmt_n(p.length);
        if c.measure(&full, false, 7.5) <= pw - 2.0 {
            // iki satırlı metin
            let cx = px + pw / 2.0;
            let w1 = c.measure(&p.name, false, 7.5);
            let w2 = c.measure(&len_only, false, 7.5);
            c.text(&p.name, false, 7.5, cx - w1 / 2.0, y + h / 2.0 - 8.0, (0, 0, 0, 255));
            c.text(&len_only, false, 7.5, cx - w2 / 2.0, y + h / 2.0 + 2.0, (0, 0, 0, 255));
        } else if c.measure(&len_only, false, 7.5) <= pw - 2.0 {
            let cx = px + pw / 2.0;
            let w1 = c.measure(&len_only, false, 7.5);
            c.text(&len_only, false, 7.5, cx - w1 / 2.0, y + h / 2.0 - 4.0, (0, 0, 0, 255));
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

        pos += p.length;
        if i < n - 1 {
            let kw = (bar.kerf as f32 * sc).max(1.0);
            c.fill(x + pos as f32 * sc, y, kw, h, (255, 0, 0, 255));
            pos += bar.kerf;
        }
    }

    let fx = x + pos as f32 * sc;
    let fw = x + w - bar.trim_end as f32 * sc - fx;
    if fw > 1.0 {
        c.fill(fx, y, fw, h, (220, 220, 220, 255));
        c.stroke(fx, y, fw, h, (128, 128, 128, 255), 1.0);
        let t = crate::tfmt!("Kalan {}", "Remaining {}", fmt_n(bar.free()));
        if c.measure(&t, false, 7.5) <= fw - 2.0 {
            let cx = fx + fw / 2.0;
            let tw = c.measure(&t, false, 7.5);
            c.text(&t, false, 7.5, cx - tw / 2.0, y + h / 2.0 - 4.0, (105, 105, 105, 255));
        }
    }
    c.stroke(x, y, w, h, (0, 0, 0, 255), 1.0);
}

/// PNG'yi dosyaya kaydeder.
pub fn save_png(png: &[u8], path: &Path) -> Result<(), String> {
    std::fs::write(path, png).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine;
    use crate::models::{NestSettings, PartItem, StockSetting};

    #[test]
    fn test_render_plan_png() {
        let parts = vec![
            PartItem { name: "A1".into(), profile_type: "20x10".into(), thickness: 2.0, length: 1200.0, qty: 4 },
            PartItem { name: "Kapak".into(), profile_type: "20x10".into(), thickness: 2.0, length: 850.5, qty: 6 },
        ];
        let stocks = vec![StockSetting { profile_type: "20x10".into(), thickness: 2.0, stock_length: 6000.0, ..Default::default() }];
        let results = engine::run(&parts, &stocks, &NestSettings::default());
        let png = render_plan_png(&results, 1200).unwrap();
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
        assert!(png.len() > 10000, "PNG boş olmamalı");
        // decode edilebilir mi?
        let img = image::load_from_memory(&png).unwrap();
        assert_eq!(img.width(), 1200);
        assert!(img.height() > 100);
    }

    /// Türkçe karakterli parça adları (ğ Ğ ş Ş ı İ ç Ç ö Ö ü Ü) PNG'de bozulmadan
    /// çıkmalı. Görsel inceleme için çıktıyı geçici klasöre de yazar.
    #[test]
    fn test_render_plan_png_turkish() {
        let parts = vec![
            PartItem { name: "Taşıyıcı Üst Gövde".into(), profile_type: "20x20".into(), thickness: 2.0, length: 1350.0, qty: 3 },
            PartItem { name: "Çerçeve İçi Şase".into(), profile_type: "20x20".into(), thickness: 2.0, length: 900.0, qty: 5 },
            PartItem { name: "Ölçü Ünlü Kapı Işığı".into(), profile_type: "40x40".into(), thickness: 3.0, length: 2200.0, qty: 2 },
        ];
        let stocks = vec![
            StockSetting { profile_type: "20x20".into(), thickness: 2.0, stock_length: 6000.0, ..Default::default() },
            StockSetting { profile_type: "40x40".into(), thickness: 3.0, stock_length: 6000.0, ..Default::default() },
        ];
        let results = engine::run(&parts, &stocks, &NestSettings::default());
        let png = render_plan_png(&results, 1800).unwrap();
        let img = image::load_from_memory(&png).unwrap();
        assert_eq!(img.width(), 1800);
        // görsel inceleme için kaydet (CI'da sessizce geçer)
        let out = std::env::temp_dir().join("pnest_png_turkish.png");
        let _ = std::fs::write(&out, &png);
    }

    #[test]
    fn test_app_icon_rgba() {
        let (w, h, rgba) = app_icon_rgba(64);
        assert_eq!(w, 64);
        assert_eq!(h, 64);
        assert_eq!(rgba.len(), 64 * 64 * 4);
        // köşe şeffaf, merkez dolu
        let at = |x: usize, y: usize| rgba[(y * 64 + x) * 4 + 3];
        assert_eq!(at(0, 0), 0, "köşe şeffaf olmalı");
        assert_eq!(at(32, 32), 255, "merkez dolu olmalı");
    }
}
