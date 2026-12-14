//! GitHub sürüm kontrolü ve tarayıcı açma.
//!
//! Açılışta ve Hakkında penceresindeki "Kontrol et" düğmesiyle arka planda
//! `releases/latest` API'sine bakar; sonuç [`ReleaseInfo`] olarak kanaldan
//! döner. Güncelleme akışı GitHub sayfası üzerinden yürür (uygulama içinde
//! dosya indirilmez; "Sürümler sayfası" düğmesi tarayıcıyı açar).

use std::sync::mpsc::{channel, Receiver};
use std::thread;
use std::time::Duration;

/// Kurulu sürüm (Cargo.toml).
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

const API_URL: &str = "https://api.github.com/repos/ufuqum/profil-nesting-rs/releases/latest";

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    /// Sürüm etiketi (ör. "v1.10.0").
    pub tag: String,
    /// Sürümler sayfası bağlantısı.
    pub url: String,
}

/// Sürüm kontrolünü arka plan işinde başlatır; sonuç kanaldan tek kez gelir.
pub fn spawn_check() -> Receiver<Result<ReleaseInfo, String>> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        let _ = tx.send(fetch_latest());
    });
    rx
}

fn fetch_latest() -> Result<ReleaseInfo, String> {
    let agent = format!("ProfilNesting/{}", CURRENT_VERSION);
    let resp = ureq::get(API_URL)
        .set("User-Agent", &agent)
        .set("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(10))
        .call()
        .map_err(|e| e.to_string())?;
    let body = resp.into_string().map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let tag = v
        .get("tag_name")
        .and_then(|x| x.as_str())
        .unwrap_or_default()
        .to_string();
    if tag.is_empty() {
        return Err("tag_name yok".into());
    }
    let url = v
        .get("html_url")
        .and_then(|x| x.as_str())
        .unwrap_or(crate::i18n::RELEASES_URL)
        .to_string();
    Ok(ReleaseInfo { tag, url })
}

/// `latest` sürümü `current`'dan yeniyse true ("v" öneki ve -beta son eki yok sayılır).
pub fn is_newer(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.trim()
            .trim_start_matches('v')
            .split('.')
            .map(|p| p.split(['-', '+']).next().unwrap_or("0").parse().unwrap_or(0))
            .collect()
    };
    let (a, b) = (parse(latest), parse(current));
    for i in 0..3 {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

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
/// `url`'nin güvenle açılabilir olup olmadığını denetler: yalnızca
/// `https://github.com/...` adresleri kabul edilir ve kabukça özel anlam
/// taşıyabilecek karakterler (`&`, `|`, `^`, `"`, `%`, boşluk, vb.) reddedilir.
/// Windows'ta `open_url`, adresi `cmd /C start` ile çalıştırır; bu çağrı tek
/// bir komut satırı olarak `cmd.exe` tarafından yeniden yorumlanır, bu yüzden
/// GitHub API'sinden gelen bir adres (`html_url`) beklenmedik biçimde
/// değiştirilmiş olsa bile kabuğa asla özel karakter sızdırılmaz.
fn is_safe_url(url: &str) -> bool {
    url.starts_with("https://github.com/")
        && url.len() < 512
        && url
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_' | '~' | ':' | '/' | '?' | '#' | '@'))
}

/// Bağlantıyı varsayılan tarayıcıda açar. Güvenli olmayan (bkz. [`is_safe_url`])
/// bir adres sessizce yok sayılır; hiçbir şey açılmaz.
pub fn open_url(url: &str) {
    if !is_safe_url(url) {
        return;
    }
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
=======
/// Bağlantıyı varsayılan tarayıcıda açar.
pub fn open_url(url: &str) {
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_newer() {
        assert!(is_newer("v1.11.0", "1.10.0"));
        assert!(is_newer("1.10.1", "1.10.0"));
        assert!(is_newer("2.0.0", "1.99.9"));
        assert!(!is_newer("v1.10.0", "1.10.0"));
        assert!(!is_newer("1.9.0", "1.10.0"));
        assert!(!is_newer("1.10.0-beta", "1.10.0"));
    }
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

    #[test]
    fn test_is_safe_url() {
        // Beklenen, gerçek adresler kabul edilir.
        assert!(is_safe_url(crate::i18n::REPO_URL));
        assert!(is_safe_url(crate::i18n::RELEASES_URL));
        assert!(is_safe_url(crate::i18n::ISSUES_URL));
        assert!(is_safe_url(crate::i18n::AUTHOR_URL));
        assert!(is_safe_url("https://github.com/ufuqum/profil-nesting-rs/releases/tag/v1.12.0"));
        // github.com dışı ve kabuk için özel karakter taşıyan adresler reddedilir.
        assert!(!is_safe_url("https://evil.example.com/"));
        assert!(!is_safe_url("http://github.com/ufuqum/profil-nesting-rs")); // https degil
        assert!(!is_safe_url("https://github.com/x & calc.exe"));
        assert!(!is_safe_url("https://github.com/x\"&calc"));
        assert!(!is_safe_url("https://github.com/%PATH%"));
        assert!(!is_safe_url(""));
    }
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
}
