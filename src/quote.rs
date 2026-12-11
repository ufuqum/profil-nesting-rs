//! Teklif hesaplayıcı — C# Quote.cs karşılığı (QuoteInfo, QuoteResult, QuoteCalculator,
//! QuoteDefaults ve CompanyProfile dahil).

use crate::fmt::{fmt_n, fmt_n2, parse_num};
use crate::models::{GroupResult, ReportInfo};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// Bu enum'lar System.Text.Json uyumluluğu için SAYI olarak (0,1,2) yazılıp okunur;
// C# sürümüyle kaydedilen .pnest dosyalarıyla birebir uyum sağlar.
macro_rules! numeric_enum {
    ($name:ident { $($variant:ident = $num:expr),+ $(,)? }) => {
        impl $name {
            pub fn as_i32(self) -> i32 {
                match self { $($name::$variant => $num),+ }
            }
            pub fn from_i32(v: i32) -> Self {
                match v { $($num => $name::$variant,)+ _ => Default::default() }
            }
        }
        impl Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_i32(self.as_i32())
            }
        }
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let v = i64::deserialize(d)?;
                Ok(Self::from_i32(v as i32))
            }
        }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CutMethod {
    #[default]
    Saw = 0,
    Laser = 1,
    Both = 2,
}
numeric_enum!(CutMethod { Saw = 0, Laser = 1, Both = 2 });

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MaterialSupplier {
    #[default]
    Company = 0,
    Customer = 1,
}
numeric_enum!(MaterialSupplier { Company = 0, Customer = 1 });

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MaterialBasis {
    #[default]
    StockUsed = 0,
    PartsOnly = 1,
}
numeric_enum!(MaterialBasis { StockUsed = 0, PartsOnly = 1 });

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CutPricing {
    #[default]
    PerCut = 0,
    PerMeter = 1,
    PerBar = 2,
}
numeric_enum!(CutPricing { PerCut = 0, PerMeter = 1, PerBar = 2 });

/// Toplam ücretin nasıl belirlendiği: birim fiyatlarla hesaplanan ya da doğrudan
/// elle girilen (KDV hariç / KDV dahil) tutar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PriceMode {
    #[default]
    Calculated = 0,
    /// Elle girilen tutar KDV hariç: KDV üzerine eklenir.
    ManualNet = 1,
    /// Elle girilen tutar KDV dahil: matrah ve KDV tutarın içinden ayrıştırılır.
    ManualGross = 2,
}
numeric_enum!(PriceMode { Calculated = 0, ManualNet = 1, ManualGross = 2 });

/// Yuvarlama yönü (genel toplam adım değerine yuvarlanır).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RoundMode {
    #[default]
    Up = 0,
    Nearest = 1,
    Down = 2,
}
numeric_enum!(RoundMode { Up = 0, Nearest = 1, Down = 2 });

/// Elle eklenen teklif kalemi (nakliye, kaynak, boya, montaj vb.).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct ExtraItem {
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub qty: f64,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub unit_price: f64,
}

impl Default for ExtraItem {
    fn default() -> Self {
        Self {
            description: String::new(),
            qty: 1.0,
            unit: "adet".into(),
            unit_price: 0.0,
        }
    }
}

/// Profil cinsi + kalınlık için malzeme fiyatı/m (Teklif sayfasından girilir).
/// Eski proje dosyalarındaki stok satırlarındaki fiyatın üzerine yazılır.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct MaterialPrice {
    #[serde(default)]
    pub profile_type: String,
    #[serde(default)]
    pub thickness: f64,
    #[serde(default)]
    pub price_per_meter: f64,
}

impl Default for MaterialPrice {
    fn default() -> Self {
        Self {
            profile_type: String::new(),
            thickness: 0.0,
            price_per_meter: 0.0,
        }
    }
}

/// Teklif ayarları (projeyle birlikte kaydedilir).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "PascalCase", default)]
pub struct QuoteInfo {
    #[serde(default)]
    pub quote_no: String,
    #[serde(default = "def_15")]
    pub valid_days: i32,
    #[serde(default)]
    pub delivery: String,
    #[serde(default)]
    pub payment: String,
    #[serde(default)]
    pub note: String,
    #[serde(default = "def_tl")]
    pub currency: String,
    #[serde(default)]
    pub supplier: MaterialSupplier,
    #[serde(default)]
    pub basis: MaterialBasis,
    #[serde(default)]
    pub material_markup_pct: f64,
    #[serde(default)]
    pub method: CutMethod,
    #[serde(default)]
    pub cut_mode: CutPricing,
    #[serde(default)]
    pub cut_unit_price: f64,
    #[serde(default)]
    pub laser_unit_price: f64,
    #[serde(default)]
    pub min_cut_charge: f64,
    #[serde(default)]
    pub discount_pct: f64,
    #[serde(default = "def_20")]
    pub vat_pct: f64,
    /// KDV tevkifatı oranı (ör. "5/10"). Boşsa tevkifat yok.
    #[serde(default)]
    pub withholding: String,
    /// Toplam ücret modu: birim fiyatlarla hesaplanan ya da elle girilen.
    #[serde(default)]
    pub price_mode: PriceMode,
    /// Elle girilen toplam ücret (price_mode != Calculated iken kullanılır).
    #[serde(default)]
    pub manual_total: f64,
    /// Genel toplamı yuvarlama adımı; 0 = yuvarlama yok.
    #[serde(default)]
    pub round_to: f64,
    /// Yuvarlama yönü.
    #[serde(default)]
    pub round_mode: RoundMode,
    /// Elle eklenen kalemler (nakliye, kaynak, montaj vb.).
    #[serde(default)]
    pub extra_items: Vec<ExtraItem>,
    /// Profil cinsi + kalınlık başına malzeme fiyatı/m (Teklif sayfasında girilir).
    /// Stok satırlarından (eski proje dosyaları) gelen fiyatın üzerine yazılır.
    #[serde(default)]
    pub material_prices: Vec<MaterialPrice>,
}

impl QuoteInfo {
    /// Verilen profil cinsi + kalınlık için Teklif sayfasında girilen fiyat/m.
    /// Profil cinsi karşılaştırması harf büyüklüğünden bağımsızdır.
    pub fn material_price_for(&self, profile_type: &str, thickness: f64) -> Option<f64> {
        let key = profile_type.trim().to_lowercase();
        self.material_prices
            .iter()
            .find(|m| m.profile_type.trim().to_lowercase() == key && (m.thickness - thickness).abs() < 1.0e-9)
            .map(|m| m.price_per_meter)
    }
}

fn def_15() -> i32 {
    15
}
fn def_tl() -> String {
    "TL".into()
}
fn def_20() -> f64 {
    20.0
}

impl Default for QuoteInfo {
    fn default() -> Self {
        Self {
            quote_no: String::new(),
            valid_days: 15,
            delivery: String::new(),
            payment: String::new(),
            note: String::new(),
            currency: "TL".into(),
            supplier: MaterialSupplier::Company,
            basis: MaterialBasis::StockUsed,
            material_markup_pct: 0.0,
            method: CutMethod::Saw,
            cut_mode: CutPricing::PerCut,
            cut_unit_price: 0.0,
            laser_unit_price: 0.0,
            min_cut_charge: 0.0,
            discount_pct: 0.0,
            vat_pct: 20.0,
            withholding: String::new(),
            price_mode: PriceMode::Calculated,
            manual_total: 0.0,
            round_to: 0.0,
            round_mode: RoundMode::Up,
            extra_items: Vec::new(),
            material_prices: Vec::new(),
        }
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Tutarı verilen adıma yuvarlar (adım <= 0 ise yalnızca 2 haneye yuvarlar).
pub fn round_price(v: f64, step: f64, mode: RoundMode) -> f64 {
    if step <= 0.0 {
        return round2(v);
    }
    let n = v / step;
    let n = match mode {
        RoundMode::Up => n.ceil(),
        RoundMode::Nearest => n.round(),
        RoundMode::Down => n.floor(),
    };
    round2(n * step)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct QuoteLine {
    pub section: String,
    pub description: String,
    pub qty: f64,
    pub unit: String,
    pub unit_price: f64,
    pub amount: f64,
}

/// Hesaplanan teklif sonucu — tüm tutarlar açık alan olarak dolar.
#[derive(Debug, Clone, Default)]
pub struct QuoteResult {
    pub lines: Vec<QuoteLine>,
    pub warnings: Vec<String>,
    pub material_total: f64,
    pub cut_total: f64,
    pub extras_total: f64,
    pub subtotal: f64,
    pub discount: f64,
    pub tax_base: f64,
    pub vat: f64,
    pub gross: f64,
    pub withholding_ratio: f64,
    pub withholding: f64,
    pub payable: f64,
    pub round_diff: f64,
    /// Nihai tutar: tevkifat sonrası, yuvarlama uygulanmış genel toplam.
    pub total: f64,
    /// Toplam ücret elle girildi mi (kalemler kapsam bilgisi olur).
    pub manual_mode: bool,
}

/// "5/10" gibi bir oranı 0-1 arasına çevirir; geçersizse 0.
pub fn parse_withholding(s: &str) -> f64 {
    let s = s.trim();
    if s.is_empty() {
        return 0.0;
    }
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() == 2 {
        if let (Some(a), Some(b)) = (parse_num(parts[0]), parse_num(parts[1])) {
            if b > 0.0 && a > 0.0 && a <= b {
                return a / b;
            }
        }
    }
    0.0
}

/// Yerleşim sonucundan ve teklif ayarlarından Malzeme Ücreti + Kesim Ücreti hesaplar.
pub fn compute(results: &[GroupResult], q: &QuoteInfo) -> QuoteResult {
    let mut r = QuoteResult::default();
    let markup = 1.0 + q.material_markup_pct / 100.0;

    // ---- Malzeme ücreti (yalnızca malzemeyi firma temin ediyorsa)
    if q.supplier == MaterialSupplier::Company {
        for g in results.iter().filter(|g| g.bar_count() > 0) {
            let use_stock = q.basis == MaterialBasis::StockUsed;
            let meters = (if use_stock { g.total_stock() } else { g.parts_length() }) / 1000.0;
            if meters <= 0.0 {
                continue;
            }
            // Fiyat/m: önce Teklif sayfasındaki tablodan, yoksa eski proje
            // dosyasındaki stok satırından alınır.
            let price_m = q
                .material_price_for(&g.profile_type, g.thickness)
                .unwrap_or(g.price_per_meter);
            // Fiyat/m uyarısı yalnızca otomatik modda anlamlıdır; elle tutar girildiğinde
            // birim fiyatlar yazılan tutara göre yeniden hesaplanır.
            if q.price_mode == PriceMode::Calculated && price_m <= 0.0 {
                r.warnings.push(crate::tfmt!(
                    "{} / {} mm için Teklif sayfasında Fiyat/m girilmemiş.",
                    "No price/m entered on the Quote page for {} / {} mm.",
                    g.profile_type,
                    fmt_n(g.thickness)
                ));
            }
            let unit = (price_m * markup * 10000.0).round() / 10000.0;
            let desc =                 crate::tfmt!("{} x {} mm profil{}", "{} x {} mm profile{}",
                g.profile_type,
                fmt_n(g.thickness),
                if use_stock {
                    crate::tfmt!(" ({} Boy Profil, {} mm)", " ({} stock bars, {} mm)", g.bar_count(), g.stock_length_text())
                } else {
                    crate::i18n::t(" (net parça boyu)").to_string()
                }
            );
            r.lines.push(QuoteLine {
                section: "Malzeme".into(),
                description: desc,
                qty: meters,
                unit: "m".into(),
                unit_price: unit,
                amount: (meters * unit * 100.0).round() / 100.0,
            });
        }
    }

    // ---- Kesim ücreti (testere ve/veya lazer)
    let saw = q.method == CutMethod::Saw || q.method == CutMethod::Both;
    let laser = q.method == CutMethod::Laser || q.method == CutMethod::Both;
    for g in results.iter().filter(|g| g.piece_count() > 0) {
        let (qty, unit_name) = match q.cut_mode {
            CutPricing::PerMeter => (g.parts_length() / 1000.0, "m".to_string()),
            CutPricing::PerBar => (g.bars.len() as f64, crate::i18n::t("Boy Profil")),
            CutPricing::PerCut => (g.piece_count() as f64, crate::i18n::t("kesim")),
        };
        if saw {
            r.lines.push(QuoteLine {
                section: "Kesim".into(),
                description: format!(
                    "{} x {} mm – {}",
                    g.profile_type,
                    fmt_n(g.thickness),
                    if laser { crate::i18n::t("testere kesim işçiliği") } else { crate::i18n::t("kesim işçiliği") }
                ),
                qty,
                unit: unit_name.clone(),
                unit_price: q.cut_unit_price,
                amount: (qty * q.cut_unit_price * 100.0).round() / 100.0,
            });
        }
        if laser {
            r.lines.push(QuoteLine {
                section: "Kesim".into(),
                description: crate::tfmt!("{} x {} mm – lazer kesim işçiliği", "{} x {} mm – laser cutting labor", g.profile_type, fmt_n(g.thickness)),
                qty,
                unit: unit_name.clone(),
                unit_price: q.laser_unit_price,
                amount: (qty * q.laser_unit_price * 100.0).round() / 100.0,
            });
        }
    }
    // Birim fiyat uyarıları yalnızca otomatik modda anlamlıdır; elle tutar girildiğinde
    // birim fiyatlar zaten yazılan tutara göre yeniden hesaplanır.
    if q.price_mode == PriceMode::Calculated && r.lines.iter().any(|l| l.section == "Kesim") {
        if saw && q.cut_unit_price <= 0.0 {
            r.warnings.push(crate::i18n::t("Testere kesim birim fiyatı girilmemiş.").into());
        }
        if laser && q.laser_unit_price <= 0.0 {
            r.warnings.push(crate::i18n::t("Lazer kesim birim fiyatı girilmemiş.").into());
        }
    }

    let cut_total = round2(r.lines.iter().filter(|l| l.section == "Kesim").map(|l| l.amount).sum());
    // Asgari kesim ücreti yalnızca birim fiyatlarla hesaplanan modda anlamlıdır; elle tutar
    // girildiğinde toplam zaten kullanıcı tarafından belirlenir.
    if q.price_mode == PriceMode::Calculated
        && q.min_cut_charge > 0.0
        && r.lines.iter().any(|l| l.section == "Kesim")
        && cut_total < q.min_cut_charge
    {
        let diff = ((q.min_cut_charge - cut_total) * 100.0).round() / 100.0;
        r.lines.push(QuoteLine {
            section: "Kesim".into(),
            description: crate::i18n::t("Asgari kesim ücreti farkı").into(),
            qty: 1.0,
            unit: "adet".into(),
            unit_price: diff,
            amount: diff,
        });
    }

    // ---- Ek kalemler (nakliye, kaynak, montaj vb. — kullanıcı tarafından eklenir)
    for e in &q.extra_items {
        if e.description.trim().is_empty() && e.unit_price == 0.0 {
            continue;
        }
        r.lines.push(QuoteLine {
            section: "Ek".into(),
            description: e.description.clone(),
            qty: e.qty,
            unit: e.unit.clone(),
            unit_price: e.unit_price,
            amount: round2(e.qty * e.unit_price),
        });
    }

    let rej: usize = results.iter().map(|g| g.rejected.len()).sum();
    if rej > 0 {
        r.warnings.push(crate::tfmt!("{rej} parça stok boyuna sığmadığı için tekliften hariç tutuldu.", "{rej} parts excluded from the quote because they do not fit any stock length."));
    }

    // ---- bölüm toplamları
    r.material_total = round2(r.lines.iter().filter(|l| l.section == "Malzeme").map(|l| l.amount).sum());
    r.cut_total = round2(r.lines.iter().filter(|l| l.section == "Kesim").map(|l| l.amount).sum());
    r.extras_total = round2(r.lines.iter().filter(|l| l.section == "Ek").map(|l| l.amount).sum());
    r.manual_mode = q.price_mode != PriceMode::Calculated;

    let wh_ratio = parse_withholding(&q.withholding);
    r.withholding_ratio = wh_ratio;

    // ---- matrah / KDV / brüt toplam
    match q.price_mode {
        PriceMode::Calculated => {
            r.subtotal = round2(r.material_total + r.cut_total + r.extras_total);
            r.discount = round2(r.subtotal * q.discount_pct / 100.0);
            r.tax_base = round2(r.subtotal - r.discount);
            r.vat = round2(r.tax_base * q.vat_pct / 100.0);
            r.gross = round2(r.tax_base + r.vat);
        }
        PriceMode::ManualNet | PriceMode::ManualGross => {
            // Toplam ücret elle girildi: önce yazılan tutardan genel toplam (yuvarlamalı)
            // belirlenir, sonra bu tutara tamamlanacak şekilde birim fiyatlar yeniden hesaplanır.
            let pct = q.vat_pct / 100.0;
            let (tb_pre, gross_pre) = if q.price_mode == PriceMode::ManualNet {
                // Yazılan tutar KDV hariç: KDV üzerine eklenir.
                let tb = round2(q.manual_total);
                (tb, round2(tb + round2(tb * pct)))
            } else {
                // Yazılan tutar KDV dahil: matrah tutarın içinden ayrıştırılır.
                let tb = if pct > 0.0 { round2(q.manual_total / (1.0 + pct)) } else { round2(q.manual_total) };
                (tb, round2(q.manual_total))
            };
            let vat_pre = round2(tb_pre * pct);
            let wh_pre = round2(vat_pre * wh_ratio);
            let payable_pre = round2(gross_pre - wh_pre);
            let total_final = round_price(payable_pre, q.round_to, q.round_mode);

            // Genel toplamdan matrah hedefi: matrah × (1 + KDV×(1−tevkifat)) = genel toplam.
            let d = 1.0 + pct * (1.0 - wh_ratio);
            let net_target = if d > 1.0e-9 { round2(total_final / d) } else { round2(total_final) };

            // Ek kalemler kullanıcının kendi girdiği fiyatlarla sabit kalır; kalan tutar
            // malzeme + kesim kalemlerine doğal tutarları oranında dağıtılır.
            let adjustable = net_target - r.extras_total;
            let clamped = adjustable < -0.005;
            if clamped {
                r.warnings
                    .push(crate::i18n::t("Girilen toplam ücret ek kalemlerin tutarından küçük. Ek kalemler sabit tutuldu; diğer kalemler sıfırlandı.").into());
            }
            if r.lines.iter().any(|l| l.section != "Ek") {
                back_compute_prices(&mut r.lines, adjustable.max(0.0));
                r.material_total = round2(r.lines.iter().filter(|l| l.section == "Malzeme").map(|l| l.amount).sum());
                r.cut_total = round2(r.lines.iter().filter(|l| l.section == "Kesim").map(|l| l.amount).sum());
                r.subtotal = round2(r.material_total + r.cut_total + r.extras_total);
            } else {
                // Dağıtılacak kalem yok (plan boş): matrah doğrudan yazılan tutardan gelir.
                r.subtotal = net_target;
            }
            r.discount = 0.0;
            r.tax_base = r.subtotal;
            r.vat = round2(r.tax_base * pct);
            r.gross = round2(r.tax_base + r.vat);
            r.withholding = round2(r.vat * wh_ratio);
            r.payable = round2(r.gross - r.withholding);
            if clamped {
                // Kalemler yazılan tutarı taşıyamıyor: toplamı kalemlerden yeniden kur.
                r.total = round_price(r.payable, q.round_to, q.round_mode);
            } else {
                r.total = total_final;
            }
            r.round_diff = round2(r.total - r.payable);
        }
    }
    if q.price_mode == PriceMode::Calculated {
        // Otomatik modda tevkifat ve ödenecek tutar zincirin sonunda hesaplanır.
        r.withholding = round2(r.vat * r.withholding_ratio);
        r.payable = round2(r.gross - r.withholding);
        r.total = round_price(r.payable, q.round_to, q.round_mode);
        r.round_diff = round2(r.total - r.payable);
    }
    if r.manual_mode && q.manual_total <= 0.0 {
        r.warnings.push(crate::i18n::t("Toplam ücret elle girilecek ama tutar 0. Sol panelde toplam ücreti yazın.").into());
    }

    if !q.withholding.trim().is_empty() && r.withholding_ratio <= 0.0 {
        r.warnings.push(crate::i18n::t("KDV tevkifat oranı anlaşılamadı (örnek: 5/10). Tevkifat uygulanmadı.").into());
    }
    r
}

/// Elle tutar girişinde kalemleri hedef tutara göre yeniden fiyatlar: "Ek" bölümü sabit
/// kalır, diğer kalemlerin birim fiyatları, tutarları hedefe tam eşit olacak şekilde doğal
/// tutarları oranında ölçeklenir. Doğal tutarların hepsi 0 ise miktar oranıyla dağıtılır.
fn back_compute_prices(lines: &mut [QuoteLine], target: f64) {
    let idxs: Vec<usize> = (0..lines.len()).filter(|&i| lines[i].section != "Ek").collect();
    if idxs.is_empty() {
        return;
    }
    let nat: f64 = idxs.iter().map(|&i| lines[i].amount).sum();
    let nat_qty: f64 = idxs.iter().map(|&i| lines[i].qty).sum();
    let mut shares: Vec<f64> = if nat > 1.0e-9 {
        idxs.iter().map(|&i| round2(target * lines[i].amount / nat)).collect()
    } else if nat_qty > 1.0e-9 {
        idxs.iter().map(|&i| round2(target * lines[i].qty / nat_qty)).collect()
    } else {
        let mut v = vec![0.0; idxs.len()];
        if let Some(l) = v.last_mut() {
            *l = target;
        }
        v
    };
    // kuruş farkını son kaleme ekle → kalemlerin toplamı tam hedef tutar olur
    let diff = round2(target - shares.iter().sum::<f64>());
    if let Some(l) = shares.last_mut() {
        *l = round2(*l + diff);
    }
    for (k, &i) in idxs.iter().enumerate() {
        let amount = shares[k].max(0.0);
        lines[i].amount = amount;
        lines[i].unit_price = if lines[i].qty > 1.0e-9 {
            (amount / lines[i].qty * 10000.0).round() / 10000.0
        } else {
            0.0
        };
    }
}

/// Uygulama veri dizini: Windows'ta %APPDATA%\ProfilNesting (C# ile aynı yer).
pub fn data_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let mut p = PathBuf::from(appdata);
        p.push("ProfilNesting");
        return p;
    }
    // Linux / macOS fallback
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        let mut p = PathBuf::from(xdg);
        p.push("ProfilNesting");
        return p;
    }
    let mut p = match std::env::var("HOME") {
        Ok(h) => PathBuf::from(h),
        Err(_) => PathBuf::from("."),
    };
    p.push(".local/share");
    p.push("ProfilNesting");
    p
}

/// Teklif ayarlarının (ödeme şartları, notlar, fiyatlar...) kalıcı varsayılanları.
pub mod quote_defaults {
    use super::*;
    use std::fs;

    pub const STANDARD_PAYMENT: &str = "Siparişte %50 peşin, kalan tutar teslimatta ödenir.";
    pub const STANDARD_NOTE: &str = "Fiyatlara KDV dahil değildir. Kesim ölçüleri müşteri tarafından verilen liste / çizime göre yapılır. Teslim süresi sipariş onayından itibaren başlar.";

    pub fn file_path() -> PathBuf {
        let mut p = data_dir();
        p.push("quote-defaults.json");
        p
    }

    pub fn load() -> QuoteInfo {
        if let Ok(txt) = fs::read_to_string(file_path()) {
            if let Ok(mut q) = serde_json::from_str::<QuoteInfo>(&txt) {
                q.quote_no = String::new();
                return q;
            }
        }
        QuoteInfo {
            payment: crate::i18n::t(STANDARD_PAYMENT).into(),
            note: crate::i18n::t(STANDARD_NOTE).into(),
            ..Default::default()
        }
    }

    pub fn save(q: &QuoteInfo) -> Result<(), String> {
        let mut q = q.clone();
        q.quote_no = String::new();
        let dir = data_dir();
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let json = serde_json::to_string_pretty(&q).map_err(|e| e.to_string())?;
        fs::write(file_path(), json).map_err(|e| e.to_string())
    }
}

/// Kendi firmanızın bilgileri (ad, adres, telefon, e-posta): her projede hazır gelir.
pub mod company_profile {
    use super::*;
    use std::fs;

    pub fn file_path() -> PathBuf {
        let mut p = data_dir();
        p.push("company.json");
        p
    }

    pub fn load() -> ReportInfo {
        if let Ok(txt) = fs::read_to_string(file_path()) {
            if let Ok(r) = serde_json::from_str::<ReportInfo>(&txt) {
                return r;
            }
        }
        ReportInfo::default()
    }

    pub fn save(r: &ReportInfo) -> Result<(), String> {
        let dir = data_dir();
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let only = ReportInfo {
            company: r.company.clone(),
            company_address: r.company_address.clone(),
            company_phone: r.company_phone.clone(),
            company_email: r.company_email.clone(),
            prepared_by: r.prepared_by.clone(),
            logo_path: r.logo_path.clone(),
            ..Default::default()
        };
        let json = serde_json::to_string_pretty(&only).map_err(|e| e.to_string())?;
        fs::write(file_path(), json).map_err(|e| e.to_string())
    }

    /// Projede firma bilgisi boşsa, kayıtlı firma bilgisiyle doldurur.
    pub fn apply_to(target: &mut ReportInfo) {
        let c = load();
        if target.company.trim().is_empty() {
            target.company = c.company.clone();
        }
        if target.company_address.trim().is_empty() {
            target.company_address = c.company_address.clone();
        }
        if target.company_phone.trim().is_empty() {
            target.company_phone = c.company_phone.clone();
        }
        if target.company_email.trim().is_empty() {
            target.company_email = c.company_email.clone();
        }
        if target.prepared_by.trim().is_empty() {
            target.prepared_by = c.prepared_by.clone();
        }
        if target.logo_path.trim().is_empty() {
            target.logo_path = c.logo_path.clone();
        }
    }
}

/// Para tutarı metni: "1.234,56 TL".
#[allow(dead_code)]
pub fn money(v: f64, currency: &str) -> String {
    format!("{} {}", fmt_n2(v), currency)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine;
    use crate::models::{NestSettings, PartItem, StockSetting};

    #[test]
    fn test_parse_withholding() {
        assert_eq!(parse_withholding("5/10"), 0.5);
        assert_eq!(parse_withholding("2/10"), 0.2);
        assert_eq!(parse_withholding(""), 0.0);
        assert_eq!(parse_withholding("abc"), 0.0);
        assert_eq!(parse_withholding("12/10"), 0.0); // a<=b değil
    }

    #[test]
    fn test_compute_quote() {
        let parts = vec![PartItem { name: "A".into(), profile_type: "20x10".into(), thickness: 2.0, length: 1200.0, qty: 2 }];
        let stocks = vec![StockSetting {
            profile_type: "20x10".into(),
            thickness: 2.0,
            stock_length: 6000.0,
            price_per_meter: 100.0,
            ..Default::default()
        }];
        let results = engine::run(&parts, &stocks, &NestSettings::default());
        let q = QuoteInfo {
            cut_unit_price: 5.0,
            ..Default::default()
        };
        let r = compute(&results, &q);
        // malzeme: 1 x 6000 mm stok → 6 m × 100 TL = 600 TL
        let mat = r.lines.iter().filter(|l| l.section == "Malzeme").map(|l| l.amount).sum::<f64>();
        assert_eq!(mat, 600.0);
        // kesim: 2 kesim × 5 = 10
        let cut = r.lines.iter().filter(|l| l.section == "Kesim").map(|l| l.amount).sum::<f64>();
        assert_eq!(cut, 10.0);
        // KDV %20 → matrah 610 → KDV 122
        assert_eq!(r.vat, 122.0);
    }

    #[test]
    fn test_round_price() {
        assert_eq!(round_price(1234.0, 10.0, RoundMode::Up), 1240.0);
        assert_eq!(round_price(1234.0, 10.0, RoundMode::Down), 1230.0);
        assert_eq!(round_price(1235.0, 10.0, RoundMode::Nearest), 1240.0);
        assert_eq!(round_price(1234.0, 0.0, RoundMode::Up), 1234.0); // yuvarlama kapalı
        assert_eq!(round_price(1234.56, 50.0, RoundMode::Up), 1250.0);
        assert_eq!(round_price(1249.99, 500.0, RoundMode::Nearest), 1000.0); // 1000 daha yakın
        assert_eq!(round_price(1250.0, 500.0, RoundMode::Nearest), 1500.0); // eşitlik: yukarı kırılır
        assert_eq!(round_price(-18.0, 10.0, RoundMode::Up), -10.0); // negatif: tavana yuvarlar
    }

    #[test]
    fn test_extras_and_rounding_calculated_mode() {
        let parts = vec![PartItem { name: "A".into(), profile_type: "20x10".into(), thickness: 2.0, length: 1200.0, qty: 2 }];
        let stocks = vec![StockSetting {
            profile_type: "20x10".into(),
            thickness: 2.0,
            stock_length: 6000.0,
            price_per_meter: 100.0,
            ..Default::default()
        }];
        let results = engine::run(&parts, &stocks, &NestSettings::default());
        let q = QuoteInfo {
            cut_unit_price: 5.0,
            round_to: 50.0,
            round_mode: RoundMode::Up,
            extra_items: vec![ExtraItem {
                description: "Nakliye".into(),
                qty: 1.0,
                unit: "adet".into(),
                unit_price: 250.0,
            }],
            ..Default::default()
        };
        let r = compute(&results, &q);
        // mat 600 + kesim 10 + nakliye 250 = 860 → KDV %20 = 172 → brüt 1032 → 50'ye yukarı = 1050
        assert_eq!(r.material_total, 600.0);
        assert_eq!(r.cut_total, 10.0);
        assert_eq!(r.extras_total, 250.0);
        assert_eq!(r.subtotal, 860.0);
        assert_eq!(r.tax_base, 860.0);
        assert_eq!(r.vat, 172.0);
        assert_eq!(r.gross, 1032.0);
        assert_eq!(r.payable, 1032.0);
        assert_eq!(r.round_diff, 18.0);
        assert_eq!(r.total, 1050.0);
        assert!(!r.manual_mode);
        // ek kalem tabloya "Ek" bölümü olarak yazıldı
        assert!(r.lines.iter().any(|l| l.section == "Ek" && l.description == "Nakliye"));
    }

    #[test]
    fn test_manual_price_modes() {
        // KDV hariç: 1000 → KDV 200 → brüt 1200
        let q1 = QuoteInfo { price_mode: PriceMode::ManualNet, manual_total: 1000.0, ..Default::default() };
        let r1 = compute(&[], &q1);
        assert!(r1.manual_mode);
        assert_eq!(r1.tax_base, 1000.0);
        assert_eq!(r1.vat, 200.0);
        assert_eq!(r1.gross, 1200.0);
        assert_eq!(r1.total, 1200.0);

        // KDV dahil: 1200 → matrah 1000, KDV 200, brüt 1200
        let q2 = QuoteInfo { price_mode: PriceMode::ManualGross, manual_total: 1200.0, ..Default::default() };
        let r2 = compute(&[], &q2);
        assert_eq!(r2.tax_base, 1000.0);
        assert_eq!(r2.vat, 200.0);
        assert_eq!(r2.gross, 1200.0);
        assert_eq!(r2.total, 1200.0);

        // elle modda iskonto uygulanmaz
        let q3 = QuoteInfo {
            price_mode: PriceMode::ManualNet,
            manual_total: 1000.0,
            discount_pct: 10.0,
            ..Default::default()
        };
        let r3 = compute(&[], &q3);
        assert_eq!(r3.discount, 0.0);
        assert_eq!(r3.tax_base, 1000.0);

        // elle KDV dahil + tevkifat 5/10: KDV 200 → tevkifat 100 → ödenecek 1100
        let q4 = QuoteInfo {
            price_mode: PriceMode::ManualGross,
            manual_total: 1200.0,
            withholding: "5/10".into(),
            ..Default::default()
        };
        let r4 = compute(&[], &q4);
        assert_eq!(r4.withholding, 100.0);
        assert_eq!(r4.payable, 1100.0);
        assert_eq!(r4.total, 1100.0);

        // tutar 0 ise uyarı
        let q5 = QuoteInfo { price_mode: PriceMode::ManualNet, ..Default::default() };
        let r5 = compute(&[], &q5);
        assert!(r5.warnings.iter().any(|w| w.contains("Toplam ücret")));
    }

    #[test]
    fn test_manual_mode_adjusts_unit_prices() {
        // malzeme 600 + kesim 10 = 610 doğal tutar; elle 1220 (KDV hariç) yazılır →
        // kalemler oranıyla büyütülür: malzeme 1200, kesim 20 → matrah tam 1220.
        let parts = vec![PartItem { name: "A".into(), profile_type: "20x10".into(), thickness: 2.0, length: 1200.0, qty: 2 }];
        let stocks = vec![StockSetting {
            profile_type: "20x10".into(),
            thickness: 2.0,
            stock_length: 6000.0,
            price_per_meter: 100.0,
            ..Default::default()
        }];
        let results = engine::run(&parts, &stocks, &NestSettings::default());
        let q = QuoteInfo {
            cut_unit_price: 5.0,
            price_mode: PriceMode::ManualNet,
            manual_total: 1220.0,
            ..Default::default()
        };
        let r = compute(&results, &q);
        assert_eq!(r.total, 1464.0); // 1220 + %20 KDV
        let mat = r.lines.iter().find(|l| l.section == "Malzeme").unwrap();
        let cut = r.lines.iter().find(|l| l.section == "Kesim").unwrap();
        assert_eq!(mat.amount, 1200.0);
        assert_eq!(cut.amount, 20.0);
        assert!((mat.amount + cut.amount - 1220.0).abs() < 1.0e-9);
        assert_eq!(r.subtotal, 1220.0);
        assert_eq!(r.tax_base, 1220.0);
        assert_eq!(r.vat, 244.0);
        assert_eq!(r.round_diff, 0.0);
    }

    #[test]
    fn test_manual_mode_rounding_adjusts_unit_prices() {
        // kesim 2 x 5 = 10; elle 1005 (KDV hariç) + 100'e yukarı yuvarlama:
        // brüt 1206 → 1300'a yuvarlanır → matrah 1083,33; kesim birim fiyatı buna göre.
        let parts = vec![PartItem { name: "A".into(), profile_type: "20x10".into(), thickness: 2.0, length: 1200.0, qty: 2 }];
        let stocks = vec![StockSetting {
            profile_type: "20x10".into(),
            thickness: 2.0,
            stock_length: 6000.0,
            price_per_meter: 0.0,
            ..Default::default()
        }];
        let results = engine::run(&parts, &stocks, &NestSettings::default());
        let q = QuoteInfo {
            cut_unit_price: 5.0,
            price_mode: PriceMode::ManualNet,
            manual_total: 1005.0,
            round_to: 100.0,
            round_mode: RoundMode::Up,
            ..Default::default()
        };
        let r = compute(&results, &q);
        assert_eq!(r.total, 1300.0);
        let cut = r.lines.iter().find(|l| l.section == "Kesim").unwrap();
        assert_eq!(cut.amount, 1083.33);
        assert!((cut.unit_price - 541.665).abs() < 1.0e-9);
        assert_eq!(r.subtotal, 1083.33);
        assert_eq!(r.vat, 216.67);
        assert_eq!(r.gross, 1300.0);
        assert_eq!(r.round_diff, 0.0);
    }

    #[test]
    fn test_manual_mode_with_extras_keeps_extras_fixed() {
        // kesim 2 x 5 = 10, nakliye 200; elle 1000 (KDV hariç) → kesim 800'e tamamlanır,
        // ek kalem 200 olarak kalır → matrah tam 1000.
        let parts = vec![PartItem { name: "A".into(), profile_type: "20x10".into(), thickness: 2.0, length: 1200.0, qty: 2 }];
        let stocks = vec![StockSetting {
            profile_type: "20x10".into(),
            thickness: 2.0,
            stock_length: 6000.0,
            price_per_meter: 0.0,
            ..Default::default()
        }];
        let results = engine::run(&parts, &stocks, &NestSettings::default());
        let q = QuoteInfo {
            cut_unit_price: 5.0,
            price_mode: PriceMode::ManualGross,
            manual_total: 1200.0,
            extra_items: vec![ExtraItem { description: "Nakliye".into(), qty: 1.0, unit: "adet".into(), unit_price: 200.0 }],
            ..Default::default()
        };
        let r = compute(&results, &q);
        let cut = r.lines.iter().find(|l| l.section == "Kesim").unwrap();
        let ext = r.lines.iter().find(|l| l.section == "Ek").unwrap();
        assert_eq!(ext.amount, 200.0);
        assert_eq!(cut.amount, 800.0);
        assert_eq!(cut.unit_price, 400.0);
        assert_eq!(r.total, 1200.0);
        assert_eq!(r.tax_base, 1000.0);
        assert_eq!(r.vat, 200.0);
    }

    #[test]
    fn test_material_price_override_wins_over_stocks() {
        // stokta fiyat 100/m; Teklif sayfasında 75/m girilirse override kazanır.
        // stok fiyatı 0 iken override ile uyarı çıkmaz.
        let parts = vec![PartItem { name: "A".into(), profile_type: "20x10".into(), thickness: 2.0, length: 1200.0, qty: 2 }];
        let stocks = vec![StockSetting {
            profile_type: "20x10".into(),
            thickness: 2.0,
            stock_length: 6000.0,
            price_per_meter: 100.0,
            ..Default::default()
        }];
        let results = engine::run(&parts, &stocks, &NestSettings::default());
        // stok bazlı: 1 x 6000 mm çubuk = 6,0 m → 100/m → 600 TL
        let q0 = QuoteInfo { cut_unit_price: 0.0, ..Default::default() };
        let r0 = compute(&results, &q0);
        let mat0 = r0.lines.iter().find(|l| l.section == "Malzeme").unwrap();
        assert_eq!(mat0.unit_price, 100.0);
        assert_eq!(mat0.amount, 600.0);

        // override: 20x10 / 2 mm → 75/m (harf büyüklüğünden bağımsız eşleşme)
        let q1 = QuoteInfo {
            cut_unit_price: 5.0,
            material_prices: vec![MaterialPrice { profile_type: "20X10".into(), thickness: 2.0, price_per_meter: 75.0 }],
            ..Default::default()
        };
        let r1 = compute(&results, &q1);
        let mat1 = r1.lines.iter().find(|l| l.section == "Malzeme").unwrap();
        assert_eq!(mat1.unit_price, 75.0);
        assert_eq!(mat1.amount, 450.0);
        assert!(r1.warnings.is_empty());

        // override fiyatı stokta yokken: uyarı yok, fiyat override'dan gelir
        let stocks0 = vec![StockSetting {
            profile_type: "20x10".into(),
            thickness: 2.0,
            stock_length: 6000.0,
            price_per_meter: 0.0,
            ..Default::default()
        }];
        let results0 = engine::run(&parts, &stocks0, &NestSettings::default());
        let r2 = compute(&results0, &q1);
        let mat2 = r2.lines.iter().find(|l| l.section == "Malzeme").unwrap();
        assert_eq!(mat2.unit_price, 75.0);
        assert!(r2.warnings.is_empty());

        // override yok + stok fiyatı 0 → uyarı (Teklif sayfasına yönlendirir)
        let r3 = compute(&results0, &q0);
        assert!(r3.warnings.iter().any(|w| w.contains("Teklif sayfasında")));
    }
}

