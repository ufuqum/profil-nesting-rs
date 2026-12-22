//! GitHub sürüm kontrolü ve tarayıcı açma.
//!
//! Açılışta ve Hakkında penceresindeki "Kontrol et" düğmesiyle arka planda
//! `releases/latest` API'sine bakar; sonuç [`ReleaseInfo`] olarak kanaldan
//! döner. Güncelleme akışı GitHub sayfası üzerinden yürür (uygulama içinde
//! dosya indirilmez; "Sürümler sayfası" düğmesi tarayıcıyı açar).

<<<<<<< HEAD
use std::io::Read;
use std::path::{Path, PathBuf};
=======
<<<<<<< HEAD
use std::io::Read;
use std::path::{Path, PathBuf};
=======
<<<<<<< HEAD
use std::io::Read;
use std::path::{Path, PathBuf};
=======
<<<<<<< HEAD
use std::io::Read;
use std::path::{Path, PathBuf};
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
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
    /// Windows x64 zip varlığının doğrudan indirme adresi (varsa).
    /// `release.yml` iş akışının ürettiği `ProfilNesting-vX.Y.Z-windows-x64.zip`
    /// adlı varlık aranır; böyle bir varlık yoksa (ör. taslak/el ile açılmış
    /// bir sürümse) `None` olur ve uygulama içi güncelleme sunulmaz.
    pub asset_url: Option<String>,
    /// GitHub'ın bildirdiği varlık boyutu (bayt) — indirilen dosyanın
    /// bütünlüğünü kabaca denetlemek için.
    pub asset_size: Option<u64>,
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
    let mut asset_url = None;
    let mut asset_size = None;
    if let Some(assets) = v.get("assets").and_then(|a| a.as_array()) {
        for a in assets {
            let name = a.get("name").and_then(|x| x.as_str()).unwrap_or("");
            if name.ends_with("windows-x64.zip") {
                asset_url = a.get("browser_download_url").and_then(|x| x.as_str()).map(|s| s.to_string());
                asset_size = a.get("size").and_then(|x| x.as_u64());
                break;
            }
        }
    }
    Ok(ReleaseInfo { tag, url, asset_url, asset_size })
}

/// İndirmeyi arka plan işinde başlatır; sonuç (yeni exe'nin geçici yolu ya
/// da hata) kanaldan tek kez gelir. Hiçbir dosya DEĞİŞTİRİLMEZ — yalnız
/// geçici bir konuma indirilir; gerçek değiştirme [`apply_update_and_restart`]
/// çağrıldığında, uygulama kapanırken olur.
pub fn spawn_download(info: ReleaseInfo) -> Receiver<Result<PathBuf, String>> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        let _ = tx.send(download_update(&info));
    });
    rx
}

/// GitHub Release'deki Windows x64 zip'ini indirip içinden `ProfilNesting.exe`
/// dosyasını çıkararak `%TEMP%`'e yazar; o yolu döner. Üç bütünlük kontrolü
/// yapılır: (1) indirilen bayt sayısı GitHub'ın bildirdiği boyutun en az
/// yarısı mı (yarım/kesik inme tespiti), (2) zip gerçekten açılabiliyor ve
/// içinde `ProfilNesting.exe` var mı, (3) çıkarılan dosyanın ilk baytları bir
/// Windows çalıştırılabilirinin imzasıyla ("MZ") başlıyor mu.
fn download_update(info: &ReleaseInfo) -> Result<PathBuf, String> {
    let asset_url = info
        .asset_url
        .as_deref()
        .ok_or_else(|| crate::i18n::t("Bu sürüm için indirilebilir bir Windows paketi bulunamadı."))?;
    // GitHub'ın kendi barındırdığı adresler dışına asla istek atma.
    if !asset_url.starts_with("https://github.com/") && !asset_url.starts_with("https://objects.githubusercontent.com/") {
        return Err(crate::i18n::t("Beklenmeyen indirme adresi."));
    }
    let agent = format!("ProfilNesting/{}", CURRENT_VERSION);
    let resp = ureq::get(asset_url)
        .set("User-Agent", &agent)
        .timeout(Duration::from_secs(120))
        .call()
        .map_err(|e| e.to_string())?;
    let mut bytes: Vec<u8> = Vec::new();
    // 200 MB üst sınır: hem bir güvenlik önlemi hem de gerçekçi bir tavan
    // (gerçek paket birkaç on MB).
    resp.into_reader()
        .take(200 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if let Some(expected) = info.asset_size {
        if (bytes.len() as u64) < expected / 2 {
            return Err(crate::i18n::t("İndirilen dosya eksik görünüyor (boyut uyuşmuyor)."));
        }
    }
    let cursor = std::io::Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor).map_err(|e| e.to_string())?;
    let mut exe_bytes = Vec::new();
    {
        let mut exe_entry = archive
            .by_name("ProfilNesting.exe")
            .map_err(|_| crate::i18n::t("Zip içinde ProfilNesting.exe bulunamadı."))?;
        exe_entry.read_to_end(&mut exe_bytes).map_err(|e| e.to_string())?;
    }
    if exe_bytes.len() < 1024 || &exe_bytes[0..2] != b"MZ" {
        return Err(crate::i18n::t("İndirilen dosya geçerli bir Windows programı gibi görünmüyor."));
    }
    let out_path = std::env::temp_dir().join(format!("ProfilNesting-{}-yeni.exe", info.tag));
    std::fs::write(&out_path, &exe_bytes).map_err(|e| e.to_string())?;
    Ok(out_path)
}

/// `download_update` ile indirilmiş yeni exe'yi şu an çalışan exe'nin üzerine
/// yazar ve uygulamayı yeniden başlatır.
///
/// Çalışan bir .exe kendi kendini silip üzerine yazamaz (Windows dosyayı
/// kilitler); bu yüzden burada ayrık (detached), kısa bir .bat betiği
/// oluşturulup başlatılır: betik birkaç saniye bu sürecin tamamen kapanmasını
/// bekler (dosya kilidi kalkana dek yeniden dener), eski exe'yi yenisiyle
/// değiştirir, yeni sürümü başlatır ve kendini siler.
///
/// Başarılıysa bu fonksiyon DÖNMEZ: süreç `std::process::exit(0)` ile hemen
/// kapanır (asıl dosya değiştirme işi ayrık betikte, bu süreç kapandıktan
/// sonra devam eder). Yalnız betik OLUŞTURULAMAZSA/BAŞLATILAMAZSA hata döner.
pub fn apply_update_and_restart(new_exe: &Path) -> Result<(), String> {
    #[cfg(not(target_os = "windows"))]
    {
        let _ = new_exe;
        Err(crate::i18n::t("Bu platformda uygulama içinden otomatik güncelleme desteklenmiyor."))
    }
    #[cfg(target_os = "windows")]
    {
        let current = std::env::current_exe().map_err(|e| e.to_string())?;
        let current_s = current.to_str().ok_or_else(|| crate::i18n::t("Geçersiz dosya yolu."))?;
        let new_s = new_exe.to_str().ok_or_else(|| crate::i18n::t("Geçersiz dosya yolu."))?;
        // `SET "VAR=değer"` biçimi çoğu özel karakteri (boşluk dahil) sorunsuz
        // taşır, ama tırnak ve % toplu iş yorumlamasını bozabileceğinden
        // (yanlışlıkla komut enjeksiyonuna değil ama betiğin çökmesine yol
        // açar) böyle bir yol varsa güvenli tarafta kalıp işlemi reddediyoruz.
        if [current_s, new_s].iter().any(|s| s.contains('"') || s.contains('%')) {
            return Err(crate::i18n::t(
                "Dosya yolunda desteklenmeyen bir karakter var (tırnak veya %); otomatik güncelleme yapılamadı. Lütfen \"Sürümler sayfası\"ndan elle indirin.",
            ));
        }
        let bat_path = std::env::temp_dir().join("profil-nesting-guncelleme.bat");
        let script = format!(
            "@echo off\r\n\
             setlocal\r\n\
             set \"OLD={current_s}\"\r\n\
             set \"NEW={new_s}\"\r\n\
             set count=0\r\n\
             :retry\r\n\
             set /a count+=1\r\n\
             copy /y \"%NEW%\" \"%OLD%\" >nul 2>&1\r\n\
             if not errorlevel 1 goto done\r\n\
             if %count% GEQ 40 goto fail\r\n\
             ping -n 2 127.0.0.1 >nul\r\n\
             goto retry\r\n\
             :done\r\n\
             del \"%NEW%\" >nul 2>&1\r\n\
             start \"\" \"%OLD%\"\r\n\
             goto cleanup\r\n\
             :fail\r\n\
             echo Guncelleme basarisiz: dosya degistirilemedi, program hala acik olabilir. > \"%TEMP%\\profil-nesting-guncelleme-hata.txt\"\r\n\
             start \"\" \"%OLD%\"\r\n\
             :cleanup\r\n\
             (goto) 2>nul & del \"%~f0\"\r\n"
        );
        std::fs::write(&bat_path, script).map_err(|e| e.to_string())?;
        let bat_s = bat_path.to_str().ok_or_else(|| crate::i18n::t("Geçersiz dosya yolu."))?;
        std::process::Command::new("cmd")
            .args(["/C", "start", "", "/MIN", bat_s])
            .spawn()
            .map_err(|e| e.to_string())?;
        std::process::exit(0);
    }
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
=======
    Ok(ReleaseInfo { tag, url })
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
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
<<<<<<< HEAD
=======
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
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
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
<<<<<<< HEAD
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da

    #[test]
    fn test_download_update_rejects_foreign_host() {
        // Güvenlik: `asset_url` yalnızca GitHub'ın kendi barındırdığı adreslerden
        // olabilir; bu kontrol gerçek bir ağ isteği yapılmadan ÖNCE çalışır,
        // bu yüzden ağ erişimi olmadan (CI dahil) güvenle test edilebilir.
        let info = ReleaseInfo {
            tag: "v1.12.0".into(),
            url: crate::i18n::RELEASES_URL.into(),
            asset_url: Some("https://evil.example.com/ProfilNesting.exe".into()),
            asset_size: Some(1024),
        };
        let err = download_update(&info).expect_err("yabancı konak reddedilmeli");
        assert!(err.contains("adres") || err.contains("address"), "beklenmeyen hata metni: {err}");
    }

    #[test]
    fn test_download_update_requires_asset() {
        let info = ReleaseInfo { tag: "v1.12.0".into(), url: crate::i18n::RELEASES_URL.into(), asset_url: None, asset_size: None };
        assert!(download_update(&info).is_err());
    }
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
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
