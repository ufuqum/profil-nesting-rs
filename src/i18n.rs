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
<<<<<<< HEAD
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
=======
<<<<<<< HEAD
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
=======
<<<<<<< HEAD
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
=======
<<<<<<< HEAD
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
=======
<<<<<<< HEAD
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
=======
<<<<<<< HEAD
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
=======
<<<<<<< HEAD
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
=======
<<<<<<< HEAD
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
=======
use std::sync::atomic::{AtomicU8, Ordering};
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
use std::sync::OnceLock;

/// Uygulama deposu (Hakkında penceresi ve güncelleme modülü kullanır).
pub const REPO_URL: &str = "https://github.com/ufuqum/profil-nesting-rs";
/// Sürümler sayfası.
pub const RELEASES_URL: &str = "https://github.com/ufuqum/profil-nesting-rs/releases/latest";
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
/// Hata/istek bildirme sayfası (Hakkında penceresi kullanır).
pub const ISSUES_URL: &str = "https://github.com/ufuqum/profil-nesting-rs/issues";
/// Geliştiricinin GitHub profili (Hakkında penceresi kullanır).
pub const AUTHOR_URL: &str = "https://github.com/ufuqum";
/// Geliştirici kullanıcı adı (Hakkında penceresinde gösterilir).
pub const AUTHOR_NAME: &str = "ufuqum";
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Tr,
    En,
}

static LANG: AtomicU8 = AtomicU8::new(0); // 0 = TR, 1 = EN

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
/// Koyu tema açık mı? (bkz. `models::theme`, Hakkında sayfasındaki anahtar)
static DARK: AtomicU8 = AtomicU8::new(0); // 0 = açık, 1 = koyu

/// Koyu tema etkin mi?
pub fn dark_mode() -> bool {
    DARK.load(Ordering::Relaxed) == 1
}

/// Koyu temayı açar/kapatır ve tercihi kalıcıya yazar.
pub fn set_dark_mode(on: bool) {
    let v = if on { 1 } else { 0 };
    if DARK.swap(v, Ordering::Relaxed) != v {
        save_prefs();
    }
}

/// Arayüz yakınlaştırma çarpanı (f32 bit deseni olarak saklanır).
static ZOOM_BITS: AtomicU32 = AtomicU32::new(0x3F800000); // f32::to_bits(1.0)
/// İzin verilen yakınlaştırma aralığı.
pub const ZOOM_MIN: f32 = 0.8;
pub const ZOOM_MAX: f32 = 1.6;

/// Geçerli arayüz yakınlaştırma çarpanı (1.0 = normal boyut).
pub fn zoom() -> f32 {
    f32::from_bits(ZOOM_BITS.load(Ordering::Relaxed))
}

/// Yakınlaştırmayı ayarlar (aralığa kırpılır) ve tercihi kalıcıya yazar.
pub fn set_zoom(z: f32) {
    let clamped = z.clamp(ZOOM_MIN, ZOOM_MAX);
    let bits = clamped.to_bits();
    if ZOOM_BITS.swap(bits, Ordering::Relaxed) != bits {
        save_prefs();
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
=======
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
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

<<<<<<< HEAD
/// Açılışta settings.json'dan dili ve yakınlaştırma tercihini yükler.
=======
<<<<<<< HEAD
/// Açılışta settings.json'dan dili ve yakınlaştırma tercihini yükler.
=======
<<<<<<< HEAD
/// Açılışta settings.json'dan dili ve yakınlaştırma tercihini yükler.
=======
<<<<<<< HEAD
/// Açılışta settings.json'dan dili ve yakınlaştırma tercihini yükler.
=======
<<<<<<< HEAD
/// Açılışta settings.json'dan dili ve yakınlaştırma tercihini yükler.
=======
<<<<<<< HEAD
/// Açılışta settings.json'dan dili ve yakınlaştırma tercihini yükler.
=======
<<<<<<< HEAD
/// Açılışta settings.json'dan dili ve yakınlaştırma tercihini yükler.
=======
<<<<<<< HEAD
/// Açılışta settings.json'dan dili ve yakınlaştırma tercihini yükler.
=======
/// Açılışta settings.json'dan dili yükler.
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
pub fn load_prefs() {
    let Some(p) = prefs_path() else { return };
    if let Ok(txt) = std::fs::read_to_string(&p) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
            if v.get("lang").and_then(|x| x.as_str()) == Some("en") {
                LANG.store(1, Ordering::Relaxed);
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
            if let Some(z) = v.get("zoom").and_then(|x| x.as_f64()) {
                ZOOM_BITS.store((z as f32).clamp(ZOOM_MIN, ZOOM_MAX).to_bits(), Ordering::Relaxed);
            }
            if v.get("dark").and_then(|x| x.as_bool()) == Some(true) {
                DARK.store(1, Ordering::Relaxed);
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
=======
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        }
    }
}

<<<<<<< HEAD
/// Dil, yakınlaştırma ve tema tercihini settings.json'a yazar.
=======
<<<<<<< HEAD
/// Dil, yakınlaştırma ve tema tercihini settings.json'a yazar.
=======
<<<<<<< HEAD
/// Dil, yakınlaştırma ve tema tercihini settings.json'a yazar.
=======
<<<<<<< HEAD
/// Dil, yakınlaştırma ve tema tercihini settings.json'a yazar.
=======
<<<<<<< HEAD
/// Dil, yakınlaştırma ve tema tercihini settings.json'a yazar.
=======
<<<<<<< HEAD
/// Dil, yakınlaştırma ve tema tercihini settings.json'a yazar.
=======
<<<<<<< HEAD
/// Dil, yakınlaştırma ve tema tercihini settings.json'a yazar.
=======
<<<<<<< HEAD
/// Dil, yakınlaştırma ve tema tercihini settings.json'a yazar.
=======
/// Dil tercihini settings.json'a yazar.
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
pub fn save_prefs() {
    if let Some(p) = prefs_path() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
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
        let json = format!(
            "{{\"lang\":\"{}\",\"zoom\":{:.3},\"dark\":{}}}",
            if is_en() { "en" } else { "tr" },
            zoom(),
            dark_mode()
        );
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
        let json = format!("{{\"lang\":\"{}\"}}", if is_en() { "en" } else { "tr" });
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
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

    /// `i18n::t("...")` ile çağrılan her Türkçe dizgenin DICT'te bir
    /// İngilizce karşılığı olmalı; aksi halde İngilizce arayüzde o metin
    /// sessizce Türkçe kalır (bkz. `t`'nin `None => s.to_string()` dalı).
    /// `t_section` ve `tfmt!` kapsam dışıdır: ikisi de DICT'e bakmaz, kendi
    /// çevirisini doğrudan taşır. Kaynak metni elle (regex/string arama ile)
    /// ayrıştırmak yerine gerçek bir Rust ayrıştırıcısı (`syn`, yalnız
    /// dev-dependency) kullanılır — aksi halde `\` ile bölünen çok satırlı
    /// dizgeler (bu dosyada çok sayıda var) yanlış ayrıştırılır.
    #[test]
    fn eksik_ceviri_yok() {
        let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut missing: Vec<String> = Vec::new();
        let entries = std::fs::read_dir(&src_dir).expect("src dizini okunamadı");
        for entry in entries {
            let path = entry.expect("dizin girdisi okunamadı").path();
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            // i18n.rs (bu dosya) ve i18n_dict.rs çeviri altyapısının kendisidir,
            // kullanıcıya gösterilen çağrı yeri değildir; taranmaz.
            let file_name = path.file_name().unwrap().to_string_lossy().to_string();
            if file_name == "i18n.rs" || file_name == "i18n_dict.rs" {
                continue;
            }
            let content = std::fs::read_to_string(&path).unwrap_or_default();
            let Ok(file) = syn::parse_file(&content) else { continue };
            let mut visitor = TCallVisitor::default();
            syn::visit::visit_file(&mut visitor, &file);
            for key in visitor.found {
                if super::dict().get(key.as_str()).is_none() {
                    let line = format!("{file_name}: {key:?}");
                    if !missing.contains(&line) {
                        missing.push(line);
                    }
                }
            }
        }
        assert!(missing.is_empty(), "DICT'te eksik çeviriler var:\n{}", missing.join("\n"));
    }

    #[derive(Default)]
    struct TCallVisitor {
        found: Vec<String>,
    }

    impl<'ast> syn::visit::Visit<'ast> for TCallVisitor {
        fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
            // Çağrılan yolun SON parçası tam olarak "t" olmalı (ör. `i18n::t`,
            // `crate::i18n::t`); bu, `t_section` ile karışmayı ident eşitliğiyle
            // (alt dizge araması değil) kesin olarak önler.
            if let syn::Expr::Path(p) = &*node.func {
                if let Some(last) = p.path.segments.last() {
                    if last.ident == "t" {
                        if let Some(syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. })) = node.args.first() {
                            self.found.push(s.value());
                        }
                    }
                }
            }
            syn::visit::visit_expr_call(self, node);
        }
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
}
