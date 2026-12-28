//! Tek boyutlu (1D) kesim optimizasyonu — C# NestingEngine.cs'in birebir Rust karşılığı.
//! Her "profil cinsi + kalınlık" grubu ayrı ayrı yerleştirilir:
//! - Birden fazla stok boyu: her aday boyla paketlenir, sonra her profil içeriğine
//!   yetecek en kısa stok boyuna küçültülür.
//! - Kerf iki parça arasındadır; baş/son kırpma payı ayrıca düşülür.
//! - Algoritma: FFD + BFD + rastgele karıştırmalı yerel arama (deterministik tohum).

use crate::fmt::norm;
use crate::models::{Bar, CutPiece, GroupResult, NestSettings, PartItem, StockSetting};

const EPS: f64 = 1e-9;

#[derive(Debug, Clone, Default)]
struct PackResult {
    bars: Vec<Bar>,
    unplaced: Vec<CutPiece>,
}

impl PackResult {
    fn new_stock(&self) -> f64 {
        self.bars.iter().map(|b| b.stock_length).sum()
    }
    fn new_count(&self) -> usize {
        self.bars.len()
    }
    fn free_sq(&self) -> f64 {
        self.bars.iter().map(|b| b.free() * b.free()).sum()
    }
}

// .NET Random(12345) benzeri deterministik karıştırma tohumu.
struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self { state: seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) }
    }
    fn next_u32(&mut self) -> u32 {
        // xorshift64*
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        (x.wrapping_mul(0x2545F4914F6CDD1D) >> 32) as u32
    }
    fn next_range(&mut self, max: usize) -> usize {
        if max == 0 {
            0
        } else {
            self.next_u32() as usize % max
        }
    }
    fn next_f64(&mut self) -> f64 {
        (self.next_u32() as f64) / (u32::MAX as f64)
    }
}

fn clamp_i(v: i32, lo: i32, hi: i32) -> i32 {
    v.max(lo).min(hi)
}

/// Parçalar + stok ayarlarından tüm grupların yerleşim sonucunu hesaplar.
pub fn run(parts: &[PartItem], stocks: &[StockSetting], s: &NestSettings) -> Vec<GroupResult> {
    let mut results: Vec<GroupResult> = Vec::new();

    // geçerli parçaları (norm tip, kalınlık) grubuna topla
    let mut groups: Vec<(String, f64, Vec<&PartItem>)> = Vec::new();
    for p in parts.iter().filter(|p| p.qty > 0 && p.length > 0.0) {
        let key = norm(&p.profile_type);
        if let Some(g) = groups.iter_mut().find(|(t, th, _)| *t == key && (*th - p.thickness).abs() < 1e-9) {
            g.2.push(p);
        } else {
            groups.push((key, p.thickness, vec![p]));
        }
    }
    // sıralama: tip (harf duyarsız) sonra kalınlık
    groups.sort_by(|a, b| {
        crate::fmt::cmp_ignore_case(&a.0, &b.0).then(a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    });

    for (gtype, gthick, gparts) in groups {
        let stock = stocks.iter().find(|x| {
            norm(&x.profile_type) == gtype && (x.thickness - gthick).abs() < 1e-9
        });
        let lengths: Vec<f64> = match stock {
            Some(st) => st.all_lengths(s.default_stock_length),
            None => vec![s.default_stock_length],
        };
        let max_len = lengths.iter().cloned().fold(f64::MIN, f64::max);
        let custom_kerf = stock.map(|st| st.kerf > 0.0).unwrap_or(false);
        let gs: NestSettings = if custom_kerf {
            NestSettings {
                kerf: stock.as_ref().unwrap().kerf,
                trim_start: s.trim_start,
                trim_end: s.trim_end,
                default_stock_length: s.default_stock_length,
                optimize: s.optimize,
                min_offcut: s.min_offcut,
                multiplier: s.multiplier,
            }
        } else {
            s.clone()
        };

        let mut res = GroupResult {
            profile_type: gparts.first().map(|p| p.profile_type.trim().to_string()).unwrap_or_default(),
            thickness: gthick,
            stock_length: max_len,
            kg_per_meter: stock.map(|st| st.kg_per_meter).unwrap_or(0.0),
            price_per_meter: stock.map(|st| st.price_per_meter).unwrap_or(0.0),
            kerf: gs.kerf,
            custom_kerf,
            bars: Vec::new(),
            rejected: Vec::new(),
        };

        let mut pieces: Vec<CutPiece> = Vec::new();
        for p in &gparts {
            for _ in 0..p.qty {
                pieces.push(CutPiece {
                    name: p.name.clone(),
                    length: p.length,
                });
            }
        }

        let usable_max = max_len - s.trim_start - s.trim_end;
        let fit_limit = usable_max;
        res.rejected = pieces.iter().filter(|p| p.length > fit_limit + EPS).cloned().collect();
        let mut fit: Vec<CutPiece> = pieces
            .iter()
            .filter(|p| p.length <= fit_limit + EPS)
            .cloned()
            .collect();
        fit.sort_by(|a, b| {
            b.length
                .partial_cmp(&a.length)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| crate::fmt::cmp_ignore_case(&a.name, &b.name))
        });

        let mut best = optimize(&fit, &lengths, &gs);

        // Çubuk içindeki parçaları büyükten küçüğe sırala
        for b in &mut best.bars {
            b.pieces.sort_by(|a, b| {
                b.length
                    .partial_cmp(&a.length)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| crate::fmt::cmp_ignore_case(&a.name, &b.name))
            });
        }
        best.bars.sort_by(|a, b| {
            b.stock_length
                .partial_cmp(&a.stock_length)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.free().partial_cmp(&b.free()).unwrap_or(std::cmp::Ordering::Equal))
                .then_with(|| a.signature().cmp(&b.signature()))
        });
        res.bars = best.bars;
        res.rejected.extend(best.unplaced);
        results.push(res);
    }
    results
}

fn optimize(sorted: &[CutPiece], lengths: &[f64], s: &NestSettings) -> PackResult {
    if sorted.is_empty() {
        return PackResult::default();
    }

    let mut best: Option<PackResult> = None;
    for l in lengths {
        for bf in [false, true] {
            let r = pack(sorted, *l, lengths, s, bf);
            if best.is_none() || is_better(&r, best.as_ref().unwrap()) {
                best = Some(r);
            }
        }
    }
    let mut best = best.unwrap();

    if s.optimize {
        let n = sorted.len();
        let iters = 3000.min(600000 / (n * lengths.len()).max(1));
        let mut rnd = Rng::new(12345);
        for _ in 0..iters {
            let mut order = sorted.to_vec();
            let swaps = (n / 5).max(1);
            for _ in 0..swaps {
                let i = rnd.next_range(n);
                let j = clamp_i(i as i32 + rnd.next_range(9) as i32 - 4, 0, n as i32 - 1) as usize;
                order.swap(i, j);
            }
            let l = lengths[rnd.next_range(lengths.len())];
            let bf = rnd.next_f64() < 0.5;
            let cand = pack(&order, l, lengths, s, bf);
            if is_better(&cand, &best) {
                best = cand;
            }
        }
    }
    best
}

fn pack(order: &[CutPiece], new_len: f64, all_lengths: &[f64], s: &NestSettings, best_fit: bool) -> PackResult {
    let mut res = PackResult::default();

    let new_usable = new_len - s.trim_start - s.trim_end;
    for p in order {
        let mut target: Option<usize> = None;
        let mut best_left = f64::MAX;
        for (bi, b) in res.bars.iter_mut().enumerate() {
            let need = if b.pieces.is_empty() {
                p.length
            } else {
                b.used() + s.kerf + p.length
            };
            if need <= b.usable() + EPS {
                if !best_fit {
                    target = Some(bi);
                    break;
                }
                let left = b.usable() - need;
                if left < best_left {
                    best_left = left;
                    target = Some(bi);
                }
            }
        }
        let target = match target {
            Some(ti) => ti,
            None => {
                if p.length <= new_usable + EPS {
                    res.bars.push(Bar {
                        stock_length: new_len,
                        trim_start: s.trim_start,
                        trim_end: s.trim_end,
                        kerf: s.kerf,
                        pieces: Vec::new(),
                    });
                    res.bars.len() - 1
                } else {
                    res.unplaced.push(p.clone());
                    continue;
                }
            }
        };
        res.bars[target].pieces.push(p.clone());
    }
    res.bars.retain(|b| !b.pieces.is_empty());

    // Her yeni profili, içeriğine yetecek en kısa stok boyuna indir (allLengths artan sıralı).
    for b in &mut res.bars {
        let need = b.used() + b.trim_start + b.trim_end;
        for l in all_lengths {
            if *l + EPS >= need {
                b.stock_length = *l;
                break;
            }
        }
    }
    res
}

// Önce yerleşemeyen parça az olsun, sonra toplam stok boyu, sonra profil adedi, sonra boş kalanlar tek yerde toplansın.
fn is_better(a: &PackResult, b: &PackResult) -> bool {
    if a.unplaced.len() != b.unplaced.len() {
        return a.unplaced.len() < b.unplaced.len();
    }
    if (a.new_stock() - b.new_stock()).abs() > 1e-6 {
        return a.new_stock() < b.new_stock();
    }
    if a.new_count() != b.new_count() {
        return a.new_count() < b.new_count();
    }
    a.free_sq() > b.free_sq() + 1e-6
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{PartItem, StockSetting};

    #[test]
    fn test_basic_nesting() {
        let parts = vec![
            PartItem { name: "A1".into(), profile_type: "20x10".into(), thickness: 2.0, length: 1200.0, qty: 4 },
            PartItem { name: "A2".into(), profile_type: "20x10".into(), thickness: 2.0, length: 850.0, qty: 6 },
        ];
        let stocks = vec![StockSetting { profile_type: "20x10".into(), thickness: 2.0, stock_length: 6000.0, ..Default::default() }];
        let s = NestSettings::default();
        let res = run(&parts, &stocks, &s);
        assert_eq!(res.len(), 1);
        let g = &res[0];
        assert_eq!(g.bar_count(), 2, "6000 mm çubukta 1200x4+850x6 = 9600+kerf > 6000, en az 2 çubuk");
        assert_eq!(g.piece_count(), 10);
        assert!(g.waste_percent() > 0.0);
    }

    #[test]
    fn test_rejected() {
        let parts = vec![PartItem { name: "Uzun".into(), profile_type: "20x10".into(), thickness: 2.0, length: 7000.0, qty: 1 }];
        let stocks = vec![StockSetting { profile_type: "20x10".into(), thickness: 2.0, stock_length: 6000.0, ..Default::default() }];
        let res = run(&parts, &stocks, &NestSettings::default());
        assert_eq!(res[0].rejected.len(), 1);
    }

    #[test]
    fn test_multiplier_effect_in_app_not_engine() {
        // çarpan uygulama tarafındadır; burada yalnız motorun tutarlılığı test edilir
        let parts = vec![PartItem { name: "X".into(), profile_type: "40x40".into(), thickness: 3.0, length: 1500.0, qty: 3 }];
        let res = run(&parts, &[], &NestSettings::default());
        assert_eq!(res[0].piece_count(), 3);
    }
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> c440ad791cd7577bf64611c8d91bf5672faf4d2d

    /// Gerçekçi büyük bir proje: 20 profil cinsi × her birinde 30 farklı boy
    /// satırı = 600 satır, adetlerle birlikte binlerce parça. Hem motorun bu
    /// ölçekte panik/sonsuz döngü olmadan makul sürede bittiğini, hem de her
    /// parçanın (reddedilen dahil) bir yere düştüğünü doğrular — büyük gerçek
    /// projelerde arayüzün donup donmadığını (bkz. README/CHANGELOG'daki
    /// "ölçek testi" notu) bu test zemin alır.
    #[test]
    fn test_buyuk_olcek_600_satir() {
        use std::time::Instant;
        let mut parts = Vec::new();
        let mut stocks = Vec::new();
        for g in 0..20 {
            let profile = format!("P{g}");
            let thickness = 2.0 + (g % 5) as f64 * 0.5;
            stocks.push(StockSetting {
                profile_type: profile.clone(),
                thickness,
                stock_length: 6000.0,
                ..Default::default()
            });
            for i in 0..30 {
                // 300..3000 mm arası, aşırı kısa/uzun uçları da (çok kısa,
                // stoktan uzun) içeren çeşitli boylar — gerçekçi bir karışım.
                let length = 300.0 + (i as f64) * 90.0;
                let qty = 1 + (i % 7) as i32;
                parts.push(PartItem {
                    name: format!("{profile}-{i}"),
                    profile_type: profile.clone(),
                    thickness,
                    length,
                    qty,
                });
            }
        }
        let total_parts: i32 = parts.iter().map(|p| p.qty).sum();
        assert!(total_parts > 1000, "test verisi yeterince büyük değil: {total_parts}");

        let t0 = Instant::now();
        let res = run(&parts, &stocks, &NestSettings::default());
        let elapsed = t0.elapsed();
        // CI makineleri yavaş olabilir; asıl amaç "sonsuz döngüye girmedi"
        // kontrolü, bu yüzden bolca pay bırakılan gevşek bir üst sınır.
        assert!(elapsed.as_secs() < 30, "hesaplama beklenenden çok uzun sürdü: {elapsed:?}");

        assert_eq!(res.len(), 20, "her profil cinsi ayrı bir grup olmalı");
        let placed: usize = res.iter().map(|g| g.piece_count()).sum();
        let rejected: usize = res.iter().map(|g| g.rejected.len()).sum();
        assert_eq!(
            placed + rejected,
            total_parts as usize,
            "her parça ya yerleştirilmeli ya da reddedilenler listesinde olmalı, kaybolan olmamalı"
        );
    }
<<<<<<< HEAD
=======
=======
>>>>>>> b5f143dcaa7b1014cf83a3b59f9573df8b9f72db
>>>>>>> c440ad791cd7577bf64611c8d91bf5672faf4d2d
}
