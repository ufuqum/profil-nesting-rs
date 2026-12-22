//! Veri modelleri — C# Models.cs'in Rust karşılığı.
//! Serileştirme C# (System.Text.Json, PascalCase, enum'lar sayı) ile uyumludur:
//! C# sürümüyle kaydedilmiş `.pnest` / `.json` dosyaları doğrudan açılır.

use crate::fmt::{fmt_n, fmt_n1, parse_num};
use serde::{Deserialize, Serialize};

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
/// Tek bir satırdaki adet için üst sınır. Tüm giriş yolları (hızlı giriş,
/// toplu metin, CSV/Excel içe aktarma, .pnest yükleme, çoğaltma/birleştirme)
/// adedi bu sınıra kırpılır; hızlı giriş formu zaten 1–100.000 aralığına
/// kısıtlıdır ve motor gibi büyük adetler arayüzü dakikalarca kilitler.
pub const QTY_MAX: i32 = 100_000;

/// Hesaplamada (üretim adedi çarpanı dahil) toplam parça adedi için üst sınır.
/// Bu sınırın üstündeki hesaplamalar arayüz iş parçacığında çok uzun sürer;
/// `calculate` sınır aşılırsa hesaplamayı başlatmaz ve kullanıcıyı uyarır.
pub const TOTAL_PIECES_MAX: i64 = 50_000;

<<<<<<< HEAD
=======
=======
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
/// Kullanıcının girdiği parça satırı (ör. A1, 20x10, 2 mm, 1200 mm, 4 adet).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "PascalCase", default)]
pub struct PartItem {
    #[serde(default = "def_parca")]
    pub name: String,
    #[serde(default = "def_20x10")]
    pub profile_type: String,
    #[serde(default = "def_2")]
    pub thickness: f64,
    #[serde(default = "def_1000")]
    pub length: f64,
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
    #[serde(default = "def_1", deserialize_with = "deserialize_qty_clamped")]
    pub qty: i32,
}

/// `.pnest` dosyasından okunan adet: elle şişirilmiş dev değerler (ör.
/// 999999999999) serde'nin i32 aralığı hatasına düşüp dosyanın açılamamasına
/// yol açmasın diye i64 olarak okunup üst sınıra kırpılır (H3). Alt sınıra
/// dokunulmaz; ≤ 0 olan satırlar zaten `is_valid` ile hesaba katılmaz.
fn deserialize_qty_clamped<'de, D>(d: D) -> Result<i32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = i64::deserialize(d)?;
    Ok(v.min(QTY_MAX as i64) as i32)
}

<<<<<<< HEAD
=======
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    #[serde(default = "def_1")]
    pub qty: i32,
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
fn def_parca() -> String {
    crate::i18n::t("Parça").into()
}
fn def_20x10() -> String {
    "20x10".into()
}
fn def_2() -> f64 {
    2.0
}
fn def_1000() -> f64 {
    1000.0
}
fn def_1() -> i32 {
    1
}

impl PartItem {
    pub fn total_length(&self) -> f64 {
        self.length * self.qty as f64
    }
    /// Geçerli satır (C# IsValid karşılığı).
    pub fn is_valid(&self) -> bool {
        !self.profile_type.trim().is_empty() && self.length > 0.0 && self.qty > 0 && self.thickness > 0.0
    }
}

/// Profil cinsi + kalınlık grubuna ait stok boyları ve (isteğe bağlı) birim ağırlık / fiyat.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "PascalCase", default)]
pub struct StockSetting {
    #[serde(default = "def_20x10")]
    pub profile_type: String,
    #[serde(default = "def_2")]
    pub thickness: f64,
    #[serde(default = "def_6000")]
    pub stock_length: f64,
    /// Ek stok boyları, ';' ile ayrılır (ör. "6500;12000").
    #[serde(default)]
    pub extra_lengths: String,
    #[serde(default)]
    pub kg_per_meter: f64,
    #[serde(default)]
    pub price_per_meter: f64,
    /// Bu profil için kerf (mm). 0 ise genel kerf ayarı kullanılır.
    #[serde(default)]
    pub kerf: f64,
}

fn def_6000() -> f64 {
    6000.0
}

impl StockSetting {
    /// Tüm stok boyları (ana + ek boylar), artan sıralı, tekil. C# AllLengths karşılığı.
    pub fn all_lengths(&self, fallback: f64) -> Vec<f64> {
        let mut list: Vec<f64> = Vec::new();
        if self.stock_length > 0.0 {
            list.push(self.stock_length);
        }
        for t in self.extra_lengths.split([';', '/', ' ', '\t']) {
            if t.is_empty() {
                continue;
            }
            if let Some(v) = parse_num(t) {
                if v > 0.0 {
                    list.push(v);
                }
            }
        }
        if list.is_empty() {
            list.push(fallback);
        }
        list.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        list.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        list
    }
}

/// Raporların başlık bilgileri.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "PascalCase", default)]
pub struct ReportInfo {
    #[serde(default)]
    pub company: String,
    #[serde(default)]
    pub company_address: String,
    #[serde(default)]
    pub company_phone: String,
    #[serde(default)]
    pub company_email: String,
    #[serde(default)]
    pub job_no: String,
    #[serde(default)]
    pub customer: String,
    #[serde(default)]
    pub customer_phone: String,
    #[serde(default)]
    pub customer_email: String,
    #[serde(default)]
    pub prepared_by: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub logo_path: String,
}

/// Kesim ayarları.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "PascalCase", default)]
pub struct NestSettings {
    #[serde(default = "def_3")]
    pub kerf: f64,
    #[serde(default)]
    pub trim_start: f64,
    #[serde(default)]
    pub trim_end: f64,
    #[serde(default = "def_6000")]
    pub default_stock_length: f64,
    /// Üretim adedi: tüm parça adetleri bu sayıyla çarpılır (set sayısı).
    #[serde(default = "def_1i")]
    pub multiplier: i32,
    #[serde(default = "def_true")]
    pub optimize: bool,
    /// Bu boydan uzun kalanlar "kullanılabilir artık" sayılır.
    #[serde(default = "def_300")]
    pub min_offcut: f64,
}

fn def_3() -> f64 {
    3.0
}
fn def_1i() -> i32 {
    1
}
fn def_true() -> bool {
    true
}
fn def_300() -> f64 {
    300.0
}

impl Default for NestSettings {
    fn default() -> Self {
        Self {
            kerf: 3.0,
            trim_start: 0.0,
            trim_end: 0.0,
            default_stock_length: 6000.0,
            multiplier: 1,
            optimize: true,
            min_offcut: 300.0,
        }
    }
}

/// Çubuğa yerleşen tek bir parça.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CutPiece {
    pub name: String,
    pub length: f64,
}

/// Tek bir stok boyu ve üzerine yerleşen parçalar.
#[derive(Debug, Clone, Default)]
pub struct Bar {
    pub stock_length: f64,
    pub trim_start: f64,
    pub trim_end: f64,
    pub kerf: f64,
    pub pieces: Vec<CutPiece>,
}

impl Bar {
    pub fn usable(&self) -> f64 {
        self.stock_length - self.trim_start - self.trim_end
    }
    pub fn parts_length(&self) -> f64 {
        self.pieces.iter().map(|p| p.length).sum()
    }
    pub fn used(&self) -> f64 {
        if self.pieces.is_empty() {
            0.0
        } else {
            self.parts_length() + self.kerf * (self.pieces.len() as f64 - 1.0)
        }
    }
    pub fn free(&self) -> f64 {
        self.usable() - self.used()
    }
    /// Aynı kesim planlarını birleştirmek için benzersiz imza (C# Signature karşılığı).
    pub fn signature(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("{:.4}#", self.stock_length));
        let parts: Vec<String> = self
            .pieces
            .iter()
            .map(|p| format!("{}:{:.4}", p.name, p.length))
            .collect();
        s.push_str(&parts.join("|"));
        s
    }
    /// "A1  1200 mm × 2  •  B  800 mm × 1" biçiminde öğeler.
    pub fn summary_items(&self) -> Vec<String> {
        let mut groups: Vec<(String, f64, usize)> = Vec::new();
        for p in &self.pieces {
            if let Some(g) = groups.iter_mut().find(|(n, l, _)| *n == p.name && (*l - p.length).abs() < 1e-9) {
                g.2 += 1;
            } else {
                groups.push((p.name.clone(), p.length, 1));
            }
        }
        groups
            .into_iter()
            .map(|(n, l, c)| format!("{n}  {} mm × {c}", fmt_n(l)))
            .collect()
    }
    pub fn summary(&self) -> String {
        self.summary_items().join("   •   ")
    }
}

/// Birbirinin aynısı olan ardışık profillerin tek satırda birleştirilmiş hali.
#[derive(Debug, Clone)]
pub struct PatternRow {
    pub bar: Bar,
    pub count: i32,
    pub first: usize,
    pub last: usize,
}

impl PatternRow {
    pub fn label(&self) -> String {
        let range = if self.count > 1 {
            format!("{}–{}", self.first, self.last)
        } else {
            format!("{}", self.first)
        };
        let txt = crate::tfmt!(
            "{range}. Boy Profil  –  {} mm",
            "Stock bar #{range}  –  {} mm",
            fmt_n(self.bar.stock_length)
        );
        if self.count > 1 {
            crate::tfmt!("{txt}  ({} adet aynı kesim planı)", "{txt}  ({} bars share this plan)", self.count)
        } else {
            txt
        }
    }
}

#[derive(Debug, Clone)]
pub struct PartSummaryRow {
    pub name: String,
    pub length: f64,
    pub qty: usize,
}

/// Bir profil cinsi + kalınlık grubunun yerleşim sonucu.
#[derive(Debug, Clone, Default)]
pub struct GroupResult {
    pub profile_type: String,
    pub thickness: f64,
    /// Tanımlı en uzun stok boyu.
    pub stock_length: f64,
    pub kg_per_meter: f64,
    pub price_per_meter: f64,
    pub kerf: f64,
    pub custom_kerf: bool,
    pub bars: Vec<Bar>,
    pub rejected: Vec<CutPiece>,
}

impl GroupResult {
    pub fn bar_count(&self) -> usize {
        self.bars.len()
    }
    /// Kullanılan stok malzemesinin toplam boyu.
    pub fn total_stock(&self) -> f64 {
        self.bars.iter().map(|b| b.stock_length).sum()
    }
    pub fn parts_length(&self) -> f64 {
        self.bars.iter().map(|b| b.parts_length()).sum()
    }
    pub fn waste_length(&self) -> f64 {
        self.total_stock() - self.parts_length()
    }
    pub fn waste_percent(&self) -> f64 {
        if self.total_stock() <= 0.0 {
            0.0
        } else {
            self.waste_length() / self.total_stock() * 100.0
        }
    }
    pub fn piece_count(&self) -> usize {
        self.bars.iter().map(|b| b.pieces.len()).sum()
    }
    pub fn has_cost(&self) -> bool {
        self.kg_per_meter > 0.0 || self.price_per_meter > 0.0
    }
    pub fn stock_kg(&self) -> f64 {
        self.total_stock() / 1000.0 * self.kg_per_meter
    }
    pub fn waste_kg(&self) -> f64 {
        self.waste_length() / 1000.0 * self.kg_per_meter
    }
    pub fn stock_cost(&self) -> f64 {
        self.total_stock() / 1000.0 * self.price_per_meter
    }
    pub fn waste_cost(&self) -> f64 {
        self.waste_length() / 1000.0 * self.price_per_meter
    }
    pub fn stock_length_text(&self) -> String {
        let mut lens: Vec<f64> = self.bars.iter().map(|b| b.stock_length).collect();
        lens.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        lens.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        if lens.is_empty() {
            return fmt_n(self.stock_length);
        }
        lens.iter().map(|l| fmt_n(*l)).collect::<Vec<_>>().join(" / ")
    }
    pub fn title(&self) -> String {
        let mut t =             crate::tfmt!("{}  |  Kalınlık: {} mm  |  Stok boyu: {} mm  |  {} Boy Profil", "{}  |  Thickness: {} mm  |  Stock length: {} mm  |  {} Stock Bars",
            self.profile_type,
            fmt_n(self.thickness),
            self.stock_length_text(),
            self.bar_count()
        );
        if self.custom_kerf {
            t += &format!("  |  Kerf: {} mm", fmt_n(self.kerf));
        }
        crate::tfmt!("{t}  |  Fire: %{}", "{t}  |  Waste: {}%", fmt_n1(self.waste_percent()))
    }
    /// Her profile, kendi türü içinde 1'den başlayan sıra numarası verir.
    pub fn numbered_bars(&self) -> Vec<(&Bar, usize)> {
        self.bars.iter().enumerate().map(|(i, b)| (b, i + 1)).collect()
    }
    pub fn patterns(&self) -> Vec<PatternRow> {
        let mut list: Vec<PatternRow> = Vec::new();
        for (b, idx) in self.numbered_bars() {
            if let Some(last) = list.last_mut() {
                if last.bar.signature() == b.signature() {
                    last.count += 1;
                    last.last = idx;
                    continue;
                }
            }
            list.push(PatternRow {
                bar: b.clone(),
                count: 1,
                first: idx,
                last: idx,
            });
        }
        list
    }
    pub fn part_summary(&self) -> Vec<PartSummaryRow> {
        let mut groups: Vec<(String, f64, usize)> = Vec::new();
        for b in &self.bars {
            for p in &b.pieces {
                if let Some(g) = groups.iter_mut().find(|(n, l, _)| *n == p.name && (*l - p.length).abs() < 1e-9) {
                    g.2 += 1;
                } else {
                    groups.push((p.name.clone(), p.length, 1));
                }
            }
        }
        groups.sort_by(|a, b| {
            crate::fmt::cmp_ignore_case(&a.0, &b.0).then(b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal))
        });
        groups
            .into_iter()
            .map(|(name, length, qty)| PartSummaryRow { name, length, qty })
            .collect()
    }
}

/// Parça adına göre sabit renk atar (ekran, PDF ve PNG aynı renkleri kullanır).
#[derive(Debug, Clone, Default)]
pub struct ColorMap {
    map: std::collections::HashMap<String, usize>,
}

pub const PALETTE: [(u8, u8, u8); 16] = [
    (166, 206, 227),
    (178, 223, 138),
    (251, 180, 174),
    (253, 191, 111),
    (202, 178, 214),
    (255, 255, 153),
    (141, 211, 199),
    (190, 186, 218),
    (251, 128, 114),
    (128, 177, 211),
    (253, 180, 98),
    (179, 222, 105),
    (252, 205, 229),
    (188, 128, 189),
    (204, 235, 197),
    (255, 237, 111),
];

impl ColorMap {
    pub fn get(&mut self, name: &str) -> (u8, u8, u8) {
        let key = name.to_lowercase();
        let i = match self.map.get(&key) {
            Some(i) => *i,
            None => {
                let i = self.map.len();
                self.map.insert(key, i);
                i
            }
        };
        PALETTE[i % PALETTE.len()]
    }
}

/// Uygulamanın renk paleti (C# Theme karşılığı).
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
///
/// Her renk, açık/koyu temaya göre `pick(açık, koyu)` ile seçilir; tema
/// tercihi [`crate::i18n::dark_mode`] üzerinden okunur (Hakkında sayfasındaki
/// anahtarla değiştirilir, `settings.json`'da kalıcıdır). İsimler sabit
/// (SCREAMING_CASE) bırakıldı ki her çağrı yerinde yalnızca sona `()`
/// eklenmesi yeterli olsun; bu yüzden `non_snake_case` uyarısı burada
/// kasıtlı olarak bastırılıyor.
///
<<<<<<< HEAD
/// Yerleşim planı çizimindeki `PLAN_PIECE_EDGE`/`PLAN_BAR_EDGE`/`KERF_RED`
/// kasıtlı olarak temaya bağlı DEĞİL: o çizim, PDF/PNG çıktısıyla aynı
/// "kağıt üzerinde teknik çizim" görünümünü her zaman korur (bkz. `ui.rs`'teki
=======
<<<<<<< HEAD
/// Yerleşim planı çizimindeki `PLAN_PIECE_EDGE`/`PLAN_BAR_EDGE`/`KERF_RED`
/// kasıtlı olarak temaya bağlı DEĞİL: o çizim, PDF/PNG çıktısıyla aynı
/// "kağıt üzerinde teknik çizim" görünümünü her zaman korur (bkz. `ui.rs`'teki
=======
<<<<<<< HEAD
/// Yerleşim planı çizimindeki `PLAN_PIECE_EDGE`/`PLAN_BAR_EDGE`/`KERF_RED`
/// kasıtlı olarak temaya bağlı DEĞİL: o çizim, PDF/PNG çıktısıyla aynı
/// "kağıt üzerinde teknik çizim" görünümünü her zaman korur (bkz. `ui.rs`'teki
=======
<<<<<<< HEAD
/// Yerleşim planı çizimindeki `PLAN_PIECE_EDGE`/`PLAN_BAR_EDGE`/`KERF_RED`
/// kasıtlı olarak temaya bağlı DEĞİL: o çizim, PDF/PNG çıktısıyla aynı
/// "kağıt üzerinde teknik çizim" görünümünü her zaman korur (bkz. `ui.rs`'teki
=======
<<<<<<< HEAD
/// Yerleşim planı çizimindeki `PLAN_PIECE_EDGE`/`PLAN_BAR_EDGE`/`KERF_RED`
/// kasıtlı olarak temaya bağlı DEĞİL: o çizim, PDF/PNG çıktısıyla aynı
/// "kağıt üzerinde teknik çizim" görünümünü her zaman korur (bkz. `ui.rs`'teki
=======
<<<<<<< HEAD
/// Yerleşim planı çizimindeki `PLAN_PIECE_EDGE`/`PLAN_BAR_EDGE`/`KERF_RED`
/// kasıtlı olarak temaya bağlı DEĞİL: o çizim, PDF/PNG çıktısıyla aynı
/// "kağıt üzerinde teknik çizim" görünümünü her zaman korur (bkz. `ui.rs`'teki
=======
<<<<<<< HEAD
/// Yerleşim planı çizimindeki `PLAN_PIECE_EDGE`/`PLAN_BAR_EDGE`/`KERF_RED`
/// kasıtlı olarak temaya bağlı DEĞİL: o çizim, PDF/PNG çıktısıyla aynı
/// "kağıt üzerinde teknik çizim" görünümünü her zaman korur (bkz. `ui.rs`'teki
=======
/// Yerleşim planı çizimindeki `PLAN_PIECE_EDGE`/`PLAN_BAR_EDGE` kasıtlı
/// olarak temaya bağlı DEĞİL: o çizim, PDF/PNG çıktısıyla aynı "kağıt
/// üzerinde teknik çizim" görünümünü her zaman korur (bkz. `ui.rs`'teki
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
/// sabit `Color32::BLACK` metin ve açık renkli "kalan" dolgusu).
#[allow(dead_code, non_snake_case)]
pub mod theme {
    use egui::Color32;

    #[inline]
    fn pick(light: (u8, u8, u8), dark: (u8, u8, u8)) -> Color32 {
        let (r, g, b) = if crate::i18n::dark_mode() { dark } else { light };
        Color32::from_rgb(r, g, b)
    }

    // ---- kenar çubuğu (her iki temada da koyu kalır)
    pub fn SIDEBAR() -> Color32 { pick((15, 23, 42), (15, 23, 42)) } // slate-900
    pub fn SIDEBAR_ITEM() -> Color32 { pick((24, 33, 51), (24, 33, 51)) } // öğe dolgusu
    pub fn SIDEBAR_HOVER() -> Color32 { pick((30, 41, 59), (30, 41, 59)) } // slate-800
    pub fn SIDEBAR_TEXT() -> Color32 { pick((148, 163, 184), (148, 163, 184)) } // slate-400
    // ---- sayfa ve kartlar
    pub fn PAGE() -> Color32 { pick((242, 245, 249), (15, 20, 30)) }
    pub fn CARD() -> Color32 { pick((255, 255, 255), (26, 34, 51)) }
    pub fn BORDER() -> Color32 { pick((228, 233, 241), (51, 65, 85)) }
    pub fn BORDER_STRONG() -> Color32 { pick((203, 213, 225), (71, 85, 105)) } // slate-300 / slate-600
    pub fn TEXT() -> Color32 { pick((15, 23, 42), (226, 232, 240)) }
    pub fn TEXT_2() -> Color32 { pick((51, 65, 85), (203, 213, 225)) } // slate-700 / slate-300
    pub fn MUTED() -> Color32 { pick((100, 116, 139), (148, 163, 184)) } // slate-500 / slate-400
    pub fn FAINT() -> Color32 { pick((148, 163, 184), (100, 116, 139)) } // slate-400 / slate-500
    // ---- vurgular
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
    pub fn ACCENT() -> Color32 { pick((37, 99, 235), (70, 140, 248)) } // blue-600 / açık mavi (CARD üzerinde ~4.8:1)
    /// Üzerinde BEYAZ metin olan mavi düğme/rozet dolgusu (ör. birincil
    /// düğme, kenar çubuğundaki sayı rozeti). `ACCENT`'tan ayrı tutulur:
    /// `ACCENT` kenarlık/vurgu rengi olarak koyu modda daha canlı (açık mavi)
    /// olmalı, ama bu ton beyaz yazıyla birlikte düğme dolgusunda kontrastı
    /// düşürüyordu (koyu modda 3.7:1). Bu koyu mavi her iki temada ~6.7:1 verir.
    pub fn ACCENT_BTN() -> Color32 { pick((29, 78, 216), (29, 78, 216)) } // blue-700, her iki temada
    pub fn ACCENT_DARK() -> Color32 { pick((29, 78, 216), (96, 165, 250)) } // blue-700 / blue-400
    pub fn ACCENT_SOFT() -> Color32 { pick((239, 246, 255), (30, 45, 74)) } // blue-50 / koyu mavi dolgu
    pub fn GREEN() -> Color32 { pick((22, 163, 74), (34, 197, 94)) } // green-600 / green-500
    /// Üzerinde BEYAZ metin olan yeşil düğme dolgusu (ör. HESAPLA, "+ Ekle").
    /// `GREEN`'den ayrı tutulur: `GREEN` metin/ikon rengi olarak canlı kalmalı,
    /// ama aynı ton beyaz yazıyla birlikte düğme dolgusunda kullanılınca
    /// WCAG AA kontrastını (4.5:1) geçemiyordu (ör. koyu modda 2.3:1). Bu
    /// daha koyu/doygun ton her iki temada da ~5:1 kontrast verir.
    pub fn GREEN_BTN() -> Color32 { pick((21, 128, 61), (21, 128, 61)) } // green-700, her iki temada
    pub fn GREEN_SOFT() -> Color32 { pick((240, 253, 244), (20, 45, 34)) }
    pub fn AMBER() -> Color32 { pick((217, 119, 6), (245, 158, 11)) } // amber-600 / amber-500
    pub fn AMBER_SOFT() -> Color32 { pick((255, 251, 235), (66, 50, 16)) }
    pub fn RED() -> Color32 { pick((220, 38, 38), (248, 113, 113)) } // red-600 / red-400 (koyuda kontrast için açıklaştırıldı)
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
=======
    pub fn ACCENT() -> Color32 { pick((37, 99, 235), (59, 130, 246)) } // blue-600 / blue-500
    pub fn ACCENT_DARK() -> Color32 { pick((29, 78, 216), (96, 165, 250)) } // blue-700 / blue-400
    pub fn ACCENT_SOFT() -> Color32 { pick((239, 246, 255), (30, 45, 74)) } // blue-50 / koyu mavi dolgu
    pub fn GREEN() -> Color32 { pick((22, 163, 74), (34, 197, 94)) } // green-600 / green-500
    pub fn GREEN_SOFT() -> Color32 { pick((240, 253, 244), (20, 45, 34)) }
    pub fn AMBER() -> Color32 { pick((217, 119, 6), (245, 158, 11)) } // amber-600 / amber-500
    pub fn AMBER_SOFT() -> Color32 { pick((255, 251, 235), (66, 50, 16)) }
    pub fn RED() -> Color32 { pick((220, 38, 38), (239, 68, 68)) } // red-600 / red-500
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    pub fn RED_SOFT() -> Color32 { pick((254, 242, 242), (60, 26, 26)) }
    pub fn NEUTRAL() -> Color32 { pick((226, 232, 240), (51, 65, 85)) }
    pub fn LIGHT_RED() -> Color32 { pick((254, 226, 226), (74, 30, 30)) }
    pub fn FIREBRICK() -> Color32 { pick((178, 34, 34), (205, 60, 60)) }
    // ---- tablo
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
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    // NOT: TABLE_HEAD bir DOLGU (başlık bandı arka planı) rengidir, metin
    // rengi değil — başlık yazısı zaten sabit beyazdır (bkz. `table_header`
    // içindeki `Color32::WHITE`). Bu yüzden koyu modda AÇIKLAŞTIRILMAZ;
    // sidebar gibi her iki temada da aynı koyu bant olarak kalır, aksi halde
    // "beyaz üstüne beyaza yakın" bir başlık ortaya çıkar.
    pub fn TABLE_HEAD() -> Color32 { pick((51, 65, 85), (51, 65, 85)) } // slate-700, her iki temada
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
    pub fn TABLE_HEAD() -> Color32 { pick((51, 65, 85), (226, 232, 240)) } // slate-700 / slate-200
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    pub fn TABLE_GRID() -> Color32 { pick((233, 238, 245), (51, 65, 85)) } // sütun ayırıcı çizgisi
    pub fn ROW_ALT() -> Color32 { pick((248, 250, 252), (38, 48, 69)) } // slate-50 / koyu alternatif satır
    pub fn ROW_HOVER() -> Color32 { pick((239, 246, 255), (30, 58, 95)) } // blue-50 / koyu mavi
    pub fn ROW_SEL() -> Color32 { pick((219, 234, 254), (37, 56, 92)) } // blue-100 / koyu mavi
    pub fn ROW_BAD() -> Color32 { pick((255, 241, 242), (58, 28, 30)) } // hatalı satır zebra
    pub fn INPUT_BG() -> Color32 { pick((252, 253, 255), (23, 30, 45)) }
<<<<<<< HEAD
    // ---- yerleşim planı (C# Pens.Black / Pens.Gray karşılığı) — kasıtlı olarak sabit, bkz. yukarıdaki not
=======
<<<<<<< HEAD
    // ---- yerleşim planı (C# Pens.Black / Pens.Gray karşılığı) — kasıtlı olarak sabit, bkz. yukarıdaki not
=======
<<<<<<< HEAD
    // ---- yerleşim planı (C# Pens.Black / Pens.Gray karşılığı) — kasıtlı olarak sabit, bkz. yukarıdaki not
=======
<<<<<<< HEAD
    // ---- yerleşim planı (C# Pens.Black / Pens.Gray karşılığı) — kasıtlı olarak sabit, bkz. yukarıdaki not
=======
<<<<<<< HEAD
    // ---- yerleşim planı (C# Pens.Black / Pens.Gray karşılığı) — kasıtlı olarak sabit, bkz. yukarıdaki not
=======
<<<<<<< HEAD
    // ---- yerleşim planı (C# Pens.Black / Pens.Gray karşılığı) — kasıtlı olarak sabit, bkz. yukarıdaki not
=======
<<<<<<< HEAD
    // ---- yerleşim planı (C# Pens.Black / Pens.Gray karşılığı) — kasıtlı olarak sabit, bkz. yukarıdaki not
=======
    pub fn KERF_RED() -> Color32 { pick((239, 68, 68), (248, 113, 113)) }
    // ---- yerleşim planı (C# Pens.Black / Pens.Gray karşılığı) — kasıtlı olarak sabit, bkz. yukarıdaki not
=======
#[allow(dead_code)]
pub mod theme {
    use egui::Color32;

    // ---- kenar çubuğu
    pub const SIDEBAR: Color32 = Color32::from_rgb(15, 23, 42); // slate-900
    pub const SIDEBAR_ITEM: Color32 = Color32::from_rgb(24, 33, 51); // öğe dolgusu
    pub const SIDEBAR_HOVER: Color32 = Color32::from_rgb(30, 41, 59); // slate-800
    pub const SIDEBAR_TEXT: Color32 = Color32::from_rgb(148, 163, 184); // slate-400
    // ---- sayfa ve kartlar
    pub const PAGE: Color32 = Color32::from_rgb(242, 245, 249);
    pub const CARD: Color32 = Color32::WHITE;
    pub const BORDER: Color32 = Color32::from_rgb(228, 233, 241);
    pub const BORDER_STRONG: Color32 = Color32::from_rgb(203, 213, 225); // slate-300
    pub const TEXT: Color32 = Color32::from_rgb(15, 23, 42);
    pub const TEXT_2: Color32 = Color32::from_rgb(51, 65, 85); // slate-700
    pub const MUTED: Color32 = Color32::from_rgb(100, 116, 139); // slate-500
    pub const FAINT: Color32 = Color32::from_rgb(148, 163, 184); // slate-400
    // ---- vurgular
    pub const ACCENT: Color32 = Color32::from_rgb(37, 99, 235); // blue-600
    pub const ACCENT_DARK: Color32 = Color32::from_rgb(29, 78, 216); // blue-700
    pub const ACCENT_SOFT: Color32 = Color32::from_rgb(239, 246, 255); // blue-50
    pub const GREEN: Color32 = Color32::from_rgb(22, 163, 74); // green-600
    pub const GREEN_SOFT: Color32 = Color32::from_rgb(240, 253, 244);
    pub const AMBER: Color32 = Color32::from_rgb(217, 119, 6); // amber-600
    pub const AMBER_SOFT: Color32 = Color32::from_rgb(255, 251, 235);
    pub const RED: Color32 = Color32::from_rgb(220, 38, 38); // red-600
    pub const RED_SOFT: Color32 = Color32::from_rgb(254, 242, 242);
    pub const NEUTRAL: Color32 = Color32::from_rgb(226, 232, 240);
    pub const LIGHT_RED: Color32 = Color32::from_rgb(254, 226, 226);
    pub const FIREBRICK: Color32 = Color32::from_rgb(178, 34, 34);
    // ---- tablo
    pub const TABLE_HEAD: Color32 = Color32::from_rgb(51, 65, 85); // slate-700
    pub const TABLE_GRID: Color32 = Color32::from_rgb(233, 238, 245); // sütun ayırıcı çizgisi
    pub const ROW_ALT: Color32 = Color32::from_rgb(248, 250, 252); // slate-50
    pub const ROW_HOVER: Color32 = Color32::from_rgb(239, 246, 255); // blue-50
    pub const ROW_SEL: Color32 = Color32::from_rgb(219, 234, 254); // blue-100
    pub const ROW_BAD: Color32 = Color32::from_rgb(255, 241, 242); // hatalı satır zebra
    pub const INPUT_BG: Color32 = Color32::from_rgb(252, 253, 255);
    pub const KERF_RED: Color32 = Color32::from_rgb(239, 68, 68);
    // ---- yerleşim planı (C# Pens.Black / Pens.Gray karşılığı)
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    /// Parça dikdörtgenlerinin kenarlığı — koyu, pastel dolgular üzerinde net görünür.
    pub const PLAN_PIECE_EDGE: Color32 = Color32::from_rgb(30, 41, 59);
    /// Çubuk (stok boyu) dış çerçevesi.
    pub const PLAN_BAR_EDGE: Color32 = Color32::from_rgb(51, 65, 85);
<<<<<<< HEAD
    /// Kerf (bıçak payı) göstergesi — yerleşim planı çiziminde kullanılır,
    /// o çizim her zaman sabit/açık kaldığından bu renk de temadan bağımsızdır.
    pub const KERF_RED: Color32 = Color32::from_rgb(239, 68, 68);
=======
<<<<<<< HEAD
    /// Kerf (bıçak payı) göstergesi — yerleşim planı çiziminde kullanılır,
    /// o çizim her zaman sabit/açık kaldığından bu renk de temadan bağımsızdır.
    pub const KERF_RED: Color32 = Color32::from_rgb(239, 68, 68);
=======
<<<<<<< HEAD
    /// Kerf (bıçak payı) göstergesi — yerleşim planı çiziminde kullanılır,
    /// o çizim her zaman sabit/açık kaldığından bu renk de temadan bağımsızdır.
    pub const KERF_RED: Color32 = Color32::from_rgb(239, 68, 68);
=======
<<<<<<< HEAD
    /// Kerf (bıçak payı) göstergesi — yerleşim planı çiziminde kullanılır,
    /// o çizim her zaman sabit/açık kaldığından bu renk de temadan bağımsızdır.
    pub const KERF_RED: Color32 = Color32::from_rgb(239, 68, 68);
=======
<<<<<<< HEAD
    /// Kerf (bıçak payı) göstergesi — yerleşim planı çiziminde kullanılır,
    /// o çizim her zaman sabit/açık kaldığından bu renk de temadan bağımsızdır.
    pub const KERF_RED: Color32 = Color32::from_rgb(239, 68, 68);
=======
<<<<<<< HEAD
    /// Kerf (bıçak payı) göstergesi — yerleşim planı çiziminde kullanılır,
    /// o çizim her zaman sabit/açık kaldığından bu renk de temadan bağımsızdır.
    pub const KERF_RED: Color32 = Color32::from_rgb(239, 68, 68);
=======
<<<<<<< HEAD
    /// Kerf (bıçak payı) göstergesi — yerleşim planı çiziminde kullanılır,
    /// o çizim her zaman sabit/açık kaldığından bu renk de temadan bağımsızdır.
    pub const KERF_RED: Color32 = Color32::from_rgb(239, 68, 68);
=======
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
}
