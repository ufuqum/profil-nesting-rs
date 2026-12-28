//! Derleme yardımcıları.
//! - Windows'ta .exe'ye uygulama simgesini gömer (C# csproj <ApplicationIcon> karşılığı).
//! - Fontlar ve simge, depoda metin dostu .b64 dosyaları olarak durur; gerçek ikili
//!   dosya (app.ico, assets/fonts/*.ttf) ağaçta varsa doğrudan kullanılır, yoksa
//!   .b64'ten OUT_DIR'e açılır ve yolları rustc-env ile derlemeye bildirilir.
//!   Böylece depo yalnızca metin dosyalarıyla taşınabilir (GitHub yüklemesi için).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Standart base64 çözücü (boşluk/satır sonu karakterlerini atlar).
fn b64_decode(s: &str) -> Vec<u8> {
    fn val(c: u8) -> u32 {
        match c {
            b'A'..=b'Z' => (c - b'A') as u32,
            b'a'..=b'z' => (c - b'a' + 26) as u32,
            b'0'..=b'9' => (c - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => 0,
        }
    }
    let bytes: Vec<u8> = s.bytes().filter(|b| !b" \t\r\n=".contains(b)).collect();
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4 + 3);
    for chunk in bytes.chunks(4) {
        if chunk.len() < 2 {
            break;
        }
        let mut buf = 0u32;
        for (i, c) in chunk.iter().enumerate() {
            buf |= val(*c) << (18 - 6 * i);
        }
        out.push((buf >> 16) as u8);
        if chunk.len() > 2 {
            out.push((buf >> 8) as u8);
        }
        if chunk.len() > 3 {
            out.push(buf as u8);
        }
    }
    out
}

/// İkili varsa doğrudan (mutlak) yolunu döner; yoksa .b64 karşılığını OUT_DIR'e açar.
/// Dönen yol include_bytes!(env!(...)) ile kullanılır; include_bytes! yolu kaynak
/// dosyasına göre çözümlendiğinden mutlak yol zorunludur. Ne ikili ne .b64 varsa
/// boş dizge döner (arayan, gömüsüz derlemeye düşer).
fn prepare(direct: &str, b64: &str, out: &Path) -> String {
    let direct_path = PathBuf::from(direct);
    if direct_path.exists() {
        return direct_path
            .canonicalize()
            .unwrap_or_else(|_| direct_path.clone())
            .to_string_lossy()
            .into_owned();
    }
    match fs::read_to_string(b64) {
        Ok(txt) => {
            let data = b64_decode(&txt);
            fs::write(out, &data).unwrap_or_else(|e| panic!("{} yazılamadı: {e}", out.display()));
            out.canonicalize().unwrap_or_else(|_| out.to_path_buf()).to_string_lossy().into_owned()
        }
        Err(_) => String::new(),
    }
}

/// prepare ile aynı; kaynak hiç yoksa (ikili de .b64 de) None döner — zorunlu olmayan varlıklar için.
fn prepare_opt(direct: &str, b64: &str, out: &Path) -> Option<String> {
    let p = prepare(direct, b64, out);
    if p.is_empty() { None } else { Some(p) }
}

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    let reg = prepare(
        "assets/fonts/LiberationSans-Regular.ttf",
        "assets/fonts/LiberationSans-Regular.ttf.b64",
        &out_dir.join("LiberationSans-Regular.ttf"),
    );
    let bold = prepare(
        "assets/fonts/LiberationSans-Bold.ttf",
        "assets/fonts/LiberationSans-Bold.ttf.b64",
        &out_dir.join("LiberationSans-Bold.ttf"),
    );

    // custom cfg'nin bilincli oldugunu bildir (rust 1.80+ check-cfg)
    println!("cargo::rustc-check-cfg=cfg(has_embedded_fonts)");
    if !reg.is_empty() && !bold.is_empty() {
        println!("cargo:rustc-env=PN_REG_TTF={reg}");
        println!("cargo:rustc-env=PN_BOLD_TTF={bold}");
        println!("cargo:rustc-cfg=has_embedded_fonts");
    } else {
        println!("cargo:warning=Font ikilileri yok; derleme sistem fontuyla calisacak (Windows: Arial).");
    }

    let icon = prepare_opt("app.ico", "app.ico.b64", &out_dir.join("app.ico"));
    if let Some(icon) = &icon {
        println!("cargo:rustc-env=PN_ICON={icon}");
    }
    for p in [
        "build.rs",
        "app.ico",
        "app.ico.b64",
        "assets/fonts/LiberationSans-Regular.ttf",
        "assets/fonts/LiberationSans-Regular.ttf.b64",
        "assets/fonts/LiberationSans-Bold.ttf",
        "assets/fonts/LiberationSans-Bold.ttf.b64",
    ] {
        println!("cargo:rerun-if-changed={p}");
    }

    // Windows'ta .exe'ye uygulama simgesini göm (C# csproj içindeki <ApplicationIcon> karşılığı).
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" {
        let icon = icon.unwrap_or_else(|| "app.ico".to_string());
        match winresource::WindowsResource::new().set_icon(&icon).compile() {
            Ok(()) => println!("cargo:warning=app.ico exe'ye gömüldü."),
            Err(e) => println!("cargo:warning=app.ico gömülemedi: {e}"),
        }
    }
}
