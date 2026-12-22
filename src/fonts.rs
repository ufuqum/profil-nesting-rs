//! Font yükleme: gömülü font varsa onu kullan, yoksa sistem fontuna düş.
//!
//! Depoda font ikilileri bulunmaz. Derleme makinesinde `assets/fonts/*.ttf` ya da
//! `*.ttf.b64` varsa `build.rs` bunları derlemeye gömer (zip kurulumu böyle çalışır
//! ve çıktı birebir aynıdır). Gömülü font yoksa çalışma anında sistem fontu
//! kullanılır: Windows'ta Arial, Linux'ta Liberation Sans / DejaVu Sans, macOS'ta
//! Arial — tümü Liberation Sans ile metrik uyumludur, çıktı düzeni değişmez.

use std::path::PathBuf;
use std::sync::OnceLock;

#[cfg(has_embedded_fonts)]
static EMBED_REG: &[u8] = include_bytes!(env!("PN_REG_TTF"));
#[cfg(has_embedded_fonts)]
static EMBED_BOLD: &[u8] = include_bytes!(env!("PN_BOLD_TTF"));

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
static FONTS: OnceLock<Result<(&'static [u8], &'static [u8]), String>> = OnceLock::new();

/// (regular, bold) font ikilileri; ilk çağrıda yüklenip ömür boyu saklanır.
///
/// Gömülü font yoksa (bkz. modül başı) ve sistemde de uygun bir font
/// bulunamazsa artık panik ATMAZ: hata, çağıran (PDF/PNG üretimi) tarafından
/// normal bir `Result` olarak ele alınır ve kullanıcıya durum satırında
/// gösterilir — tüm uygulamanın çökmesi yerine yalnız o işlem başarısız olur.
pub fn pair() -> Result<(&'static [u8], &'static [u8]), String> {
    FONTS
        .get_or_init(|| {
            let reg = load(false)?;
            let bold = load(true)?;
            Ok((leak(reg), leak(bold)))
        })
        .clone()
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
static FONTS: OnceLock<(&'static [u8], &'static [u8])> = OnceLock::new();

/// (regular, bold) font ikilileri; ilk çağrıda yüklenip ömür boyu saklanır.
pub fn pair() -> (&'static [u8], &'static [u8]) {
    *FONTS.get_or_init(|| {
        let reg = load(false);
        let bold = load(true);
        (leak(reg), leak(bold))
    })
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
}

fn leak(v: Vec<u8>) -> &'static [u8] {
    Box::leak(v.into_boxed_slice())
}

#[cfg(has_embedded_fonts)]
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
fn load(bold: bool) -> Result<Vec<u8>, String> {
    let e: &[u8] = if bold { EMBED_BOLD } else { EMBED_REG };
    if !e.is_empty() {
        return Ok(e.to_vec());
    }
    system_bytes(bold)
}

#[cfg(not(has_embedded_fonts))]
fn load(bold: bool) -> Result<Vec<u8>, String> {
    system_bytes(bold)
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
fn load(bold: bool) -> Vec<u8> {
    let e: &[u8] = if bold { EMBED_BOLD } else { EMBED_REG };
    if !e.is_empty() {
        return e.to_vec();
    }
    system_bytes(bold).unwrap_or_else(|e| panic!("Font yüklenemedi: {e}"))
}

#[cfg(not(has_embedded_fonts))]
fn load(bold: bool) -> Vec<u8> {
    system_bytes(bold).unwrap_or_else(|e| panic!("Font yüklenemedi: {e}"))
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
}

/// Sistem fontu yolları (sırayla denenir).
fn system_bytes(bold: bool) -> Result<Vec<u8>, String> {
    let name = if bold { "LiberationSans-Bold" } else { "LiberationSans-Regular" };
    let arial = if bold { "arialbd.ttf" } else { "arial.ttf" };
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(windir) = std::env::var("WINDIR") {
        candidates.push(PathBuf::from(windir).join("Fonts").join(arial));
    }
    candidates.push(PathBuf::from(format!(r"C:\Windows\Fonts\{arial}")));
    for base in [
        "/usr/share/fonts/truetype/liberation",
        "/usr/share/fonts/truetype/liberation2",
        "/usr/share/fonts/TTF",
        "/usr/share/fonts/liberation",
    ] {
        candidates.push(PathBuf::from(format!("{base}/{name}.ttf")));
    }
    candidates.push(PathBuf::from(if bold {
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
    } else {
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    }));
    candidates.push(PathBuf::from(format!(
        "/System/Library/Fonts/Supplemental/{}",
        if bold { "Arial Bold.ttf" } else { "Arial.ttf" }
    )));
    for c in &candidates {
        if let Ok(data) = std::fs::read(c) {
            if data.len() > 1000 {
                return Ok(data);
            }
        }
    }
    Err(format!(
        "sistem fontu bulunamadı (arılanan: {} …). assets/fonts altına {} koyun.",
        candidates.first().map(|p| p.display().to_string()).unwrap_or_default(),
        if bold { "LiberationSans-Bold.ttf" } else { "LiberationSans-Regular.ttf" }
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fonts_loadable() {
<<<<<<< HEAD
        let (reg, bold) = pair().expect("test ortamında font bulunmalı");
=======
<<<<<<< HEAD
        let (reg, bold) = pair().expect("test ortamında font bulunmalı");
=======
<<<<<<< HEAD
        let (reg, bold) = pair().expect("test ortamında font bulunmalı");
=======
<<<<<<< HEAD
        let (reg, bold) = pair().expect("test ortamında font bulunmalı");
=======
<<<<<<< HEAD
        let (reg, bold) = pair().expect("test ortamında font bulunmalı");
=======
<<<<<<< HEAD
        let (reg, bold) = pair().expect("test ortamında font bulunmalı");
=======
<<<<<<< HEAD
        let (reg, bold) = pair().expect("test ortamında font bulunmalı");
=======
<<<<<<< HEAD
        let (reg, bold) = pair().expect("test ortamında font bulunmalı");
=======
        let (reg, bold) = pair();
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        assert!(reg.len() > 10000, "regular font yüklendi ({})", reg.len());
        assert!(bold.len() > 10000, "bold font yüklendi ({})", bold.len());
        // Türkçe glifleri var mı? (ı İ ğ ş ç ö ü) — 0. indeks .notdef'tir
        let f = fontdue::Font::from_bytes(
            reg,
            fontdue::FontSettings { collection_index: 0, scale: 40.0, load_substitutions: true },
        )
        .expect("regular font parse");
        for ch in ['ı', 'İ', 'ğ', 'ş', 'ç', 'ö', 'ü'] {
            assert!(f.lookup_glyph_index(ch) != 0, "glif eksik: {ch}");
        }
    }
}
