//! Profil Nesting – Kesim Planı (Rust / egui) — C# Program.cs karşılığı.
//! Modüller `profil_nesting` kütüphanesi olarak derlenir; ana ikili yalnızca
//! pencereyi açar (entegrasyon testleri de kütüphaneyi kullanır).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use profil_nesting::{app, render};

fn main() -> Result<(), eframe::Error> {
    // dil tercihi erken yükle: pencere başlığı da seçili dilde açılsın
    profil_nesting::i18n::load_prefs();

    // pencere simgesi: uygulama simgesini programatik üret (C# AppIcon.CreateIcon karşılığı)
    let (w, h, rgba) = render::app_icon_rgba(64);
    let icon = egui::IconData { width: w, height: h, rgba };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(profil_nesting::i18n::t("Profil Nesting – Kesim Planı"))
            .with_inner_size([1400.0, 880.0])
            .with_min_inner_size([1150.0, 680.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "Profil Nesting – Kesim Planı",
        options,
        Box::new(|_cc| Ok(Box::new(app::App::new()))),
    )
}
