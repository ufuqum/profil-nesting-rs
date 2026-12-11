//! TR/EN çift dil altyapısı.
//!
//! Anahtar = Türkçe arayüz dizgesi. `t("Parçalar")` Türkçe arayüzde dizgeyi
//! olduğu gibi, İngilizce arayüzde sözlükteki karşılığını döner. Sözlükte
//! bulunmayan dizgeler değiştirilmeden geçer (güvenli bozulma).
//!
//! Dil tercihi `settings.json` içinde kalıcıdır (veri dizini).
//! Biçimli dizgeler için [`tfmt!`] makrosu kullanılır: format! imzasını
//! korur, literal dallanması sayesinde `{}`/`{:..}` belirticileri çalışır.
//! Ek arg verilmeyen çağrıda `{ad}` biçimli isimli yer tutucular, çağrı
//! yerindeki aynı adlı değişkenden yakalanır (inline format capture).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// Uygulama deposu (Hakkında penceresi ve güncelleme modülü kullanır).
pub const REPO_URL: &str = "https://github.com/ufuqum/profil-nesting-rs";
/// Sürümler sayfası.
pub const RELEASES_URL: &str = "https://github.com/ufuqum/profil-nesting-rs/releases/latest";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Tr,
    En,
}

static LANG: AtomicU8 = AtomicU8::new(0); // 0 = TR, 1 = EN

/// İngilizce arayüz etkin mi?
pub fn is_en() -> bool {
    LANG.load(Ordering::Relaxed) == 1
}

pub fn lang() -> Lang {
    if is_en() { Lang::En } else { Lang::Tr }
}

/// Dili değiştirir ve tercihi kalıcıya yazar.
pub fn set_lang(l: Lang) {
    let v = if matches!(l, Lang::En) { 1 } else { 0 };
    if LANG.swap(v, Ordering::Relaxed) != v {
        save_prefs();
    }
}

fn dict() -> &'static HashMap<&'static str, &'static str> {
    static D: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    D.get_or_init(|| DICT.iter().copied().collect())
}

/// Arayüz dizgesini geçerli dile çevirir (anahtar = Türkçe dizge).
pub fn t(s: &str) -> String {
    if is_en() {
        match dict().get(s) {
            Some(v) => (*v).to_string(),
            None => s.to_string(),
        }
    } else {
        s.to_string()
    }
}

/// Teklif satır bölümü anahtarlarının görünümü. Veride "Malzeme"/"Kesim"/"Ek"
/// kalır (quote.rs karşılaştırmaları buna bağlı); yalnız gösterim çevrilir.
pub fn t_section(s: &str) -> String {
    if is_en() {
        match s {
            "Malzeme" => "Material".into(),
            "Kesim" => "Cutting".into(),
            "Ek" => "Extras".into(),
            _ => s.to_string(),
        }
    } else {
        s.to_string()
    }
}

// ------------------------------------------------------------ tercihler

fn prefs_path() -> Option<PathBuf> {
    let mut p = crate::quote::data_dir();
    p.push("settings.json");
    Some(p)
}

/// Açılışta settings.json'dan dili yükler.
pub fn load_prefs() {
    let Some(p) = prefs_path() else { return };
    if let Ok(txt) = std::fs::read_to_string(&p) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
            if v.get("lang").and_then(|x| x.as_str()) == Some("en") {
                LANG.store(1, Ordering::Relaxed);
            }
        }
    }
}

/// Dil tercihini settings.json'a yazar.
pub fn save_prefs() {
    if let Some(p) = prefs_path() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let json = format!("{{\"lang\":\"{}\"}}", if is_en() { "en" } else { "tr" });
        let _ = std::fs::write(&p, json);
    }
}

/// Biçimli dizge çevirisi: `tfmt!("{} parça", "{} parts", n)` ya da isimli:
/// `tfmt!("{ad} parça", "{ad} parts", ad = ad)`. Ek arg verilmeyen çağrıda
/// `{ad}` biçimli isimli yer tutucular, çağrı yerindeki aynı adlı değişkenden
/// yakalanır (inline format capture). Literal dallanması kullandığı için
/// `{:>8}` gibi belirticiler aynen çalışır.
#[macro_export]
macro_rules! tfmt {
    ($tr:literal, $en:literal, $($arg:tt)*) => {
        if $crate::i18n::is_en() { format!($en, $($arg)*) } else { format!($tr, $($arg)*) }
    };
    ($tr:literal, $en:literal) => {
        if $crate::i18n::is_en() { format!($en) } else { format!($tr) }
    };
}

// ------------------------------------------------------------ sözlük
// i18n_dict.rs betikle üretilir: static DICT: &[(&str, &str)] = &[ ... ];
include!("i18n_dict.rs");

#[cfg(test)]
mod tests {
    // Not: dil tercihi genel durumdadır; bu yüzden testler iki dili de
    // kapsayacak biçimde yazıldı (iki dalda aynı beklenen dizge).
    #[test]
    fn tfmt_pozisyonel_arg() {
        assert_eq!(crate::tfmt!("{} parça", "{} parts", 5), "5 parça");
    }

    #[test]
    fn tfmt_isimli_arg() {
        assert_eq!(
            crate::tfmt!("{ad}: {n}", "{ad}: {n}", ad = "X", n = 2),
            "X: 2"
        );
    }

    #[test]
    fn tfmt_inline_yakalama() {
        let ad = "Kutu";
        let n = 3;
        assert_eq!(crate::tfmt!("{ad} x {n}", "{ad} x {n}"), "Kutu x 3");
    }

    #[test]
    fn tfmt_yer_tutucusuz() {
        let r = crate::tfmt!("Parçalar", "Parts");
        assert!(r == "Parçalar" || r == "Parts");
    }
}
