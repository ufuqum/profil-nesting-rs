//! egui arayüzü — baştan tasarlanmış modern sürüm (v2).
//! C# MainForm / Ui.cs / PlanPanel / BulkEditForm / ReportInfoForm karşılığı.
//!
//! Tasarım sistemi:
//!   • Koyu lacivert kenar çubuğu (rozetli menü öğeleri)
//!   • Kart tabanlı sayfa düzeni (başlık + açıklama + ayraç)
//!   • Başlığı koyu, satırları zebra desenli, hover/seçim vurgulu tablolar
//!   • Her satırda sıra numarası ve hızlı silme (×) düğmesi
//!   • Boş durum yer tutucuları, uyarı şeritleri, istatistik kartları

use crate::app::{Action, App, BulkEditState, Modal, Page, TYPE_PRESETS};
use crate::fmt::{fmt_n, fmt_n1, fmt_n2};
use crate::models::theme;
use egui::{
    Align, Align2, Button, CentralPanel, Color32, ComboBox, CornerRadius, Context, DragValue,
    FontId, Frame, Id, Key, Label, Layout, Margin, Panel, Popup, Rect, RichText, ScrollArea, Sense,
    Stroke, TextEdit, UiBuilder, Vec2,
};

const SIDE_W: f32 = 232.0;
const TOP_H: f32 = 64.0;
const STATUS_H: f32 = 28.0;
const HEAD_H: f32 = 38.0; // tablo başlık yüksekliği
const ROW_H: f32 = 48.0; // tablo satır yüksekliği (nefes alan satırlar)
const RAD: f32 = 10.0; // kart köşe yarıçapı

pub fn update(app: &mut App, ui: &mut egui::Ui) {
    let ctx: Context = ui.ctx().clone();
    apply_style(&ctx);
    app.tick(&ctx);

    // ---- kısayollar
<<<<<<< HEAD
    let (f5, ctrl_s, ctrl_o, ctrl_n, ctrl_z, ctrl_y, ctrl_d, del_key, close_req) = ctx.input(|i| {
=======
<<<<<<< HEAD
    let (f5, ctrl_s, ctrl_o, ctrl_n, ctrl_z, ctrl_y, ctrl_d, del_key, close_req) = ctx.input(|i| {
=======
<<<<<<< HEAD
    let (f5, ctrl_s, ctrl_o, ctrl_n, ctrl_z, ctrl_y, ctrl_d, del_key, close_req) = ctx.input(|i| {
=======
<<<<<<< HEAD
    let (f5, ctrl_s, ctrl_o, ctrl_n, ctrl_z, ctrl_y, ctrl_d, del_key, close_req) = ctx.input(|i| {
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
    // O1: kısayollar bir onay/bilgi penceresi açıkken çalışmaz (modalın tuttuğu
    // satır indeksleri bayatlayıp yanlış satıra uygulanabiliyordu); Ctrl+Z/Y/D
    // ayrıca bir metin kutusu/hücre odaktayken çalışmaz ki metin geri alması ile
    // parça listesi geri alması karışmasın (Delete tuşu bu denetimi zaten yapıyordu).
    let (f5, ctrl_s, ctrl_o, ctrl_n, ctrl_z, ctrl_y, ctrl_d, del_key, close_req) = ctx.input(|i| {
<<<<<<< HEAD
=======
=======
<<<<<<< HEAD
    let (f5, ctrl_s, ctrl_o, ctrl_n, ctrl_z, ctrl_y, ctrl_d, del_key, close_req) = ctx.input(|i| {
=======
<<<<<<< HEAD
    let (f5, ctrl_s, ctrl_o, ctrl_n, ctrl_z, ctrl_y, ctrl_d, del_key, close_req) = ctx.input(|i| {
=======
    let (f5, ctrl_s, ctrl_o, ctrl_n, ctrl_z, ctrl_y, ctrl_d, close_req) = ctx.input(|i| {
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        (
            i.key_pressed(Key::F5),
            i.modifiers.ctrl && i.key_pressed(Key::S),
            i.modifiers.ctrl && i.key_pressed(Key::O),
            i.modifiers.ctrl && i.key_pressed(Key::N),
            i.modifiers.ctrl && i.key_pressed(Key::Z),
            i.modifiers.ctrl && i.key_pressed(Key::Y),
            i.modifiers.ctrl && i.key_pressed(Key::D),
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
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            i.key_pressed(Key::Delete),
            i.viewport().close_requested(),
        )
    });
<<<<<<< HEAD
    if f5 {
        app.calc_pending = true;
    }
=======
<<<<<<< HEAD
    if f5 {
        app.calc_pending = true;
    }
=======
<<<<<<< HEAD
    if f5 {
        app.calc_pending = true;
    }
=======
<<<<<<< HEAD
    if f5 {
        app.calc_pending = true;
    }
=======
    let no_modal = matches!(app.modal, Modal::None);
    let no_focus = ctx.memory(|m| m.focused().is_none());
    if f5 && no_modal {
        app.calc_pending = true;
    }
    if ctrl_s && no_modal {
        app.save_project();
    }
    if ctrl_o && no_modal {
        app.request_open(None);
    }
    if ctrl_n && no_modal {
        app.request_new_project();
    }
    if ctrl_z && no_modal && no_focus {
        app.undo();
    }
    if ctrl_y && no_modal && no_focus {
        app.redo();
    }
    if ctrl_d && no_modal && no_focus && app.page == Page::Parts {
        app.duplicate_selected();
    }
<<<<<<< HEAD
=======
=======
<<<<<<< HEAD
            i.key_pressed(Key::Delete),
=======
<<<<<<< HEAD
            i.key_pressed(Key::Delete),
=======
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
            i.viewport().close_requested(),
        )
    });
    if f5 {
<<<<<<< HEAD
        app.calc_pending = true;
=======
<<<<<<< HEAD
        app.calc_pending = true;
=======
        app.calculate(true, false);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
    }
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    if ctrl_s {
        app.save_project();
    }
    if ctrl_o {
        app.request_open(None);
    }
    if ctrl_n {
        app.request_new_project();
    }
    if ctrl_z {
        app.undo();
    }
    if ctrl_y {
        app.redo();
    }
    if ctrl_d && app.page == Page::Parts {
        app.duplicate_selected();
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
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    // Delete tuşu: Parçalar sayfasında, bir metin kutusu odakta değilken ve
    // en az bir satır seçiliyken seçili satırları siler. Odaktaki bir
    // TextEdit/DragValue varken tuşu yutmuyoruz ki kullanıcı hücre içinde
    // yazı silebilsin.
<<<<<<< HEAD
    if del_key && app.page == Page::Parts && !app.selected.is_empty() && ctx.memory(|m| m.focused().is_none()) {
        app.delete_selected();
    }
=======
<<<<<<< HEAD
    if del_key && app.page == Page::Parts && !app.selected.is_empty() && ctx.memory(|m| m.focused().is_none()) {
        app.delete_selected();
    }
=======
<<<<<<< HEAD
    if del_key && app.page == Page::Parts && !app.selected.is_empty() && ctx.memory(|m| m.focused().is_none()) {
        app.delete_selected();
    }
=======
<<<<<<< HEAD
    if del_key && app.page == Page::Parts && !app.selected.is_empty() && ctx.memory(|m| m.focused().is_none()) {
        app.delete_selected();
    }
=======
<<<<<<< HEAD
    if del_key && no_modal && app.page == Page::Parts && !app.selected.is_empty() && no_focus {
        app.delete_selected();
    }
=======
<<<<<<< HEAD
    if del_key && no_modal && app.page == Page::Parts && !app.selected.is_empty() && no_focus {
        app.delete_selected();
    }
=======
    if del_key && app.page == Page::Parts && !app.selected.is_empty() && ctx.memory(|m| m.focused().is_none()) {
        app.delete_selected();
    }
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

    // ---- çıkış / kapatma
    if app.exit_requested {
        app.delete_autosave();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    } else if close_req && matches!(app.modal, Modal::None) {
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        app.request_exit();
    } else if close_req {
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
    }

    // ---- kenar çubuğu
    Panel::left("sidebar")
        .exact_size(SIDE_W)
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::SIDEBAR()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::SIDEBAR()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::SIDEBAR()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::SIDEBAR()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::SIDEBAR()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::SIDEBAR()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::SIDEBAR()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::SIDEBAR()))
=======
        .frame(Frame::new().fill(theme::SIDEBAR))
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        .show(ui, |ui| sidebar(ui, app));

    // ---- üst çubuk
    Panel::top("topbar")
        .exact_size(TOP_H)
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
        .frame(Frame::new().fill(theme::CARD))
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        .show(ui, |ui| {
            top_bar(ui, app);
            let r = ui.available_rect_before_wrap();
            ui.painter().rect_filled(
                Rect::from_min_max(r.left_top(), r.right_top() + Vec2::new(0.0, 1.0)),
                0.0,
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
                theme::BORDER,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            );
        });

    // ---- durum çubuğu
    Panel::bottom("statusbar")
        .exact_size(STATUS_H)
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
        .frame(Frame::new().fill(theme::CARD))
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        .show(ui, |ui| {
            let r = ui.available_rect_before_wrap();
            ui.painter().rect_filled(
                Rect::from_min_max(r.left_top(), r.right_top() + Vec2::new(0.0, 1.0)),
                0.0,
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
<<<<<<< HEAD
                theme::BORDER(),
=======
                theme::BORDER,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            );
            status_bar(ui, app);
        });

    // ---- sayfa içeriği
    CentralPanel::default()
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()).inner_margin(Margin::same(18)))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()).inner_margin(Margin::same(18)))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()).inner_margin(Margin::same(18)))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()).inner_margin(Margin::same(18)))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()).inner_margin(Margin::same(18)))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()).inner_margin(Margin::same(18)))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()).inner_margin(Margin::same(18)))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()).inner_margin(Margin::same(18)))
=======
        .frame(Frame::new().fill(theme::PAGE).inner_margin(Margin::same(18)))
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        .show(ui, |ui| match app.page {
            Page::Parts => parts_page(ui, app),
            Page::Plan => plan_page(ui, app),
            Page::Summary => summary_page(ui, app),
            Page::Quote => quote_page(ui, app),
            Page::About => about_page(ui, app),
        });

    // ---- pencereler / diyaloglar
    render_modal(app, &ctx);
}

// ============================================================================
// stil
// ============================================================================

fn apply_style(ctx: &Context) {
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
    if crate::i18n::dark_mode() {
        ctx.set_visuals(egui::Visuals::dark());
    } else {
        ctx.set_visuals(egui::Visuals::light());
    }
    // Arayüz yakınlaştırması: native ekran ölçeğinin üstüne kullanıcı tercihi
    // çarpanı uygular (Hakkında sayfasındaki +/– düğmeleri). Aynı değerle her
    // kare çağrısı ucuzdur; egui yalnız değer değiştiğinde yeniden hesaplar.
    ctx.set_zoom_factor(crate::i18n::zoom());
    ctx.all_styles_mut(|style| {
        let v = &mut style.visuals;
        // girdi alanları (DragValue / TextEdit / CheckBox) field görünümü
        v.widgets.inactive.bg_fill = theme::INPUT_BG();
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, theme::BORDER_STRONG());
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, theme::TEXT_2());
        v.widgets.hovered.bg_fill = theme::CARD();
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, theme::ACCENT());
        v.widgets.active.bg_fill = theme::ACCENT_SOFT();
        v.widgets.active.bg_stroke = Stroke::new(1.5, theme::ACCENT());
        v.selection.bg_fill = theme::ROW_SEL();
        v.widgets.noninteractive.bg_fill = theme::CARD();
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, theme::BORDER());
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, theme::TEXT());
        v.extreme_bg_color = theme::INPUT_BG();
        v.window_fill = theme::CARD();
        v.panel_fill = theme::PAGE();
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
    ctx.set_visuals(egui::Visuals::light());
    ctx.all_styles_mut(|style| {
        let v = &mut style.visuals;
        // girdi alanları (DragValue / TextEdit / CheckBox) field görünümü
        v.widgets.inactive.bg_fill = theme::INPUT_BG;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, theme::BORDER_STRONG);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, theme::TEXT_2);
        v.widgets.hovered.bg_fill = Color32::WHITE;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, theme::ACCENT);
        v.widgets.active.bg_fill = theme::ACCENT_SOFT;
        v.widgets.active.bg_stroke = Stroke::new(1.5, theme::ACCENT);
        v.selection.bg_fill = theme::ROW_SEL;
        v.widgets.noninteractive.bg_fill = theme::CARD;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, theme::BORDER);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, theme::TEXT);
        v.extreme_bg_color = theme::INPUT_BG;
        v.window_fill = theme::CARD;
        v.panel_fill = theme::PAGE;
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(11.0, 5.0);
        style.spacing.menu_spacing = 2.0;
    });
}

// ============================================================================
// tasarım yardımcıları
// ============================================================================

/// Gölge kenarlıklı beyaz kart.
fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    Frame::new()
<<<<<<< HEAD
        .fill(theme::CARD())
        .stroke(Stroke::new(1.0, theme::BORDER()))
=======
<<<<<<< HEAD
        .fill(theme::CARD())
        .stroke(Stroke::new(1.0, theme::BORDER()))
=======
<<<<<<< HEAD
        .fill(theme::CARD())
        .stroke(Stroke::new(1.0, theme::BORDER()))
=======
<<<<<<< HEAD
        .fill(theme::CARD())
        .stroke(Stroke::new(1.0, theme::BORDER()))
=======
<<<<<<< HEAD
        .fill(theme::CARD())
        .stroke(Stroke::new(1.0, theme::BORDER()))
=======
<<<<<<< HEAD
        .fill(theme::CARD())
        .stroke(Stroke::new(1.0, theme::BORDER()))
=======
<<<<<<< HEAD
        .fill(theme::CARD())
        .stroke(Stroke::new(1.0, theme::BORDER()))
=======
<<<<<<< HEAD
        .fill(theme::CARD())
        .stroke(Stroke::new(1.0, theme::BORDER()))
=======
        .fill(theme::CARD)
        .stroke(Stroke::new(1.0, theme::BORDER))
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        .corner_radius(RAD)
        .shadow(egui::Shadow {
            offset: [0, 1],
            blur: 3,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(15, 23, 42, 16),
        })
        .inner_margin(Margin::same(16))
        .show(ui, add)
        .inner
}

/// Kart başlığı: sol başlık + açıklama, sağ eylem alanı. Altına ince çizgi çizer.
fn card_head<R>(
    ui: &mut egui::Ui,
    title: impl Into<String>,
    hint: impl Into<String>,
    right: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let hint = hint.into();
    let r = ui
        .horizontal(|ui| {
            ui.vertical(|ui| {
<<<<<<< HEAD
                ui.label(RichText::new(title).strong().size(14.5).color(theme::TEXT()));
                if !hint.is_empty() {
                    ui.label(RichText::new(hint).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(title).strong().size(14.5).color(theme::TEXT()));
                if !hint.is_empty() {
                    ui.label(RichText::new(hint).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(title).strong().size(14.5).color(theme::TEXT()));
                if !hint.is_empty() {
                    ui.label(RichText::new(hint).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(title).strong().size(14.5).color(theme::TEXT()));
                if !hint.is_empty() {
                    ui.label(RichText::new(hint).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(title).strong().size(14.5).color(theme::TEXT()));
                if !hint.is_empty() {
                    ui.label(RichText::new(hint).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(title).strong().size(14.5).color(theme::TEXT()));
                if !hint.is_empty() {
                    ui.label(RichText::new(hint).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(title).strong().size(14.5).color(theme::TEXT()));
                if !hint.is_empty() {
                    ui.label(RichText::new(hint).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(title).strong().size(14.5).color(theme::TEXT()));
                if !hint.is_empty() {
                    ui.label(RichText::new(hint).size(11.5).color(theme::MUTED()));
=======
                ui.label(RichText::new(title).strong().size(14.5).color(theme::TEXT));
                if !hint.is_empty() {
                    ui.label(RichText::new(hint).size(11.5).color(theme::MUTED));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), right).inner
        })
        .inner;
    ui.add_space(2.0);
    hairline(ui);
    ui.add_space(4.0);
    r
}

/// Bir piksel yüksekliğinde yatay ayraç.
fn hairline(ui: &mut egui::Ui) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
<<<<<<< HEAD
    ui.painter().rect_filled(rect, 0.0, theme::BORDER());
=======
<<<<<<< HEAD
    ui.painter().rect_filled(rect, 0.0, theme::BORDER());
=======
<<<<<<< HEAD
    ui.painter().rect_filled(rect, 0.0, theme::BORDER());
=======
<<<<<<< HEAD
    ui.painter().rect_filled(rect, 0.0, theme::BORDER());
=======
<<<<<<< HEAD
    ui.painter().rect_filled(rect, 0.0, theme::BORDER());
=======
<<<<<<< HEAD
    ui.painter().rect_filled(rect, 0.0, theme::BORDER());
=======
<<<<<<< HEAD
    ui.painter().rect_filled(rect, 0.0, theme::BORDER());
=======
<<<<<<< HEAD
    ui.painter().rect_filled(rect, 0.0, theme::BORDER());
=======
    ui.painter().rect_filled(rect, 0.0, theme::BORDER);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
}

/// Yuvarlak rozet / etiket.
fn chip(ui: &mut egui::Ui, text: impl Into<String>, bg: Color32, fg: Color32, strong: bool) -> egui::Response {
    let text = text.into();
    let font = FontId::proportional(11.5);
    let tw = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), fg)
        .rect
        .width();
    let w = (tw + 20.0).max(30.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(11), bg);
    let t = if strong { RichText::new(text).strong() } else { RichText::new(text) };
    p.text(rect.center(), Align2::CENTER_CENTER, t.size(11.5).color(fg).text(), font, fg);
    resp
}

/// İstatistik kartı: küçük başlık + büyük renkli değer + açıklama.
fn stat_card(ui: &mut egui::Ui, caption: impl Into<String>, value: impl Into<String>, sub: impl Into<String>, col: Color32) {
    let (caption, value, sub) = (caption.into(), value.into(), sub.into());
    card(ui, |ui| {
        ui.set_min_width(190.0);
        ui.set_min_height(64.0);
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
        ui.label(RichText::new(caption).size(11.0).color(theme::MUTED()).strong());
        ui.add_space(2.0);
        ui.label(RichText::new(value).strong().size(21.0).color(col));
        if !sub.is_empty() {
            ui.label(RichText::new(sub).size(10.5).color(theme::FAINT()));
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
        ui.label(RichText::new(caption).size(11.0).color(theme::MUTED).strong());
        ui.add_space(2.0);
        ui.label(RichText::new(value).strong().size(21.0).color(col));
        if !sub.is_empty() {
            ui.label(RichText::new(sub).size(10.5).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        }
    });
}

// ---- düğmeler --------------------------------------------------------------

fn mk_btn(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    fill: Color32,
    stroke_col: Color32,
    fg: Color32,
    strong: bool,
    small: bool,
) -> egui::Response {
    let rt = RichText::new(text).color(fg).size(if small { 12.0 } else { 13.0 });
    let rt = if strong { rt.strong() } else { rt };
    let mut b = Button::new(rt)
        .fill(fill)
        .stroke(Stroke::new(1.0, stroke_col))
        .corner_radius(8.0);
    if small {
        b = b.min_size(Vec2::new(0.0, 26.0));
    } else {
        b = b.min_size(Vec2::new(0.0, 30.0));
    }
    ui.add(b)
}

/// Düz (ghost) düğme.
fn btn(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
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
    mk_btn(ui, text, theme::CARD(), theme::BORDER_STRONG(), theme::TEXT_2(), false, false)
}
fn btn_sm(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    mk_btn(ui, text, theme::CARD(), theme::BORDER_STRONG(), theme::TEXT_2(), false, true)
}
/// Mavi (birincil) düğme.
fn btn_primary(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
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
    mk_btn(ui, text, theme::ACCENT_BTN(), theme::ACCENT_DARK(), Color32::WHITE, true, false)
}
/// Yeşil (hesapla) düğme.
fn btn_success(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    mk_btn(ui, text, theme::GREEN_BTN(), theme::GREEN_BTN(), Color32::WHITE, true, false)
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
=======
    mk_btn(ui, text, theme::ACCENT(), theme::ACCENT_DARK(), Color32::WHITE, true, false)
}
/// Yeşil (hesapla) düğme.
fn btn_success(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    mk_btn(ui, text, theme::GREEN(), theme::GREEN(), Color32::WHITE, true, false)
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
}
/// Kırmızı çerçeveli (tehlike) düğme.
fn btn_danger(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    mk_btn(ui, text, theme::CARD(), theme::RED(), theme::RED(), false, false)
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
    mk_btn(ui, text, theme::CARD, theme::BORDER_STRONG, theme::TEXT_2, false, false)
}
fn btn_sm(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    mk_btn(ui, text, theme::CARD, theme::BORDER_STRONG, theme::TEXT_2, false, true)
}
/// Mavi (birincil) düğme.
fn btn_primary(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    mk_btn(ui, text, theme::ACCENT, theme::ACCENT_DARK, Color32::WHITE, true, false)
}
/// Yeşil (hesapla) düğme.
fn btn_success(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    mk_btn(ui, text, theme::GREEN, theme::GREEN, Color32::WHITE, true, false)
}
/// Kırmızı çerçeveli (tehlike) düğme.
fn btn_danger(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    mk_btn(ui, text, theme::CARD, theme::RED, theme::RED, false, false)
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
}
/// Açık mavi dolgulu (açık/kapalı durumu) düğme.
fn btn_toggle(ui: &mut egui::Ui, text: impl Into<String>, active: bool) -> egui::Response {
    if active {
<<<<<<< HEAD
        mk_btn(ui, text, theme::ACCENT_SOFT(), theme::ACCENT(), theme::ACCENT_DARK(), true, false)
=======
<<<<<<< HEAD
        mk_btn(ui, text, theme::ACCENT_SOFT(), theme::ACCENT(), theme::ACCENT_DARK(), true, false)
=======
<<<<<<< HEAD
        mk_btn(ui, text, theme::ACCENT_SOFT(), theme::ACCENT(), theme::ACCENT_DARK(), true, false)
=======
<<<<<<< HEAD
        mk_btn(ui, text, theme::ACCENT_SOFT(), theme::ACCENT(), theme::ACCENT_DARK(), true, false)
=======
<<<<<<< HEAD
        mk_btn(ui, text, theme::ACCENT_SOFT(), theme::ACCENT(), theme::ACCENT_DARK(), true, false)
=======
<<<<<<< HEAD
        mk_btn(ui, text, theme::ACCENT_SOFT(), theme::ACCENT(), theme::ACCENT_DARK(), true, false)
=======
<<<<<<< HEAD
        mk_btn(ui, text, theme::ACCENT_SOFT(), theme::ACCENT(), theme::ACCENT_DARK(), true, false)
=======
<<<<<<< HEAD
        mk_btn(ui, text, theme::ACCENT_SOFT(), theme::ACCENT(), theme::ACCENT_DARK(), true, false)
=======
        mk_btn(ui, text, theme::ACCENT_SOFT, theme::ACCENT, theme::ACCENT_DARK, true, false)
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    } else {
        btn(ui, text)
    }
}

// ---- girdi alanları --------------------------------------------------------

/// Türkçe biçimli sayı düzenleyici.
fn drag(ui: &mut egui::Ui, val: &mut f64, min: f64, max: f64, speed: f64, w: f32) -> egui::Response {
    ui.add_sized(
        [w, 26.0],
        DragValue::new(val)
            .speed(speed)
            .range(min..=max)
            .custom_formatter(|v, _| fmt_n(v))
            .custom_parser(|s| crate::fmt::parse_num(s)),
    )
}

fn drag_int(ui: &mut egui::Ui, val: &mut i32, min: i32, max: i32, w: f32) -> egui::Response {
    let mut v = *val as f64;
    let r = ui.add_sized(
        [w, 26.0],
        DragValue::new(&mut v)
            .speed(1.0)
            .range(min as f64..=max as f64)
            .custom_formatter(|x, _| format!("{}", x.round() as i64))
            .custom_parser(|s| crate::fmt::parse_num(s)),
    );
    if r.changed() {
        *val = v.round().clamp(min as f64, max as f64) as i32;
    }
    r
}

fn text_field(ui: &mut egui::Ui, val: &mut String, w: f32) -> egui::Response {
    ui.add_sized([w, 26.0], TextEdit::singleline(val).desired_width(w))
}

fn text_field_ml(ui: &mut egui::Ui, val: &mut String, w: f32, h: f32) -> egui::Response {
    ui.add_sized([w, h], TextEdit::multiline(val).desired_width(w))
}

/// Etiketli alan: üstte küçük kalın başlık, altta alan.
fn labeled<R>(ui: &mut egui::Ui, cap: impl Into<String>, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.vertical(|ui| {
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
        ui.label(RichText::new(cap).strong().size(11.0).color(theme::TEXT_2()));
        add(ui)
    })
    .inner
}

/// `labeled`'ın ipuçlu biçimi: etiketin üzerine gelince `tip` metnini gösterir.
fn labeled_tip<R>(ui: &mut egui::Ui, cap: impl Into<String>, tip: impl Into<String>, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.vertical(|ui| {
        ui.label(RichText::new(cap).strong().size(11.0).color(theme::TEXT_2())).on_hover_text(tip.into());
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
        ui.label(RichText::new(cap).strong().size(11.0).color(theme::TEXT_2));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        add(ui)
    })
    .inner
}

/// Açılır liste; değiştiyse true döner.
fn combo_changed(ui: &mut egui::Ui, id: &str, sel: &mut usize, opts: &[String], w: f32) -> bool {
    let before = *sel;
    ComboBox::from_id_salt(id)
        .selected_text(opts.get(*sel).cloned().unwrap_or_default())
        .width(w)
        .show_ui(ui, |ui| {
            for (i, o) in opts.iter().enumerate() {
                ui.selectable_value(sel, i, o);
            }
        });
    *sel != before
}

/// Boş durum yer tutucusu: kesikli çerçeve + açıklama.
fn empty_state(ui: &mut egui::Ui, title: impl Into<String>, sub: impl Into<String>, h: f32) {
    let title = title.into();
    let sub = sub.into();
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let p = ui.painter_at(rect);
    let inner = rect.shrink(1.0);
<<<<<<< HEAD
    let st = Stroke::new(1.2, theme::BORDER_STRONG());
=======
<<<<<<< HEAD
    let st = Stroke::new(1.2, theme::BORDER_STRONG());
=======
<<<<<<< HEAD
    let st = Stroke::new(1.2, theme::BORDER_STRONG());
=======
<<<<<<< HEAD
    let st = Stroke::new(1.2, theme::BORDER_STRONG());
=======
<<<<<<< HEAD
    let st = Stroke::new(1.2, theme::BORDER_STRONG());
=======
<<<<<<< HEAD
    let st = Stroke::new(1.2, theme::BORDER_STRONG());
=======
<<<<<<< HEAD
    let st = Stroke::new(1.2, theme::BORDER_STRONG());
=======
<<<<<<< HEAD
    let st = Stroke::new(1.2, theme::BORDER_STRONG());
=======
    let st = Stroke::new(1.2, theme::BORDER_STRONG);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    let (dash, gap) = (6.0, 5.0);
    let seg = |a: egui::Pos2, b: egui::Pos2| {
        let v = b - a;
        let len = v.length();
        let dir = if len > 0.0 { v / len } else { Vec2::ZERO };
        let mut d = 0.0;
        while d < len {
            let e = (d + dash).min(len);
            p.line_segment([a + dir * d, a + dir * e], st);
            d = e + gap;
        }
    };
    seg(inner.left_top(), inner.right_top());
    seg(inner.left_bottom(), inner.right_bottom());
    seg(inner.left_top(), inner.left_bottom());
    seg(inner.right_top(), inner.right_bottom());
    p.text(
        egui::Pos2::new(rect.center().x, rect.center().y - 12.0),
        Align2::CENTER_CENTER,
        title,
        FontId::proportional(14.0),
<<<<<<< HEAD
        theme::MUTED(),
=======
<<<<<<< HEAD
        theme::MUTED(),
=======
<<<<<<< HEAD
        theme::MUTED(),
=======
<<<<<<< HEAD
        theme::MUTED(),
=======
<<<<<<< HEAD
        theme::MUTED(),
=======
<<<<<<< HEAD
        theme::MUTED(),
=======
<<<<<<< HEAD
        theme::MUTED(),
=======
<<<<<<< HEAD
        theme::MUTED(),
=======
        theme::MUTED,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    );
    p.text(
        egui::Pos2::new(rect.center().x, rect.center().y + 12.0),
        Align2::CENTER_CENTER,
        sub,
        FontId::proportional(12.0),
<<<<<<< HEAD
        theme::FAINT(),
=======
<<<<<<< HEAD
        theme::FAINT(),
=======
<<<<<<< HEAD
        theme::FAINT(),
=======
<<<<<<< HEAD
        theme::FAINT(),
=======
<<<<<<< HEAD
        theme::FAINT(),
=======
<<<<<<< HEAD
        theme::FAINT(),
=======
<<<<<<< HEAD
        theme::FAINT(),
=======
<<<<<<< HEAD
        theme::FAINT(),
=======
        theme::FAINT,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    );
}

/// Uyarı şeridi (açık kırmızı zemin).
fn warn_banner(ui: &mut egui::Ui, lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    Frame::new()
<<<<<<< HEAD
        .fill(theme::RED_SOFT())
=======
<<<<<<< HEAD
        .fill(theme::RED_SOFT())
=======
<<<<<<< HEAD
        .fill(theme::RED_SOFT())
=======
<<<<<<< HEAD
        .fill(theme::RED_SOFT())
=======
<<<<<<< HEAD
        .fill(theme::RED_SOFT())
=======
<<<<<<< HEAD
        .fill(theme::RED_SOFT())
=======
<<<<<<< HEAD
        .fill(theme::RED_SOFT())
=======
<<<<<<< HEAD
        .fill(theme::RED_SOFT())
=======
        .fill(theme::RED_SOFT)
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        .stroke(Stroke::new(1.0, Color32::from_rgb(252, 165, 165)))
        .corner_radius(8.0)
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            for (i, ln) in lines.iter().enumerate() {
                ui.horizontal(|ui| {
<<<<<<< HEAD
                    ui.label(RichText::new("!").strong().size(12.0).color(theme::RED()));
                    ui.label(RichText::new(ln).size(12.0).color(theme::FIREBRICK()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new("!").strong().size(12.0).color(theme::RED()));
                    ui.label(RichText::new(ln).size(12.0).color(theme::FIREBRICK()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new("!").strong().size(12.0).color(theme::RED()));
                    ui.label(RichText::new(ln).size(12.0).color(theme::FIREBRICK()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new("!").strong().size(12.0).color(theme::RED()));
                    ui.label(RichText::new(ln).size(12.0).color(theme::FIREBRICK()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new("!").strong().size(12.0).color(theme::RED()));
                    ui.label(RichText::new(ln).size(12.0).color(theme::FIREBRICK()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new("!").strong().size(12.0).color(theme::RED()));
                    ui.label(RichText::new(ln).size(12.0).color(theme::FIREBRICK()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new("!").strong().size(12.0).color(theme::RED()));
                    ui.label(RichText::new(ln).size(12.0).color(theme::FIREBRICK()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new("!").strong().size(12.0).color(theme::RED()));
                    ui.label(RichText::new(ln).size(12.0).color(theme::FIREBRICK()));
=======
                    ui.label(RichText::new("!").strong().size(12.0).color(theme::RED));
                    ui.label(RichText::new(ln).size(12.0).color(theme::FIREBRICK));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                });
                if i < lines.len() - 1 {
                    ui.add_space(2.0);
                }
            }
        });
}

// ============================================================================
// tablo sistemi
// ============================================================================

/// Tablo sütunu tanımı.
pub struct Col {
    /// Başlık metni (zaten büyük harf yazılmış).
    pub name: String,
    /// İstenen genişlik; `flex` sütunlar kalan boşluğu paylaşır.
    pub w: f32,
    pub flex: bool,
    /// Başlık hizası.
    pub align: Align2,
}

impl Col {
    fn new(name: impl Into<String>, w: f32, align: Align2) -> Self {
        Self { name: name.into(), w, flex: false, align }
    }
    fn flex(name: impl Into<String>, w: f32, align: Align2) -> Self {
        Self { name: name.into(), w, flex: true, align }
    }
}

/// Sütun genişliklerini mevcut boşluğa göre hesaplar (taşma durumunda küçültür,
/// boşluk varsa flex sütunlara dağıtır).
fn col_widths(cols: &[Col], avail: f32) -> Vec<f32> {
    let total: f32 = cols.iter().map(|c| c.w).sum();
    if total <= 0.0 {
        return vec![avail; cols.len()];
    }
    if avail >= total {
        let flex_total: f32 = cols.iter().filter(|c| c.flex).map(|c| c.w).sum();
        let extra = avail - total;
        cols.iter()
            .map(|c| {
                // tam sayıya yuvarla: fraksiyonel x konumları debug derlemede egui'nin
                // "Unaligned" işaretlerini çıkarır ve çizgiler alt-pikselde bulanıklaşır
                if c.flex && flex_total > 0.0 {
                    (c.w + extra * (c.w / flex_total)).round()
                } else if flex_total == 0.0 {
                    (c.w + extra / cols.len() as f32).round()
                } else {
                    c.w
                }
            })
            .collect()
    } else {
        let s = avail / total;
        cols.iter().map(|c| (c.w * s).max(16.0).round()).collect()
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
<<<<<<< HEAD
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
/// Tablo başlığı: koyu bant + beyaz etiketler + sütun ayırıcılarını
/// sürükleyerek yeniden boyutlandırma. Genişlikleri döndürür.
///
/// `id`, aynı sayfada birden çok tablo olduğunda genişlik belleğini
/// birbirinden ayırmak için kullanılır (ör. "parts", "plan"). Kullanıcının
/// ayarladığı genişlikler yalnız bu çalıştırma oturumunda, egui'nin kendi
/// bellek sisteminde (`ui.memory`) tutulur — kalıcı dosyaya yazılmaz ve
/// pencere genişliği belirgin biçimde değiştiğinde otomatik sıfırlanır,
/// böylece daraltılmış bir pencerede sütunlar birbirinin üstüne binmez.
/// Bir sütun sürüklenip büyütüldüğünde, ihtiyaç duyduğu genişlik yalnız
/// bitişiğindeki sütundan alınır; toplam genişlik hiç değişmez, bu yüzden
/// tablo mevcut alanı asla taşmaz.
fn table_header(ui: &mut egui::Ui, id: &str, cols: &[Col], avail: f32) -> Vec<f32> {
    let base_widths = col_widths(cols, avail);
    // `Id::new` bu egui sürümünde "deprecated" işaretli (önerilen `Id::unique`
    // global/rastgele bir id üretir, bu da her karede değişir ve bellekteki
    // genişlik kaydını bulamayız) — burada tam olarak aynı tabloyu kareler
    // arasında yeniden bulmamız gerektiğinden kasıtlı olarak eski, kararlı
    // (dizge tabanlı) biçimi kullanıyoruz; uyarı bilinçli olarak bastırıldı.
    #[allow(deprecated)]
    let mem_id = egui::Id::new(("table_col_w", id));
    let stored: Option<(f32, Vec<f32>)> = ui.memory_mut(|m| m.data.get_temp(mem_id));
    let mut widths = match stored {
        Some((saved_avail, saved)) if (saved_avail - avail).abs() < 1.0 && saved.len() == cols.len() => saved,
        _ => base_widths,
    };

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
/// Tablo başlığı: koyu bant + beyaz etiketler. Genişlikleri döndürür.
fn table_header(ui: &mut egui::Ui, cols: &[Col], avail: f32) -> Vec<f32> {
    let widths = col_widths(cols, avail);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    let w: f32 = widths.iter().sum();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, HEAD_H), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(
        rect,
        CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 },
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
        theme::TABLE_HEAD(),
    );
    const MIN_COL_W: f32 = 28.0;
    const HANDLE_W: f32 = 6.0;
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
        theme::TABLE_HEAD,
    );
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    let mut x = rect.left();
    for (i, c) in cols.iter().enumerate() {
        let cr = Rect::from_min_max(
            egui::Pos2::new(x, rect.top()),
            egui::Pos2::new(x + widths[i], rect.bottom()),
        );
        let pos = match c.align {
            Align2::CENTER_CENTER => egui::Pos2::new(cr.center().x, rect.center().y),
            Align2::RIGHT_CENTER => egui::Pos2::new(cr.right() - 10.0, rect.center().y),
            _ => egui::Pos2::new(cr.left() + 10.0, rect.center().y),
        };
        p.text(pos, c.align, &c.name, FontId::proportional(11.0), Color32::WHITE);
        x += widths[i];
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
        // sütun sınırı: sürüklenebilir genişletme tutamacı (son sütundan sonra yok)
        if i + 1 < cols.len() {
            let handle_rect = Rect::from_center_size(egui::Pos2::new(x, rect.center().y), Vec2::new(HANDLE_W, HEAD_H));
            let resp = ui.interact(handle_rect, ui.scope_id().with(("col_resize", id, i)), Sense::drag());
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if resp.dragged() {
                let dx = resp.drag_delta().x;
                let max_dx = (widths[i + 1] - MIN_COL_W).max(0.0);
                let min_dx = -(widths[i] - MIN_COL_W).max(0.0);
                let applied = dx.clamp(min_dx, max_dx);
                widths[i] += applied;
                widths[i + 1] -= applied;
            }
        }
    }
    ui.memory_mut(|m| m.data.insert_temp(mem_id, (avail, widths.clone())));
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
    }
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    widths
}

/// Tablo satırı: zebra / hover / seçim / hatalı arka planı çizer, hücre
/// dikdörtgenlerini closure'a verir. `bg` verilirse o renk kullanılır.
/// Sütunlar arasına açık dikey ayırıcılar çizer (satırların okunabilirliği için).
/// Satırın kendisi tıklanabilir: dönen yanıtla çift tıklama / kaydırma yapılabilir.
fn table_row<R>(
    ui: &mut egui::Ui,
    widths: &[f32],
    idx: usize,
    selected: bool,
    bad: bool,
    bg: Option<Color32>,
    add: impl FnOnce(&mut egui::Ui, &[Rect]) -> R,
) -> egui::Response {
    let w: f32 = widths.iter().sum();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, ROW_H), Sense::click());
    let hovered = resp.hovered();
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
    let base = if bad { theme::ROW_BAD() } else if idx % 2 == 1 { theme::ROW_ALT() } else { theme::CARD() };
    let fill = bg.unwrap_or(if selected {
        theme::ROW_SEL()
    } else if hovered {
        theme::ROW_HOVER()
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
    let base = if bad { theme::ROW_BAD } else if idx % 2 == 1 { theme::ROW_ALT } else { theme::CARD };
    let fill = bg.unwrap_or(if selected {
        theme::ROW_SEL
    } else if hovered {
        theme::ROW_HOVER
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    } else {
        base
    });
    // hücre dikdörtgenleri (boyamadan önce hesapla)
    let mut cells = Vec::with_capacity(widths.len());
    let mut x = rect.left();
    for &cw in widths {
        cells.push(Rect::from_min_max(
            egui::Pos2::new(x, rect.top()),
            egui::Pos2::new(x + cw, rect.bottom()),
        ));
        x += cw;
    }
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 0.0, fill);
    p.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
<<<<<<< HEAD
        Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
        Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
        Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
        Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
        Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
        Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
        Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
        Stroke::new(1.0, theme::BORDER()),
=======
        Stroke::new(1.0, theme::BORDER),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    );
    // sütun ayırıcıları (üstte/altta hafif iç pay bırakarak)
    for i in 1..cells.len() {
        let gx = cells[i].left();
        p.line_segment(
            [
                egui::Pos2::new(gx, rect.top() + 6.0),
                egui::Pos2::new(gx, rect.bottom() - 5.0),
            ],
<<<<<<< HEAD
            Stroke::new(1.0, theme::TABLE_GRID()),
=======
<<<<<<< HEAD
            Stroke::new(1.0, theme::TABLE_GRID()),
=======
<<<<<<< HEAD
            Stroke::new(1.0, theme::TABLE_GRID()),
=======
<<<<<<< HEAD
            Stroke::new(1.0, theme::TABLE_GRID()),
=======
<<<<<<< HEAD
            Stroke::new(1.0, theme::TABLE_GRID()),
=======
<<<<<<< HEAD
            Stroke::new(1.0, theme::TABLE_GRID()),
=======
<<<<<<< HEAD
            Stroke::new(1.0, theme::TABLE_GRID()),
=======
<<<<<<< HEAD
            Stroke::new(1.0, theme::TABLE_GRID()),
=======
            Stroke::new(1.0, theme::TABLE_GRID),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
    }
    if selected {
        p.rect_filled(
            Rect::from_min_size(rect.left_top(), Vec2::new(3.0, rect.height())),
            0.0,
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
            theme::ACCENT,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
    }
    let mut row_ui = ui.new_child(
        UiBuilder::new().max_rect(rect).layout(Layout::left_to_right(Align::Min)),
    );
    add(&mut row_ui, &cells);
    resp
}

/// Bir hücre içinde ayrı bir Ui açar. İçerik hücre dikdörtgenine kırpılır:
/// bir bileşen asla komşu sütunun üzerine boyanamaz.
fn cell<R>(ui: &mut egui::Ui, r: Rect, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let mut cell_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(r)
            .layout(Layout::left_to_right(Align::Center)),
    );
    cell_ui.shrink_clip_rect(r);
    add(&mut cell_ui)
}

fn cell_text(ui: &mut egui::Ui, r: Rect, text: impl Into<String>, align: Align2, col: Color32, size: f32, strong: bool) {
    cell(ui, r, |ui| {
        let pad = 12.0;
        let t = if strong { RichText::new(text).strong() } else { RichText::new(text) };
        let t = t.size(size).color(col);
        match align {
            Align2::CENTER_CENTER => {
                ui.centered_and_justified(|ui| ui.label(t));
            }
            Align2::RIGHT_CENTER => {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(pad);
                    ui.label(t);
                });
            }
            _ => {
                ui.add_space(pad);
                ui.set_max_width(r.width() - pad - 4.0);
                // yatay düzen varsayılanı Extend olduğu için açık sarmalama gerekli
                ui.add(egui::Label::new(t).wrap());
            }
        }
    });
}

fn cell_edit(ui: &mut egui::Ui, r: Rect, id_salt: &str, val: &mut String, col: Color32) -> bool {
    cell(ui, r, |ui| {
        ui.add_space(10.0);
        ui.add_sized(
            [r.width() - 20.0, 28.0],
            TextEdit::singleline(val).desired_width(r.width() - 20.0).id_salt(id_salt).text_color(col),
        )
    })
    .changed()
}

fn cell_drag(
    ui: &mut egui::Ui,
    r: Rect,
    _id_salt: &str,
    val: &mut f64,
    min: f64,
    max: f64,
    speed: f64,
    col: Color32,
) -> bool {
    cell(ui, r, |ui| {
        ui.add_space(10.0);
        ui.visuals_mut().widgets.inactive.fg_stroke = Stroke::new(1.0, col);
        let w = (r.width() - 20.0).max(30.0);
        ui.add_sized(
            [w, 28.0],
            DragValue::new(val)
                .speed(speed)
                .range(min..=max)
                .custom_formatter(|v, _| fmt_n(v))
                .custom_parser(|s| crate::fmt::parse_num(s)),
        )
    })
    .changed()
}

fn cell_drag_int(
    ui: &mut egui::Ui,
    r: Rect,
    _id_salt: &str,
    val: &mut i32,
    min: i32,
    max: i32,
    col: Color32,
) -> bool {
    cell(ui, r, |ui| {
        ui.add_space(10.0);
        ui.visuals_mut().widgets.inactive.fg_stroke = Stroke::new(1.0, col);
        let w = (r.width() - 20.0).max(30.0);
        let mut v = *val as f64;
        let resp = ui.add_sized(
            [w, 28.0],
            DragValue::new(&mut v)
                .speed(1.0)
                .range(min as f64..=max as f64)
                .custom_formatter(|x, _| format!("{}", x.round() as i64))
                .custom_parser(|s| crate::fmt::parse_num(s)),
        );
        if resp.changed() {
            *val = v.round().clamp(min as f64, max as f64) as i32;
        }
        resp.changed()
    })
}

/// Küçük açılır kol: elle çizilmiş aşağı-chevron düğmesi; tıklanınca hazır
/// seçenekler menüsü açılır. (egui ComboBox en az ~40 px genişlik istediğinden
/// dar hücrelerde taşmaya yol açar; bu yüzden bu özel bileşen kullanılır.)
fn preset_handle<S: AsRef<str>>(
    ui: &mut egui::Ui,
    id_salt: &str,
    val: &mut String,
    opts: &[S],
    tooltip: impl Into<String>,
) {
    let tooltip = tooltip.into();
    ui.push_id(id_salt, |ui| {
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(22.0, 26.0), Sense::click());
        let p = ui.painter_at(rect);
        // Kapalı haldeki görünüm: kutusuz, yalnız bir ok simgesi — boşta sade,
        // üzerine gelince yumuşak bir vurgu (accent) dolgusu ve koyulaşan
        // renk ile "tıklanabilir" olduğunu belli eder. Önceki sürüm her
        // zaman görünen kutulu/çerçeveli bir buton çiziyordu; bu daha
        // native bir açılır liste okuna benziyor.
        if resp.hovered() {
            p.rect_filled(rect, CornerRadius::same(6), theme::ACCENT_SOFT());
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let chevron_col = if resp.hovered() { theme::ACCENT() } else { theme::MUTED() };
        let c = rect.center();
        let stroke = Stroke::new(1.8, chevron_col);
        p.line_segment(
            [egui::Pos2::new(c.x - 4.0, c.y - 1.5), egui::Pos2::new(c.x, c.y + 2.5)],
            stroke,
        );
        p.line_segment(
            [egui::Pos2::new(c.x, c.y + 2.5), egui::Pos2::new(c.x + 4.0, c.y - 1.5)],
<<<<<<< HEAD
=======
=======
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(24.0, 26.0), Sense::click());
        let p = ui.painter_at(rect);
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
        // Kol eskiden yanındaki metin alanıyla aynı dolguyu kullanıyordu
        // (`widgets.inactive.bg_fill` → açık temada 252,253,255'e denk).
        // Beyaz kart zemininde 24 px'lik bu düğmeden geriye yalnız minicik
        // bir chevron kalıyor, gövdesi görünmüyordu ("tam görünmüyor"
        // şikâyeti). Artık egui tema değerlerine değil kendi paletimize
        // dayanan, iki temada da net seçilen bir düğme: slate dolgu +
        // çerçeve; üzerine gelindiğinde mavi vurgu.
        let hovered = resp.hovered();
        let fill = if hovered { theme::ACCENT_SOFT() } else { theme::NEUTRAL() };
        let frame_stroke = if hovered {
            Stroke::new(1.5, theme::ACCENT())
        } else {
            Stroke::new(1.0, theme::BORDER_STRONG())
        };
        p.rect_filled(rect, CornerRadius::same(5), fill);
        p.rect_stroke(rect, CornerRadius::same(5), frame_stroke, egui::StrokeKind::Middle);
        // aşağı bakan chevron (yazı tipi yerine çizgi — glyph eksikliği sorunu yok)
        let c = rect.center();
        let stroke = Stroke::new(
            1.7,
            if hovered { theme::ACCENT_DARK() } else { theme::TEXT_2() },
        );
        p.line_segment(
            [egui::Pos2::new(c.x - 4.5, c.y - 1.5), egui::Pos2::new(c.x, c.y + 2.5)],
            stroke,
        );
        p.line_segment(
            [egui::Pos2::new(c.x, c.y + 2.5), egui::Pos2::new(c.x + 4.5, c.y - 1.5)],
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
        let vis = if resp.hovered() {
            &ui.visuals().widgets.hovered
        } else {
            &ui.visuals().widgets.inactive
        };
        p.rect_filled(rect, CornerRadius::same(5), vis.bg_fill);
        p.rect_stroke(rect, CornerRadius::same(5), vis.bg_stroke, egui::StrokeKind::Middle);
        // aşağı bakan chevron (yazı tipi yerine çizgi — glyph eksikliği sorunu yok)
        let c = rect.center();
        let stroke = Stroke::new(1.6, vis.fg_stroke.color);
        p.line_segment(
            [egui::Pos2::new(c.x - 3.5, c.y - 1.0), egui::Pos2::new(c.x, c.y + 2.0)],
            stroke,
        );
        p.line_segment(
            [egui::Pos2::new(c.x, c.y + 2.0), egui::Pos2::new(c.x + 3.5, c.y - 1.0)],
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            stroke,
        );
        let before = val.clone();
        let menu_resp = Popup::menu(&resp).show(|ui| {
            ui.set_min_width(160.0);
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Hazır seçenekler")).size(10.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Hazır seçenekler")).size(10.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Hazır seçenekler")).size(10.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Hazır seçenekler")).size(10.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Hazır seçenekler")).size(10.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Hazır seçenekler")).size(10.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Hazır seçenekler")).size(10.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Hazır seçenekler")).size(10.5).color(theme::MUTED()));
=======
            ui.label(RichText::new(crate::i18n::t("Hazır seçenekler")).size(10.5).color(theme::MUTED));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            ui.separator();
            for o in opts {
                let label = o.as_ref();
                ui.selectable_value(val, o.as_ref().to_string(), label);
            }
        });
        let _ = menu_resp;
        let _ = before;
        resp.on_hover_text(tooltip);
    });
}

/// Profil cinsi hücresi: metin alanı + sağda hazır cinsler için küçük açılır kol.
/// İkisi birlikte hücre genişliğine tam sığar (taşma yok).
fn cell_type(ui: &mut egui::Ui, r: Rect, id_salt: &str, val: &mut String, opts: &[String], col: Color32) -> bool {
    let mut changed = false;
    cell(ui, r, |ui| {
<<<<<<< HEAD
        ui.add_space(10.0);
        // sol boşluk 10 + metin + aralık ~8 + kol 24 + sağ pay 6 → hücre içinde kalır
        let tw = (r.width() - 52.0).max(40.0);
=======
<<<<<<< HEAD
        ui.add_space(10.0);
        // sol boşluk 10 + metin + aralık ~8 + kol 24 + sağ pay 6 → hücre içinde kalır
        let tw = (r.width() - 52.0).max(40.0);
=======
<<<<<<< HEAD
        ui.add_space(10.0);
        // sol boşluk 10 + metin + aralık ~8 + kol 24 + sağ pay 6 → hücre içinde kalır
        let tw = (r.width() - 52.0).max(40.0);
=======
<<<<<<< HEAD
        ui.add_space(10.0);
        // sol boşluk 10 + metin + aralık ~8 + kol 24 + sağ pay 6 → hücre içinde kalır
        let tw = (r.width() - 52.0).max(40.0);
=======
<<<<<<< HEAD
        // Kol (24 px) asla kırpılmasın: eskiden sabit bir "52 px pay" varsayılıyordu;
        // sütun fareyle daraltılınca kol hücre sınırını taşıp yarıda kesiliyordu.
        // Artık metin alanı kalan gerçek genişliğe göre küçülüyor; kol için
        // metinle birlikte yer kalmayan çok dar sütunda kol gizleniyor.
        const HANDLE_W: f32 = 24.0; // preset_handle genişliği
        const GAP: f32 = 6.0; // metin alanı ile kol arası boşluk
        const RIGHT: f32 = 4.0; // sağ pay
        let avail = (r.width() - 10.0 - RIGHT).max(0.0);
        let show_handle = avail >= HANDLE_W + GAP + 40.0;
        ui.add_space(10.0);
        ui.spacing_mut().item_spacing.x = GAP;
        let tw = if show_handle {
            (avail - HANDLE_W - GAP).max(40.0)
        } else {
            avail.max(16.0)
        };
=======
        ui.add_space(10.0);
        // sol boşluk 10 + metin + aralık ~8 + kol 24 + sağ pay 6 → hücre içinde kalır
        let tw = (r.width() - 52.0).max(40.0);
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        changed |= ui
            .add_sized(
                [tw, 28.0],
                TextEdit::singleline(val).desired_width(tw).id_salt(format!("{id_salt}_t")).text_color(col),
            )
            .changed();
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
        if show_handle {
            let before = val.clone();
            preset_handle(ui, &format!("{id_salt}_h"), val, opts, crate::i18n::t("Hazır profil cinslerini seç"));
            if *val != before {
                changed = true;
            }
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        let before = val.clone();
        preset_handle(ui, &format!("{id_salt}_h"), val, opts, crate::i18n::t("Hazır profil cinslerini seç"));
        if *val != before {
            changed = true;
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        }
    });
    changed
}

/// Silme hücresi: × düğmesi; tıklandıysa true.
fn cell_delete(ui: &mut egui::Ui, r: Rect, _id_salt: &str) -> bool {
    cell(ui, r, |ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(6.0);
<<<<<<< HEAD
            let b = Button::new(RichText::new("×").strong().size(14.0).color(theme::MUTED()))
=======
<<<<<<< HEAD
            let b = Button::new(RichText::new("×").strong().size(14.0).color(theme::MUTED()))
=======
<<<<<<< HEAD
            let b = Button::new(RichText::new("×").strong().size(14.0).color(theme::MUTED()))
=======
<<<<<<< HEAD
            let b = Button::new(RichText::new("×").strong().size(14.0).color(theme::MUTED()))
=======
<<<<<<< HEAD
            let b = Button::new(RichText::new("×").strong().size(14.0).color(theme::MUTED()))
=======
<<<<<<< HEAD
            let b = Button::new(RichText::new("×").strong().size(14.0).color(theme::MUTED()))
=======
<<<<<<< HEAD
            let b = Button::new(RichText::new("×").strong().size(14.0).color(theme::MUTED()))
=======
<<<<<<< HEAD
            let b = Button::new(RichText::new("×").strong().size(14.0).color(theme::MUTED()))
=======
            let b = Button::new(RichText::new("×").strong().size(14.0).color(theme::MUTED))
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::NONE)
                .corner_radius(6.0)
                .min_size(Vec2::new(24.0, 24.0));
            let resp = ui.add(b);
            if resp.hovered() {
                ui.painter()
<<<<<<< HEAD
                    .rect_filled(resp.rect, CornerRadius::same(6), theme::RED_SOFT());
=======
<<<<<<< HEAD
                    .rect_filled(resp.rect, CornerRadius::same(6), theme::RED_SOFT());
=======
<<<<<<< HEAD
                    .rect_filled(resp.rect, CornerRadius::same(6), theme::RED_SOFT());
=======
<<<<<<< HEAD
                    .rect_filled(resp.rect, CornerRadius::same(6), theme::RED_SOFT());
=======
<<<<<<< HEAD
                    .rect_filled(resp.rect, CornerRadius::same(6), theme::RED_SOFT());
=======
<<<<<<< HEAD
                    .rect_filled(resp.rect, CornerRadius::same(6), theme::RED_SOFT());
=======
<<<<<<< HEAD
                    .rect_filled(resp.rect, CornerRadius::same(6), theme::RED_SOFT());
=======
<<<<<<< HEAD
                    .rect_filled(resp.rect, CornerRadius::same(6), theme::RED_SOFT());
=======
                    .rect_filled(resp.rect, CornerRadius::same(6), theme::RED_SOFT);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            }
            resp.on_hover_text(crate::i18n::t("Bu satırı sil"))
        })
        .inner
        .clicked()
    })
}

fn cell_check(ui: &mut egui::Ui, r: Rect, checked: &mut bool) -> bool {
    cell(ui, r, |ui| {
        ui.centered_and_justified(|ui| ui.checkbox(checked, ""))
            .inner
            .changed()
    })
}

// ============================================================================
// kenar çubuğu
// ============================================================================

#[derive(Clone, Copy)]
pub enum Glyph {
    Parts,
    Plan,
    Summary,
    Quote,
    Info,
}

fn draw_glyph(p: &egui::Painter, g: Glyph, c: egui::Pos2, size: f32, col: Color32) {
    let s = size / 20.0;
    let x0 = c.x - size / 2.0;
    let y0 = c.y - size / 2.0;
    let pt = |px: f32, py: f32| egui::Pos2::new(x0 + px * s, y0 + py * s);
    let stroke = Stroke::new(1.7 * s, col);
    match g {
        Glyph::Parts => {
            for i in 0..3 {
                let yy = 5.0 + i as f32 * 5.0;
                p.circle_filled(pt(3.5, yy), 1.6 * s, col);
                p.line_segment([pt(7.0, yy), pt(18.0, yy)], stroke);
            }
        }
        Glyph::Plan => {
            p.rect_filled(Rect::from_two_pos(pt(2.0, 3.0), pt(16.0, 6.5)), 1.0, col);
            p.rect_filled(Rect::from_two_pos(pt(2.0, 8.25), pt(12.0, 11.75)), 1.0, col);
            p.rect_filled(Rect::from_two_pos(pt(2.0, 13.5), pt(18.0, 17.0)), 1.0, col);
        }
        Glyph::Summary => {
            p.rect_filled(Rect::from_two_pos(pt(3.0, 10.0), pt(6.5, 17.0)), 1.0, col);
            p.rect_filled(Rect::from_two_pos(pt(8.25, 5.0), pt(11.75, 17.0)), 1.0, col);
            p.rect_filled(Rect::from_two_pos(pt(13.5, 8.0), pt(17.0, 17.0)), 1.0, col);
        }
        Glyph::Quote => {
            let pts = [pt(5.0, 2.0), pt(12.0, 2.0), pt(16.0, 6.0), pt(16.0, 18.0), pt(5.0, 18.0), pt(5.0, 2.0)];
            for w in pts.windows(2) {
                p.line_segment([w[0], w[1]], stroke);
            }
            p.line_segment([pt(8.0, 10.0), pt(13.0, 10.0)], stroke);
            p.line_segment([pt(8.0, 13.0), pt(13.0, 13.0)], stroke);
        }
        Glyph::Info => {
            p.circle_stroke(pt(10.0, 10.0), 8.0 * s, stroke);
            p.circle_filled(pt(10.0, 6.3), 1.3 * s, col);
            p.line_segment([pt(10.0, 9.6), pt(10.0, 14.2)], stroke);
        }
    }
}

fn logo_block(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(SIDE_W, 72.0), Sense::hover());
    let p = ui.painter_at(rect);
    let irect = Rect::from_min_size(rect.left_top() + Vec2::new(20.0, 14.0), Vec2::splat(44.0));
<<<<<<< HEAD
    p.rect_filled(irect, CornerRadius::same(10), theme::ACCENT());
=======
<<<<<<< HEAD
    p.rect_filled(irect, CornerRadius::same(10), theme::ACCENT());
=======
<<<<<<< HEAD
    p.rect_filled(irect, CornerRadius::same(10), theme::ACCENT());
=======
<<<<<<< HEAD
    p.rect_filled(irect, CornerRadius::same(10), theme::ACCENT());
=======
<<<<<<< HEAD
    p.rect_filled(irect, CornerRadius::same(10), theme::ACCENT());
=======
<<<<<<< HEAD
    p.rect_filled(irect, CornerRadius::same(10), theme::ACCENT());
=======
<<<<<<< HEAD
    p.rect_filled(irect, CornerRadius::same(10), theme::ACCENT());
=======
<<<<<<< HEAD
    p.rect_filled(irect, CornerRadius::same(10), theme::ACCENT());
=======
    p.rect_filled(irect, CornerRadius::same(10), theme::ACCENT);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    let bars: [(f32, f32, f32, Color32); 6] = [
        (0.30, 0.16, 0.50, Color32::from_rgb(253, 230, 138)),
        (0.30, 0.53, 0.84, Color32::WHITE),
        (0.50, 0.16, 0.62, Color32::from_rgb(191, 219, 254)),
        (0.50, 0.65, 0.84, Color32::WHITE),
        (0.70, 0.16, 0.36, Color32::from_rgb(253, 230, 138)),
        (0.70, 0.39, 0.84, Color32::from_rgb(147, 197, 253)),
    ];
    let h = 0.12 * irect.height();
    for (by, bx0, bx1, col) in bars {
        let rr = Rect::from_min_size(
            egui::Pos2::new(irect.left() + bx0 * irect.width(), irect.top() + by * irect.height() - h / 2.0),
            Vec2::new((bx1 - bx0) * irect.width(), h),
        );
        p.rect_filled(rr, CornerRadius::same(3), col);
    }
    p.text(
        egui::Pos2::new(rect.left() + 74.0, rect.top() + 16.0),
        Align2::LEFT_TOP,
        "Profil Nesting",
        FontId::proportional(15.0),
        Color32::WHITE,
    );
    p.text(
        egui::Pos2::new(rect.left() + 76.0, rect.top() + 42.0),
        Align2::LEFT_TOP,
        crate::i18n::t("Kesim planı"),
        FontId::proportional(11.0),
<<<<<<< HEAD
        theme::SIDEBAR_TEXT(),
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT(),
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT(),
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT(),
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT(),
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT(),
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT(),
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT(),
=======
        theme::SIDEBAR_TEXT,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    );
}

fn nav_caption(ui: &mut egui::Ui, text: impl Into<String>) {
    let text = text.into();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
    ui.painter_at(rect).text(
        egui::Pos2::new(rect.left() + 20.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(10.5),
        Color32::from_rgb(71, 85, 105),
    );
}

fn nav_button(ui: &mut egui::Ui, app: &mut App, label: impl Into<String>, glyph: Glyph, page: Page, badge: Option<String>) {
    let label = label.into();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
    let p = ui.painter_at(rect);
    let active = app.page == page;
    let hovered = resp.hovered();
    if active || hovered {
        let inner = rect.shrink2(Vec2::new(12.0, 3.0));
        p.rect_filled(
            inner,
            CornerRadius::same(8),
<<<<<<< HEAD
            if active { theme::SIDEBAR_HOVER() } else { theme::SIDEBAR_ITEM() },
=======
<<<<<<< HEAD
            if active { theme::SIDEBAR_HOVER() } else { theme::SIDEBAR_ITEM() },
=======
<<<<<<< HEAD
            if active { theme::SIDEBAR_HOVER() } else { theme::SIDEBAR_ITEM() },
=======
<<<<<<< HEAD
            if active { theme::SIDEBAR_HOVER() } else { theme::SIDEBAR_ITEM() },
=======
<<<<<<< HEAD
            if active { theme::SIDEBAR_HOVER() } else { theme::SIDEBAR_ITEM() },
=======
<<<<<<< HEAD
            if active { theme::SIDEBAR_HOVER() } else { theme::SIDEBAR_ITEM() },
=======
<<<<<<< HEAD
            if active { theme::SIDEBAR_HOVER() } else { theme::SIDEBAR_ITEM() },
=======
<<<<<<< HEAD
            if active { theme::SIDEBAR_HOVER() } else { theme::SIDEBAR_ITEM() },
=======
            if active { theme::SIDEBAR_HOVER } else { theme::SIDEBAR_ITEM },
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
    }
    if active {
        p.rect_filled(
            Rect::from_min_size(
                egui::Pos2::new(rect.left(), rect.center().y - 11.0),
                Vec2::new(4.0, 22.0),
            ),
            CornerRadius::same(2),
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
            theme::ACCENT,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
    }
    let fg = if active {
        Color32::WHITE
    } else if hovered {
        Color32::from_rgb(226, 232, 240)
    } else {
<<<<<<< HEAD
        theme::SIDEBAR_TEXT()
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT()
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT()
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT()
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT()
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT()
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT()
=======
<<<<<<< HEAD
        theme::SIDEBAR_TEXT()
=======
        theme::SIDEBAR_TEXT
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    };
    let icol = if active { Color32::from_rgb(147, 197, 253) } else { fg };
    draw_glyph(&p, glyph, egui::Pos2::new(rect.left() + 35.0, rect.center().y), 18.0, icol);
    p.text(
        egui::Pos2::new(rect.left() + 58.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        fg,
    );
    if let Some(b) = badge {
        let font = FontId::proportional(10.5);
        let (bg, fg2) = if active {
<<<<<<< HEAD
            (theme::ACCENT_BTN(), Color32::WHITE)
        } else {
            (Color32::from_rgb(38, 50, 70), theme::SIDEBAR_TEXT())
=======
<<<<<<< HEAD
            (theme::ACCENT_BTN(), Color32::WHITE)
        } else {
            (Color32::from_rgb(38, 50, 70), theme::SIDEBAR_TEXT())
=======
<<<<<<< HEAD
            (theme::ACCENT_BTN(), Color32::WHITE)
        } else {
            (Color32::from_rgb(38, 50, 70), theme::SIDEBAR_TEXT())
=======
<<<<<<< HEAD
            (theme::ACCENT_BTN(), Color32::WHITE)
        } else {
            (Color32::from_rgb(38, 50, 70), theme::SIDEBAR_TEXT())
=======
<<<<<<< HEAD
            (theme::ACCENT(), Color32::WHITE)
        } else {
            (Color32::from_rgb(38, 50, 70), theme::SIDEBAR_TEXT())
=======
<<<<<<< HEAD
            (theme::ACCENT(), Color32::WHITE)
        } else {
            (Color32::from_rgb(38, 50, 70), theme::SIDEBAR_TEXT())
=======
<<<<<<< HEAD
            (theme::ACCENT(), Color32::WHITE)
        } else {
            (Color32::from_rgb(38, 50, 70), theme::SIDEBAR_TEXT())
=======
<<<<<<< HEAD
            (theme::ACCENT(), Color32::WHITE)
        } else {
            (Color32::from_rgb(38, 50, 70), theme::SIDEBAR_TEXT())
=======
            (theme::ACCENT, Color32::WHITE)
        } else {
            (Color32::from_rgb(38, 50, 70), theme::SIDEBAR_TEXT)
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        };
        let tw = p.layout_no_wrap(b.clone(), font.clone(), fg2).rect.width();
        let bw = (tw + 16.0).max(24.0);
        let br = Rect::from_min_size(
            egui::Pos2::new(rect.right() - 16.0 - bw, rect.center().y - 9.0),
            Vec2::new(bw, 18.0),
        );
        p.rect_filled(br, CornerRadius::same(9), bg);
        p.text(br.center(), Align2::CENTER_CENTER, b, font, fg2);
    }
    if resp.clicked() {
        app.page = page;
        if page == Page::Quote {
            on_quote_page_shown(app);
        }
    }
}

fn sidebar(ui: &mut egui::Ui, app: &mut App) {
    ui.add_space(14.0);
    logo_block(ui);
    ui.add_space(12.0);
    nav_caption(ui, crate::i18n::t("VERİ GİRİŞİ"));
    nav_button(
        ui,
        app,
        crate::i18n::t("Parçalar"),
        Glyph::Parts,
        Page::Parts,
        (!app.parts.is_empty()).then(|| app.parts.len().to_string()),
    );
    nav_caption(ui, crate::i18n::t("SONUÇ"));
    let bars: usize = app.results.iter().map(|r| r.bar_count()).sum();
    nav_button(ui, app, crate::i18n::t("Yerleşim Planı"), Glyph::Plan, Page::Plan, (bars > 0).then(|| bars.to_string()));
    nav_button(
        ui,
        app,
        crate::i18n::t("Özet"),
        Glyph::Summary,
        Page::Summary,
        (!app.results.is_empty()).then(|| app.results.len().to_string()),
    );
    nav_button(ui, app, crate::i18n::t("Teklif"), Glyph::Quote, Page::Quote, None);
    nav_caption(ui, crate::i18n::t("YARDIM"));
    nav_button(ui, app, crate::i18n::t("Hakkında"), Glyph::Info, Page::About, None);
    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        ui.add_space(10.0);
        ui.label(
            RichText::new(crate::i18n::t("Enter: parça ekle   •   F5: hesapla\nCtrl+S: kaydet   •   Ctrl+Z: geri al\nCtrl+D: çoğalt   •   Çift tık: forma al"))
                .color(Color32::from_rgb(71, 85, 105))
                .size(10.5),
        );
    });
}

fn on_quote_page_shown(app: &mut App) {
    if app.parts.iter().any(|p| p.is_valid()) {
        app.calculate(false, true);
    }
    app.refresh_quote();
}

// ============================================================================
// üst çubuk
// ============================================================================

fn top_bar(ui: &mut egui::Ui, app: &mut App) {
    let (title, sub) = match app.page {
        Page::Parts => (crate::i18n::t("Parçalar"), crate::i18n::t("Parçaları girin, kerf ve kesim ayarlarını yapın")),
        Page::Quote => (crate::i18n::t("Teklif"), crate::i18n::t("Malzeme ve kesim ücreti; iskonto, KDV ve tedarik durumuna göre")),
        Page::Plan => (crate::i18n::t("Yerleşim Planı"), crate::i18n::t("Profil cinsi ve kalınlığa göre ayrı ayrı kesim planı")),
        Page::Summary => (crate::i18n::t("Özet"), crate::i18n::t("Grup bazında boy profil adedi ve fire")),
        Page::About => (crate::i18n::t("Hakkında"), crate::i18n::t("Program hakkında detaylı bilgi, dil ve güncelleme")),
    };
    let avail = ui.available_width();
    // dar pencerede düğme kümesini küçült (Kaydet/PDF menülerde de var)
    let narrow = avail < 920.0;
    ui.horizontal_centered(|ui| {
        ui.add_space(20.0);
        ui.vertical(|ui| {
            // başlık sütunu, sağdaki düğme kümesinin altına taşmasın
            let reserve = if narrow { 470.0 } else { 660.0 };
            let maxw = (ui.available_width() - reserve).max(280.0).min(ui.available_width());
            ui.set_max_width(maxw);
            ui.add_space(6.0);
<<<<<<< HEAD
            ui.label(RichText::new(title).strong().size(18.0).color(theme::TEXT()));
            ui.label(RichText::new(sub).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(title).strong().size(18.0).color(theme::TEXT()));
            ui.label(RichText::new(sub).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(title).strong().size(18.0).color(theme::TEXT()));
            ui.label(RichText::new(sub).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(title).strong().size(18.0).color(theme::TEXT()));
            ui.label(RichText::new(sub).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(title).strong().size(18.0).color(theme::TEXT()));
            ui.label(RichText::new(sub).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(title).strong().size(18.0).color(theme::TEXT()));
            ui.label(RichText::new(sub).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(title).strong().size(18.0).color(theme::TEXT()));
            ui.label(RichText::new(sub).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(title).strong().size(18.0).color(theme::TEXT()));
            ui.label(RichText::new(sub).size(11.5).color(theme::MUTED()));
=======
            ui.label(RichText::new(title).strong().size(18.0).color(theme::TEXT));
            ui.label(RichText::new(sub).size(11.5).color(theme::MUTED));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(16.0);
            if btn_success(ui, crate::i18n::t("HESAPLA")).clicked() {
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
                app.calc_pending = true;
            }
            if app.calc_pending {
                ui.add_space(4.0);
                ui.add(egui::Spinner::new().color(theme::ACCENT()).size(16.0));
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
                app.calculate(true, false);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            }
            if !narrow && btn_primary(ui, crate::i18n::t("PDF Kaydet")).clicked() {
                app.export_pdf_dialog();
            }
            if !narrow && btn(ui, crate::i18n::t("Kaydet")).clicked() {
                app.save_project();
            }
            ui.add_space(4.0);
            ui.menu_button(crate::i18n::t("Araçlar"), |ui| {
                if ui.button(crate::i18n::t("Rapor bilgileri (firma, iş no, logo)...")).clicked() {
                    app.open_report_info();
                    ui.close();
                }
                ui.separator();
                if ui.button(crate::i18n::t("CSV içe aktar...")).clicked() {
                    app.import_csv_dialog();
                    ui.close();
                }
                if ui.button(crate::i18n::t("Excel'den parça içe aktar (.xlsx)...")).clicked() {
                    app.import_excel_dialog();
                    ui.close();
                }
                ui.menu_button(crate::i18n::t("kg/m otomatik hesapla (kutu profil)"), |ui| {
                    if ui.button(crate::i18n::t("Çelik (7,85 g/cm³)")).clicked() {
                        app.auto_kg_per_meter(7.85);
                        ui.close();
                    }
                    if ui.button(crate::i18n::t("Paslanmaz çelik (7,93 g/cm³)")).clicked() {
                        app.auto_kg_per_meter(7.93);
                        ui.close();
                    }
                    if ui.button(crate::i18n::t("Alüminyum (2,70 g/cm³)")).clicked() {
                        app.auto_kg_per_meter(2.70);
                        ui.close();
                    }
                });
                if ui.button(crate::i18n::t("Örnek veri yükle")).clicked() {
                    app.execute(Action::LoadSample);
                    ui.close();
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
                ui.separator();
                if ui.button(crate::i18n::t("Kesim ayarlarını dışa aktar...")).clicked() {
                    app.export_settings_profile_dialog();
                    ui.close();
                }
                if ui.button(crate::i18n::t("Kesim ayarlarını içe aktar...")).clicked() {
                    app.import_settings_profile_dialog();
                    ui.close();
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
            });
            ui.menu_button(crate::i18n::t("Dışa Aktar"), |ui| {
                if ui.button(crate::i18n::t("Teklif (PDF)")).clicked() {
                    app.export_quote_pdf();
                    ui.close();
                }
                if ui.button(crate::i18n::t("Kesim föyü (PDF)")).clicked() {
                    app.export_cut_sheet_dialog();
                    ui.close();
                }
                if ui.button(crate::i18n::t("Parça etiketleri (PDF)")).clicked() {
                    app.export_labels_dialog();
                    ui.close();
                }
                if ui.button(crate::i18n::t("Excel (.xlsx)")).clicked() {
                    app.export_excel_dialog();
                    ui.close();
                }
                if ui.button(crate::i18n::t("Plan görseli (PNG)")).clicked() {
                    app.export_plan_png_dialog();
                    ui.close();
                }
                if ui.button(crate::i18n::t("Plan görselini panoya kopyala")).clicked() {
                    app.export_plan_clipboard();
                    ui.close();
                }
                if ui.button(crate::i18n::t("Parça listesi (CSV)")).clicked() {
                    app.export_csv_dialog();
                    ui.close();
                }
            });
            ui.menu_button(crate::i18n::t("Dosya"), |ui| {
                if ui.button(crate::i18n::t("Yeni proje")).clicked() {
                    app.request_new_project();
                    ui.close();
                }
                if ui.button(crate::i18n::t("Aç...")).clicked() {
                    app.request_open(None);
                    ui.close();
                }
                ui.menu_button(crate::i18n::t("Son projeler"), |ui| {
                    let recent = app.recent.clone();
                    if recent.is_empty() {
                        ui.add_enabled(false, Button::new(crate::i18n::t("(yok)")));
                    } else {
                        for p in recent {
                            if ui.button(p.display().to_string()).clicked() {
                                app.request_open(Some(p));
                                ui.close();
                            }
                        }
                    }
                });
                ui.separator();
                if ui.button(crate::i18n::t("Kaydet")).clicked() {
                    app.save_project();
                    ui.close();
                }
                if ui.button(crate::i18n::t("Farklı kaydet...")).clicked() {
                    app.save_project_as();
                    ui.close();
                }
            });
            if app.dirty {
<<<<<<< HEAD
                chip(ui, crate::i18n::t("Kaydedilmemiş değişiklik"), theme::AMBER_SOFT(), theme::AMBER(), false);
=======
<<<<<<< HEAD
                chip(ui, crate::i18n::t("Kaydedilmemiş değişiklik"), theme::AMBER_SOFT(), theme::AMBER(), false);
=======
<<<<<<< HEAD
                chip(ui, crate::i18n::t("Kaydedilmemiş değişiklik"), theme::AMBER_SOFT(), theme::AMBER(), false);
=======
<<<<<<< HEAD
                chip(ui, crate::i18n::t("Kaydedilmemiş değişiklik"), theme::AMBER_SOFT(), theme::AMBER(), false);
=======
<<<<<<< HEAD
                chip(ui, crate::i18n::t("Kaydedilmemiş değişiklik"), theme::AMBER_SOFT(), theme::AMBER(), false);
=======
<<<<<<< HEAD
                chip(ui, crate::i18n::t("Kaydedilmemiş değişiklik"), theme::AMBER_SOFT(), theme::AMBER(), false);
=======
<<<<<<< HEAD
                chip(ui, crate::i18n::t("Kaydedilmemiş değişiklik"), theme::AMBER_SOFT(), theme::AMBER(), false);
=======
<<<<<<< HEAD
                chip(ui, crate::i18n::t("Kaydedilmemiş değişiklik"), theme::AMBER_SOFT(), theme::AMBER(), false);
=======
                chip(ui, crate::i18n::t("Kaydedilmemiş değişiklik"), theme::AMBER_SOFT, theme::AMBER, false);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            }
        });
    });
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
/// `a`'dan `b`'ye `t` (0..=1) oranında doğrusal geçiş yapan bayt değeri.
fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t.clamp(0.0, 1.0)).round() as u8
}

fn status_bar(ui: &mut egui::Ui, app: &mut App) {
    // Durum metni hiçbir zaman silinmez (önemli özetler kaybolmasın), ama
    // yeni ayarlandığında kısa süre daha belirgin görünür, ~2.5 sn içinde
    // her zamanki soluk tona durulur.
    let t = (app.status_set_at.elapsed().as_secs_f32() / 2.5).clamp(0.0, 1.0);
    let fresh = theme::TEXT_2();
    let settled = theme::MUTED();
    let status_col = Color32::from_rgb(
        lerp_u8(fresh.r(), settled.r(), t),
        lerp_u8(fresh.g(), settled.g(), t),
        lerp_u8(fresh.b(), settled.b(), t),
    );
    if t < 1.0 {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(150));
    }
    ui.horizontal_centered(|ui| {
        ui.add_space(18.0);
        ui.label(RichText::new(&app.status).color(status_col).size(11.5));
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
fn status_bar(ui: &mut egui::Ui, app: &mut App) {
    ui.horizontal_centered(|ui| {
        ui.add_space(18.0);
        ui.label(RichText::new(&app.status).color(theme::MUTED).size(11.5));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(14.0);
            let file = app
                .current_file
                .as_ref()
                .map(|f| f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
                .unwrap_or_else(|| crate::i18n::t("Adsız proje").into());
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
            let dot_col = if app.dirty { theme::AMBER() } else { theme::GREEN() };
            let (rect, _) = ui.allocate_exact_size(Vec2::new(8.0, 8.0), Sense::hover());
            ui.painter().circle_filled(rect.center(), 3.5, dot_col);
            ui.label(RichText::new(file).size(11.0).color(theme::TEXT_2()).strong());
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
            let dot_col = if app.dirty { theme::AMBER } else { theme::GREEN };
            let (rect, _) = ui.allocate_exact_size(Vec2::new(8.0, 8.0), Sense::hover());
            ui.painter().circle_filled(rect.center(), 3.5, dot_col);
            ui.label(RichText::new(file).size(11.0).color(theme::TEXT_2).strong());
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        });
    });
}

// ============================================================================
// sayfa: Parçalar
// ============================================================================

fn parts_page(ui: &mut egui::Ui, app: &mut App) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .id_salt("parts_page_scroll")
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                // sol: parça girişi + tablo — sağ: sekme bölmesi (C# sağ sütun düzeni)
                // NOT: horizontal_top kullanılmalı; ui.horizontal çocuklara yalnız
                // interact_size.y yükseklik ayırır ve içteki ScrollArea tek satıra
                // sıkışır (egui 0.38 davranışı).
                // Sütunlar new_child + açık max_rect ile yerleştirilir: içerik taşısa
                // bile sütun genişlikleri değişmez (sağ panel asla kenardan taşmaz).
                // 14 px: sayfa dikey kaydırma çubuğu payı.
                let avail_w = (ui.available_width() - 14.0).max(400.0);
                let start = ui.cursor().min;
                if avail_w >= 900.0 {
                    // ---- geniş pencere: yanyana iki sütun
                    let side_w = 300.0_f32.min(avail_w * 0.34).max(270.0);
                    let left_w = (avail_w - side_w - 12.0).max(380.0);
                    // sol sütun: parça girişi + parça listesi
                    let mut left_ui = ui.new_child(
                        UiBuilder::new()
                            .max_rect(Rect::from_min_size(start, Vec2::new(left_w, 1.0e5)))
                            .layout(Layout::top_down(Align::Min)),
                    );
                    entry_card(&mut left_ui, app);
                    left_ui.add_space(14.0);
                    parts_table_card(&mut left_ui, app);
                    let left_h = left_ui.min_rect().height();
                    // sağ sütun: sekme bölmesi
                    let side_x = start.x + left_w + 12.0;
                    let mut side_ui = ui.new_child(
                        UiBuilder::new()
                            .max_rect(Rect::from_min_size(
                                egui::Pos2::new(side_x, start.y),
                                Vec2::new(side_w, 1.0e5),
                            ))
                            .layout(Layout::top_down(Align::Min)),
                    );
                    side_panel(&mut side_ui, app);
                    let side_h = side_ui.min_rect().height();
                    // ana imleci iki sütunun ortak yüksekliği kadar ilerlet
                    let total_h = left_h.max(side_h);
                    ui.allocate_exact_size(Vec2::new(avail_w, total_h + 2.0), Sense::hover());
                } else {
                    // ---- dar pencere: alt alta (tablo tam genişlikte kalır)
                    let mut left_ui = ui.new_child(
                        UiBuilder::new()
                            .max_rect(Rect::from_min_size(start, Vec2::new(avail_w, 1.0e5)))
                            .layout(Layout::top_down(Align::Min)),
                    );
                    entry_card(&mut left_ui, app);
                    left_ui.add_space(14.0);
                    parts_table_card(&mut left_ui, app);
                    let left_h = left_ui.min_rect().height();
                    let y2 = start.y + left_h + 12.0;
                    let mut side_ui = ui.new_child(
                        UiBuilder::new()
                            .max_rect(Rect::from_min_size(
                                egui::Pos2::new(start.x, y2),
                                Vec2::new(avail_w, 1.0e5),
                            ))
                            .layout(Layout::top_down(Align::Min)),
                    );
                    side_panel(&mut side_ui, app);
                    let total_h = left_h + 12.0 + side_ui.min_rect().height();
                    ui.allocate_exact_size(Vec2::new(avail_w, total_h + 2.0), Sense::hover());
                }
            });
            ui.add_space(4.0);
        });
}

/// Sağ sekme bölmesi: sekmeler halinde "Kesim ayarları" ve "Gruplar".
fn side_panel(ui: &mut egui::Ui, app: &mut App) {
    card(ui, |ui| {
        let tab_id = egui::Id::unique("parts_side_tab");
        let mut tab: usize = ui.memory(|m| m.data.get_temp(tab_id).unwrap_or(0));
        ui.horizontal(|ui| {
            if side_tab(ui, crate::i18n::t("Kesim ayarları"), tab == 0, "st0").clicked() {
                tab = 0;
            }
            if side_tab(ui, "Gruplar", tab == 1, "st1").clicked() {
                tab = 1;
            }
        });
        ui.memory_mut(|m| m.data.insert_temp(tab_id, tab));
        ui.add_space(4.0);
        hairline(ui);
        ui.add_space(8.0);
        if tab == 0 {
            settings_fields(ui, app);
        } else {
            groups_panel(ui, app);
        }
    });
}

/// Sekme düğmesi: aktifken mavi dolgulu, pasifken düz.
fn side_tab(ui: &mut egui::Ui, text: impl Into<String>, active: bool, id_salt: &str) -> egui::Response {
    let rt = if active {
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
        RichText::new(text).strong().size(12.5).color(theme::ACCENT_DARK())
    } else {
        RichText::new(text).size(12.5).color(theme::TEXT_2())
    };
    let b = Button::new(rt)
        .fill(if active { theme::ACCENT_SOFT() } else { theme::CARD() })
        .stroke(Stroke::new(if active { 1.5 } else { 1.0 }, if active { theme::ACCENT() } else { theme::BORDER_STRONG() }))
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
        RichText::new(text).strong().size(12.5).color(theme::ACCENT_DARK)
    } else {
        RichText::new(text).size(12.5).color(theme::TEXT_2)
    };
    let b = Button::new(rt)
        .fill(if active { theme::ACCENT_SOFT } else { theme::CARD })
        .stroke(Stroke::new(if active { 1.5 } else { 1.0 }, if active { theme::ACCENT } else { theme::BORDER_STRONG }))
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        .corner_radius(8.0)
        .min_size(Vec2::new(0.0, 28.0));
    ui.push_id(id_salt, |ui| ui.add(b)).inner
}

/// Kesim ayarları alanı (sekme bölmesinin içeriği; C# BuildSettingsCard karşılığı).
fn settings_fields(ui: &mut egui::Ui, app: &mut App) {
    ui.label(
        RichText::new(crate::i18n::t("Bu değerler tüm hesaplamayı etkiler."))
            .size(11.0)
<<<<<<< HEAD
            .color(theme::MUTED()),
=======
<<<<<<< HEAD
            .color(theme::MUTED()),
=======
<<<<<<< HEAD
            .color(theme::MUTED()),
=======
<<<<<<< HEAD
            .color(theme::MUTED()),
=======
<<<<<<< HEAD
            .color(theme::MUTED()),
=======
<<<<<<< HEAD
            .color(theme::MUTED()),
=======
<<<<<<< HEAD
            .color(theme::MUTED()),
=======
<<<<<<< HEAD
            .color(theme::MUTED()),
=======
            .color(theme::MUTED),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    );
    ui.add_space(6.0);
    let mut opt = app.settings.optimize;
    if ui.checkbox(&mut opt, crate::i18n::t("Gelişmiş optimizasyon")).changed() {
        app.settings.optimize = opt;
        app.mark_dirty();
    }
    ui.add_space(8.0);
    // (başlık, değer, aralık, hız) — borrow çakışmasını önlemek için oku/yaz
    let fields: [(usize, String, f64, f64, f64, f64); 5] = [
        (0, crate::i18n::t("KERF (mm)"), app.settings.kerf, 0.0, 50.0, 0.5),
        (1, crate::i18n::t("BAŞ KIRPMA (mm)"), app.settings.trim_start, 0.0, 500.0, 1.0),
        (2, crate::i18n::t("SON KIRPMA (mm)"), app.settings.trim_end, 0.0, 500.0, 1.0),
        (3, crate::i18n::t("STOK BOYU (mm)"), app.settings.default_stock_length, 100.0, 20000.0, 10.0),
        (4, crate::i18n::t("ÜRETİM ADEDİ (SET)"), app.settings.multiplier as f64, 1.0, 10000.0, 1.0),
    ];
    for pair in fields.chunks(2) {
        ui.horizontal(|ui| {
            for &(key, ref cap, val, min, max, speed) in pair {
                ui.vertical(|ui| {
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
                    let tip = match key {
                        0 => crate::i18n::t("Bıçak/disk kalınlığı payı: her kesimde malzemeden bu kadar kayıp olur; stok boyu hesaplanırken düşülür."),
                        1 => crate::i18n::t("Stok çubuğun başından kullanılamayan pay (ör. ağızlık/temizleme)."),
                        2 => crate::i18n::t("Stok çubuğun sonundan kullanılamayan pay."),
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
                        3 => crate::i18n::t("Profil tedarikçisinden gelen standart çubuk boyu. Tüm gruplar bu boyu kullanır; gruba özel farklı boylar yalnızca eski .pnest proje dosyalarından gelebilir."),
                        _ => crate::i18n::t("Tüm parça adetlerini bu sayıyla çarpar (ör. aynı işi 5 kez üretecekseniz 5 girin)."),
                    };
                    ui.label(RichText::new(cap).strong().size(10.0).color(theme::FAINT())).on_hover_text(tip);
<<<<<<< HEAD
=======
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        3 => crate::i18n::t("Profil tedarikçisinden gelen standart çubuk boyu. Belirli bir profil için farklı bir boy gerekiyorsa gruptaki Ek Boylar alanını kullanın."),
                        _ => crate::i18n::t("Tüm parça adetlerini bu sayıyla çarpar (ör. aynı işi 5 kez üretecekseniz 5 girin)."),
                    };
                    ui.label(RichText::new(cap).strong().size(10.0).color(theme::FAINT())).on_hover_text(tip);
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
                    ui.label(RichText::new(cap).strong().size(10.0).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    let mut v = val;
                    let r = if key == 4 {
                        let mut iv = val.round() as i32;
                        let ir = drag_int(ui, &mut iv, 1, 10000, 138.0);
                        v = iv as f64;
                        ir
                    } else {
                        drag(ui, &mut v, min, max, speed, 138.0)
                    };
                    if r.changed() {
                        match key {
                            0 => app.settings.kerf = v,
                            1 => app.settings.trim_start = v,
                            2 => app.settings.trim_end = v,
                            3 => app.settings.default_stock_length = v,
                            _ => app.settings.multiplier = v.round() as i32,
                        }
                        app.mark_dirty();
                    }
                });
            }
        });
        ui.add_space(2.0);
    }
}

fn entry_card(ui: &mut egui::Ui, app: &mut App) {
    card(ui, |ui| {
        card_head(
            ui,
            crate::i18n::t("Parça girişi"),
            crate::i18n::t("Tüm alanlar tek satırda: boy yazın, Enter'a basın. \"1200x4\" = 4 adet, \"A1 1200 4\" = ad + boy + adet."),
            |ui| {
                if btn_toggle(ui, crate::i18n::t("Toplu giriş"), app.bulk_open).clicked() {
                    app.bulk_open = !app.bulk_open;
                }
            },
        );

        // alan kimlikleri/yanıtları — Enter ile ekleme ve odak dönüşü için
        let mut boy_id: Option<egui::Id> = None;
        let mut bulk_id: Option<egui::Id> = None;
        let mut field_ids: Vec<egui::Id> = Vec::new();
        let mut field_resps: Vec<egui::Response> = Vec::new();
        let mut refocus_boy = false;

        if app.bulk_open {
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Her satıra bir parça:   \"Ad Boy Adet\"   veya   \"Boy x Adet\"   (ör. A1 1200 4  •  850x6). \
                     Profil cinsi ve kalınlık satırdaki alanlardan alınır. Sekmeyle ayrılmış tam satır: Ad, Profil, Kalınlık, Boy, Adet. \
                     Bitirince Ctrl+Enter'a basın.",
                )
                .size(11.5)
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
                .color(theme::MUTED),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            );
            ui.horizontal(|ui| {
                let r = text_field_ml(ui, &mut app.bulk_text, ui.available_width() - 140.0, 84.0);
                bulk_id = Some(r.id);
                ui.vertical(|ui| {
                    ui.add_space(16.0);
                    if btn_primary(ui, crate::i18n::t("Listeye ekle")).clicked() {
                        let text = std::mem::take(&mut app.bulk_text);
                        app.add_from_text(&text);
                    }
                });
            });
            ui.add_space(6.0);
            hairline(ui);
            ui.add_space(4.0);
        }

        // ---- tek satır: Parça Adı - Boy - Adet - Profil Cinsi - Profil Kalınlığı - [Ekle]
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
        // Genişlikler mevcut alana göre oransal dağıtılır. Geniş düzenin alan
        // toplamı, sabit alt sınırlar (clamp) yüzünden 620–660 px satır
        // genişliğinde 1–12 px taşıp en sağdaki alanları (KALINLIK, + EKLE)
        // kenardan kesebiliyordu; artık geniş düzen yalnız gerçekten
        // sığıyorsa kullanılıyor, aksi hâlde iki satırlık dar düzene geçiliyor.
        let row_w = ui.available_width();
        let entry_btn_w = 88.0_f32;
        let entry_gap = 8.0_f32;
        let pool = (row_w - entry_btn_w - 5.0 * entry_gap).max(360.0);
        let w_name = (pool * 0.26).clamp(110.0, 260.0);
        let w_boy = (pool * 0.20).clamp(104.0, 150.0);
        let w_qty = (pool * 0.10).clamp(52.0, 90.0);
        let w_type = (pool * 0.22).clamp(88.0, 150.0);
        let w_thk = (pool * 0.16).clamp(80.0, 130.0);
        let wide_fits = w_name + w_boy + w_qty + (w_type + 32.0) + w_thk + entry_btn_w + 5.0 * entry_gap
            <= row_w + 0.5;
        if wide_fits {
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        // Genişlikler mevcut alana göre oransal dağıtılır; alan çok darsa (≈620 px
        // altı) iki satıra düşer — böylece hiçbir bileşen sıkışıp dikey metin olmaz.
        let row_w = ui.available_width();
        let entry_btn_w = 88.0_f32;
        let entry_gap = 8.0_f32;
        if row_w >= 620.0 {
            let pool = (row_w - entry_btn_w - 5.0 * entry_gap).max(360.0);
            let w_name = (pool * 0.26).clamp(110.0, 260.0);
            let w_boy = (pool * 0.20).clamp(104.0, 150.0);
            let w_qty = (pool * 0.10).clamp(52.0, 90.0);
            let w_type = (pool * 0.22).clamp(88.0, 150.0);
            let w_thk = (pool * 0.16).clamp(80.0, 130.0);
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            ui.horizontal(|ui| {
                // NOT: add_space(entry_gap) boşlukları tek boşluk kaynağıdır; egui'nin
                // otomatik item_spacing.x'i burada kapatılmazsa her boşluk 16 px olur
                // ve satır kartı sağa doğru aşırır (yan panel üzerine binner).
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.vertical(|ui| {
                    ui.set_max_width(w_name);
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    let r = ui.add_sized(
                        [w_name, 26.0],
                        TextEdit::singleline(&mut app.entry_name)
                            .id_salt("entry_name")
                            .desired_width(w_name)
                            .hint_text(crate::i18n::t("boş = otomatik")),
                    );
                    field_ids.push(r.id);
                    field_resps.push(r);
                });
                ui.add_space(entry_gap);
                ui.vertical(|ui| {
                    ui.set_max_width(w_boy);
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    let r = ui.add_sized(
                        [w_boy, 26.0],
                        TextEdit::singleline(&mut app.entry_len_text)
                            .id_salt("entry_len")
                            .desired_width(w_boy)
                            .hint_text(crate::i18n::t("ör. 1200x4")),
                    );
                    boy_id = Some(r.id);
                    field_ids.push(r.id);
                    field_resps.push(r);
                });
                ui.add_space(entry_gap);
                ui.vertical(|ui| {
                    ui.set_max_width(w_qty);
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    let r = drag_int(ui, &mut app.entry_qty, 1, 100000, w_qty);
                    field_ids.push(r.id);
                    field_resps.push(r);
                });
                ui.add_space(entry_gap);
                ui.vertical(|ui| {
                    ui.set_max_width(w_type + 32.0);
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        // Metin genişliği eldeki gerçek boşluktan hesaplanır: satır
                        // daraltılırsa önce metin alanı küçülür, 24 px'lik kol asla
                        // taşmaz/kırpılmaz.
                        let avail = ui.available_width();
                        let tw = (avail - 8.0 - 24.0).max(40.0);
                        let r = ui.add_sized(
                            [tw, 26.0],
                            TextEdit::singleline(&mut app.entry_type)
                                .id_salt("entry_type")
                                .desired_width(tw)
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
=======
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        let r = ui.add_sized(
                            [w_type, 26.0],
                            TextEdit::singleline(&mut app.entry_type)
                                .id_salt("entry_type")
                                .desired_width(w_type)
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                                .hint_text(crate::i18n::t("ör. 20x10")),
                        );
                        field_ids.push(r.id);
                        field_resps.push(r);
                        preset_handle(
                            ui,
                            "entry_type_handle",
                            &mut app.entry_type,
                            &TYPE_PRESETS,
                            crate::i18n::t("Hazır profil cinslerini seç"),
                        );
                    });
                });
                ui.add_space(entry_gap);
                ui.vertical(|ui| {
                    ui.set_max_width(w_thk);
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    let r = drag(ui, &mut app.entry_thick, 0.1, 100.0, 0.5, w_thk);
                    field_ids.push(r.id);
                    field_resps.push(r);
                });
                ui.add_space(entry_gap);
                ui.vertical(|ui| {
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
                    ui.label(RichText::new(" ").strong().size(10.0).color(theme::FAINT()));
                    let b = Button::new(RichText::new(crate::i18n::t("+ Ekle")).strong().size(13.0).color(Color32::WHITE))
                        .fill(theme::GREEN_BTN())
                        .stroke(Stroke::new(1.0, theme::GREEN_BTN()))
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
<<<<<<< HEAD
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
                    ui.label(RichText::new(" ").strong().size(10.0).color(theme::FAINT()));
                    let b = Button::new(RichText::new(crate::i18n::t("+ Ekle")).strong().size(13.0).color(Color32::WHITE))
                        .fill(theme::GREEN())
                        .stroke(Stroke::new(1.0, theme::GREEN()))
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
=======
                    ui.label(RichText::new(" ").strong().size(10.0).color(theme::FAINT));
                    let b = Button::new(RichText::new(crate::i18n::t("+ Ekle")).strong().size(13.0).color(Color32::WHITE))
                        .fill(theme::GREEN)
                        .stroke(Stroke::new(1.0, theme::GREEN))
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        .corner_radius(8.0)
                        .min_size(Vec2::new(entry_btn_w, 28.0));
                    if ui.add(b).clicked() {
                        app.add_entry();
                        refocus_boy = true;
                    }
                });
            });
        } else {
            // dar düzen: iki satır (ad + boy + adet / cinsi + kalınlık + ekle)
            ui.horizontal(|ui| {
                // add_space(entry_gap) tek boşluk kaynağı (bkz. geniş düzen notu)
                ui.spacing_mut().item_spacing.x = 0.0;
                // ad alanı kalan boşluğu alır: boy 112 + adet 52 + 2 boşluk
                let name_w = (ui.available_width() - 188.0).max(90.0);
                ui.vertical(|ui| {
                    ui.set_max_width(name_w);
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT()));
=======
                    ui.label(RichText::new(crate::i18n::t("PARÇA ADI")).strong().size(10.0).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    let r = ui.add_sized(
                        [name_w, 26.0],
                        TextEdit::singleline(&mut app.entry_name)
                            .id_salt("entry_name")
                            .desired_width(name_w)
                            .hint_text(crate::i18n::t("boş = otomatik")),
                    );
                    field_ids.push(r.id);
                    field_resps.push(r);
                });
                ui.add_space(entry_gap);
                ui.vertical(|ui| {
                    ui.set_max_width(120.0);
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
                    ui.label(RichText::new(crate::i18n::t("BOY (mm)")).strong().size(10.0).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    let r = ui.add_sized(
                        [112.0, 26.0],
                        TextEdit::singleline(&mut app.entry_len_text)
                            .id_salt("entry_len")
                            .desired_width(112.0)
                            .hint_text(crate::i18n::t("ör. 1200x4")),
                    );
                    boy_id = Some(r.id);
                    field_ids.push(r.id);
                    field_resps.push(r);
                });
                ui.add_space(entry_gap);
                ui.vertical(|ui| {
                    ui.set_max_width(56.0);
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT()));
=======
                    ui.label(RichText::new(crate::i18n::t("ADET")).strong().size(10.0).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    let r = drag_int(ui, &mut app.entry_qty, 1, 100000, 52.0);
                    field_ids.push(r.id);
                    field_resps.push(r);
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.vertical(|ui| {
                    ui.set_max_width(146.0);
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        // geniş düzenle aynı mantık: kol (24 px) için pay bırak,
                        // metin alanı kalan boşluğa göre hesaplansın
                        let avail = ui.available_width();
                        let tw = (avail - 8.0 - 24.0).max(40.0);
                        let r = ui.add_sized(
                            [tw, 26.0],
                            TextEdit::singleline(&mut app.entry_type)
                                .id_salt("entry_type")
                                .desired_width(tw)
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT()));
=======
                    ui.label(RichText::new(crate::i18n::t("PROFİL CİNSİ")).strong().size(10.0).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        let r = ui.add_sized(
                            [112.0, 26.0],
                            TextEdit::singleline(&mut app.entry_type)
                                .id_salt("entry_type")
                                .desired_width(112.0)
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                                .hint_text(crate::i18n::t("ör. 20x10")),
                        );
                        field_ids.push(r.id);
                        field_resps.push(r);
                        preset_handle(
                            ui,
                            "entry_type_handle",
                            &mut app.entry_type,
                            &TYPE_PRESETS,
                            crate::i18n::t("Hazır profil cinslerini seç"),
                        );
                    });
                });
                ui.add_space(entry_gap);
                ui.vertical(|ui| {
                    ui.set_max_width(120.0);
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT()));
=======
                    ui.label(RichText::new(crate::i18n::t("KALINLIK (mm)")).strong().size(10.0).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    let r = drag(ui, &mut app.entry_thick, 0.1, 100.0, 0.5, 106.0);
                    field_ids.push(r.id);
                    field_resps.push(r);
                });
                ui.add_space(entry_gap);
                ui.vertical(|ui| {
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
                    ui.label(RichText::new(" ").strong().size(10.0).color(theme::FAINT()));
                    let b = Button::new(RichText::new(crate::i18n::t("+ Ekle")).strong().size(13.0).color(Color32::WHITE))
                        .fill(theme::GREEN_BTN())
                        .stroke(Stroke::new(1.0, theme::GREEN_BTN()))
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
<<<<<<< HEAD
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
                    ui.label(RichText::new(" ").strong().size(10.0).color(theme::FAINT()));
                    let b = Button::new(RichText::new(crate::i18n::t("+ Ekle")).strong().size(13.0).color(Color32::WHITE))
                        .fill(theme::GREEN())
                        .stroke(Stroke::new(1.0, theme::GREEN()))
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
=======
                    ui.label(RichText::new(" ").strong().size(10.0).color(theme::FAINT));
                    let b = Button::new(RichText::new(crate::i18n::t("+ Ekle")).strong().size(13.0).color(Color32::WHITE))
                        .fill(theme::GREEN)
                        .stroke(Stroke::new(1.0, theme::GREEN))
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        .corner_radius(8.0)
                        .min_size(Vec2::new(entry_btn_w, 28.0));
                    if ui.add(b).clicked() {
                        app.add_entry();
                        refocus_boy = true;
                    }
                });
            });
        }

        // canlı önizleme: "şu an ne eklenecek?"
        ui.add_space(2.0);
        entry_preview(ui, app);

        // ---- Enter ile ekleme / Ctrl+Enter ile toplu ekleme
        // Tek satırlık alanlar Enter'da odağı bırakır (egui davranışı); o karede
        // focused() boşalır — bu yüzden "bu karede odak kaybı" da girişe sayılır.
        let enter = ui.ctx().input(|i| i.key_pressed(Key::Enter));
        let ctrl = ui.ctx().input(|i| i.modifiers.ctrl);
        let focused = ui.ctx().memory(|m| m.focused());
        let in_entry = focused.is_some_and(|f| field_ids.contains(&f));
        let lost_now = field_resps.iter().any(|r| r.lost_focus());
        let in_bulk = bulk_id.is_some_and(|b| focused == Some(b));
        if in_bulk && enter && ctrl {
            let text = std::mem::take(&mut app.bulk_text);
            app.add_from_text(&text);
        } else if enter && (in_entry || lost_now) {
            app.add_entry();
            refocus_boy = true;
        } else if app.focus_entry {
            // çift tıklama ile satır forma yüklendi → boy alanına odak ver
            app.focus_entry = false;
            refocus_boy = true;
        }
        if refocus_boy {
            if let Some(bid) = boy_id {
                ui.ctx().memory_mut(|m| m.request_focus(bid));
            }
        }

        ui.add_space(8.0);
        hairline(ui);
        ui.add_space(6.0);

        // araç çubuğu (küme küme)
        ui.horizontal_wrapped(|ui| {
            if btn_sm(ui, crate::i18n::t("Geri al")).clicked() {
                app.undo();
            }
            if btn_sm(ui, crate::i18n::t("Yinele")).clicked() {
                app.redo();
            }
            ui.add_space(6.0);
            if btn_sm(ui, crate::i18n::t("Birleştir")).clicked() {
                app.merge_duplicates();
            }
            if btn_sm(ui, crate::i18n::t("Sırala")).clicked() {
                app.sort_parts();
            }
            ui.add_space(6.0);
            if btn_sm(ui, crate::i18n::t("Çoğalt")).clicked() {
                app.duplicate_selected();
            }
            if btn_sm(ui, crate::i18n::t("Sil")).clicked() {
                app.delete_selected();
            }
            ui.add_space(6.0);
            if btn_sm(ui, crate::i18n::t("Tümünü seç")).clicked() {
                app.select_all();
            }
            if btn_sm(ui, crate::i18n::t("Toplu düzenle")).clicked() {
                if app.selected.is_empty() {
                    app.set_status(crate::i18n::t("Önce tablodan düzenlenecek satırları seçin (Seç sütununu kullanın)."));
                } else {
                    app.modal = Modal::BulkEdit {
                        state: BulkEditState {
                            thick: 2.0,
                            qty_mult: 2,
                            type_text: app.known_types().first().cloned().unwrap_or_default(),
                            ..Default::default()
                        },
                    };
                }
            }
            ui.add_space(6.0);
            if btn_sm(ui, crate::i18n::t("Yapıştır")).clicked() {
                app.paste_from_clipboard();
            }
            if btn_danger(ui, crate::i18n::t("Temizle")).clicked() {
                app.request_clear_parts();
            }
        });
        ui.add_space(2.0);
    });
}

/// Hızlı giriş satırının altındaki canlı önizleme: "şu an ne eklenecek?"
fn entry_preview(ui: &mut egui::Ui, app: &App) {
    let raw = app.entry_len_text.trim();
    let (text, col) = if raw.is_empty() {
        (
            crate::i18n::t("Boy girip Enter'a basın; ad vermezseniz otomatik verilir (P1, P2, …). Profil cinsi ve kalınlık satırdaki alanlardan alınır.")
                .to_string(),
<<<<<<< HEAD
            theme::FAINT(),
=======
<<<<<<< HEAD
            theme::FAINT(),
=======
<<<<<<< HEAD
            theme::FAINT(),
=======
<<<<<<< HEAD
            theme::FAINT(),
=======
<<<<<<< HEAD
            theme::FAINT(),
=======
<<<<<<< HEAD
            theme::FAINT(),
=======
<<<<<<< HEAD
            theme::FAINT(),
=======
<<<<<<< HEAD
            theme::FAINT(),
=======
            theme::FAINT,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        )
    } else if let Some((len, name_ovr, qty_ovr)) = App::parse_len_text(raw) {
        let qty = qty_ovr.unwrap_or(app.entry_qty);
        let name = match name_ovr {
            Some(n) => n,
            None => {
                let n = app.entry_name.trim().to_string();
                if n.is_empty() { app.auto_name() } else { n }
            }
        };
        let t = app.entry_type.trim();
        let mut s = format!(
            "Eklenecek: {}   •   {} / {} mm   •   {} mm × {} adet",
            name,
            if t.is_empty() { "?" } else { t },
            fmt_n(app.entry_thick),
            fmt_n(len),
            qty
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
<<<<<<< HEAD
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        let mut c = theme::MUTED();
        if t.is_empty() {
            s.push_str(&crate::i18n::t("   —  profil cinsi boş!"));
            c = theme::RED();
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
        let mut c = theme::MUTED;
        if t.is_empty() {
            s.push_str(&crate::i18n::t("   —  profil cinsi boş!"));
            c = theme::RED;
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        }
        (s, c)
    } else {
        (
            crate::i18n::t("Boy anlaşılamadı — geçerli yazımlar:  1200  •  1.200  •  1200x4  •  A1 1200 4").to_string(),
<<<<<<< HEAD
            theme::RED(),
=======
<<<<<<< HEAD
            theme::RED(),
=======
<<<<<<< HEAD
            theme::RED(),
=======
<<<<<<< HEAD
            theme::RED(),
=======
<<<<<<< HEAD
            theme::RED(),
=======
<<<<<<< HEAD
            theme::RED(),
=======
<<<<<<< HEAD
            theme::RED(),
=======
<<<<<<< HEAD
            theme::RED(),
=======
            theme::RED,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        )
    };
    ui.label(RichText::new(text).size(11.0).color(col));
}

fn parts_table_card(ui: &mut egui::Ui, app: &mut App) {
    card(ui, |ui| {
        // başlık + istatistik rozetleri (sahipli değerler — borrow çakışması olmasın)
        let mut valid_parts: i64 = 0;
        let mut pieces: i32 = 0;
        let mut total: f64 = 0.0;
        let mut group_keys: Vec<(String, f64)> = Vec::new();
        let mut bad: usize = 0;
        for p in &app.parts {
            if p.is_valid() {
                valid_parts += 1;
                pieces += p.qty;
                total += p.total_length();
                let k = (crate::fmt::norm(&p.profile_type), p.thickness);
                if !group_keys.contains(&k) {
                    group_keys.push(k);
                }
            } else {
                bad += 1;
            }
        }
        card_head(ui, crate::i18n::t("Parça listesi"), crate::i18n::t("Satırları doğrudan düzenleyin; çift tıklayınca hızlı giriş formuna yüklenir."), |ui| {
            if bad > 0 {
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
                chip(ui, &crate::tfmt!("{bad} hatalı satır", "{bad} invalid rows"), theme::RED_SOFT(), theme::RED(), true);
            }
            chip(ui, &crate::tfmt!("{} grup", "{} groups", group_keys.len()), theme::ACCENT_SOFT(), theme::ACCENT_DARK(), false);
            chip(ui, &crate::tfmt!("{} parça", "{} parts", pieces), theme::ACCENT_SOFT(), theme::ACCENT_DARK(), false);
            chip(ui, &crate::tfmt!("{} satır", "{} rows", app.parts.len()), theme::ACCENT_SOFT(), theme::ACCENT_DARK(), false);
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
                chip(ui, &crate::tfmt!("{bad} hatalı satır", "{bad} invalid rows"), theme::RED_SOFT, theme::RED, true);
            }
            chip(ui, &crate::tfmt!("{} grup", "{} groups", group_keys.len()), theme::ACCENT_SOFT, theme::ACCENT_DARK, false);
            chip(ui, &crate::tfmt!("{} parça", "{} parts", pieces), theme::ACCENT_SOFT, theme::ACCENT_DARK, false);
            chip(ui, &crate::tfmt!("{} satır", "{} rows", app.parts.len()), theme::ACCENT_SOFT, theme::ACCENT_DARK, false);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        });

        if app.parts.is_empty() {
            empty_state(
                ui,
                crate::i18n::t("Henüz parça eklenmedi"),
                crate::i18n::t("Yukarıdaki hızlı giriş satırını kullanın, \"Toplu giriş\" yapın veya Araçlar > Örnek veri yükle"),
                130.0,
            );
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
<<<<<<< HEAD
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        // ---- arama/süzme: yalnız görünümü etkiler, app.parts'ı değiştirmez
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("🔍").size(13.0).color(theme::FAINT()));
            ui.add(
                TextEdit::singleline(&mut app.parts_filter)
                    .hint_text(crate::i18n::t("Ad veya profil cinsine göre ara..."))
                    .desired_width(260.0),
            );
            if !app.parts_filter.is_empty() && btn(ui, "×").clicked() {
                app.parts_filter.clear();
            }
        });
        ui.add_space(2.0);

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
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height(560.0)
            .id_salt("parts_scroll")
            .show(ui, |ui| {
                // satırlar bitişik dursun: aralardaki boşluk sayfa zeminini gösterip
                // "dar/dağınık" görünüm yapmasın (ayraçlar satır çizgileriyle verilir)
                ui.spacing_mut().item_spacing.y = 0.0;
                let avail = ui.available_width();
                let cols = [
                    Col::new("NO", 32.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("SEÇ"), 42.0, Align2::CENTER_CENTER),
                    Col::flex(crate::i18n::t("PARÇA ADI"), 150.0, Align2::LEFT_CENTER),
                    Col::new(crate::i18n::t("PROFİL CİNSİ"), 146.0, Align2::LEFT_CENTER),
                    Col::new(crate::i18n::t("KALINLIK"), 84.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("BOY (mm)"), 96.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("ADET"), 70.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("TOPLAM BOY"), 96.0, Align2::RIGHT_CENTER),
                    Col::new("", 36.0, Align2::CENTER_CENTER),
                ];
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
                let widths = table_header(ui, "parts", &cols, avail);
                let known = app.known_types();
                // son eklenen satır (sınırda ise yok say)
                let last_added = app.last_added.filter(|i| *i < app.parts.len());
                let filter_active = !app.parts_filter.trim().is_empty();
                let filter_norm = crate::fmt::norm(&app.parts_filter);
                let mut shown: usize = 0;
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
                let widths = table_header(ui, &cols, avail);
                let known = app.known_types();
                // son eklenen satır (sınırda ise yok say)
                let last_added = app.last_added.filter(|i| *i < app.parts.len());
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                for i in 0..app.parts.len() {
                    if i >= app.parts.len() {
                        break; // döngü sırasında satır silindi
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
                    if filter_active {
                        let hay = crate::fmt::norm(&format!("{} {}", app.parts[i].name, app.parts[i].profile_type));
                        if !hay.contains(filter_norm.as_str()) {
                            continue;
                        }
                    }
                    shown += 1;
                    let orig = app.parts[i].clone();
                    let mut p = orig.clone();
                    let valid_row = p.is_valid();
                    let txt_col = if valid_row { theme::TEXT() } else { theme::RED() };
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
                    let orig = app.parts[i].clone();
                    let mut p = orig.clone();
                    let valid_row = p.is_valid();
                    let txt_col = if valid_row { theme::TEXT } else { theme::RED };
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    let mut sel = app.selected.contains(&i);
                    let mut del = false;
                    let is_last = last_added == Some(i);

                    let row_resp = table_row(
                        ui,
                        &widths,
                        i,
                        sel,
                        !valid_row,
<<<<<<< HEAD
                        if is_last { Some(theme::GREEN_SOFT()) } else { None },
                        |ui, cells| {
                            cell_text(ui, cells[0], &format!("{}", i + 1), Align2::RIGHT_CENTER, if is_last { theme::GREEN() } else { theme::FAINT() }, 12.0, is_last);
=======
<<<<<<< HEAD
                        if is_last { Some(theme::GREEN_SOFT()) } else { None },
                        |ui, cells| {
                            cell_text(ui, cells[0], &format!("{}", i + 1), Align2::RIGHT_CENTER, if is_last { theme::GREEN() } else { theme::FAINT() }, 12.0, is_last);
=======
<<<<<<< HEAD
                        if is_last { Some(theme::GREEN_SOFT()) } else { None },
                        |ui, cells| {
                            cell_text(ui, cells[0], &format!("{}", i + 1), Align2::RIGHT_CENTER, if is_last { theme::GREEN() } else { theme::FAINT() }, 12.0, is_last);
=======
<<<<<<< HEAD
                        if is_last { Some(theme::GREEN_SOFT()) } else { None },
                        |ui, cells| {
                            cell_text(ui, cells[0], &format!("{}", i + 1), Align2::RIGHT_CENTER, if is_last { theme::GREEN() } else { theme::FAINT() }, 12.0, is_last);
=======
<<<<<<< HEAD
                        if is_last { Some(theme::GREEN_SOFT()) } else { None },
                        |ui, cells| {
                            cell_text(ui, cells[0], &format!("{}", i + 1), Align2::RIGHT_CENTER, if is_last { theme::GREEN() } else { theme::FAINT() }, 12.0, is_last);
=======
<<<<<<< HEAD
                        if is_last { Some(theme::GREEN_SOFT()) } else { None },
                        |ui, cells| {
                            cell_text(ui, cells[0], &format!("{}", i + 1), Align2::RIGHT_CENTER, if is_last { theme::GREEN() } else { theme::FAINT() }, 12.0, is_last);
=======
<<<<<<< HEAD
                        if is_last { Some(theme::GREEN_SOFT()) } else { None },
                        |ui, cells| {
                            cell_text(ui, cells[0], &format!("{}", i + 1), Align2::RIGHT_CENTER, if is_last { theme::GREEN() } else { theme::FAINT() }, 12.0, is_last);
=======
<<<<<<< HEAD
                        if is_last { Some(theme::GREEN_SOFT()) } else { None },
                        |ui, cells| {
                            cell_text(ui, cells[0], &format!("{}", i + 1), Align2::RIGHT_CENTER, if is_last { theme::GREEN() } else { theme::FAINT() }, 12.0, is_last);
=======
                        if is_last { Some(theme::GREEN_SOFT) } else { None },
                        |ui, cells| {
                            cell_text(ui, cells[0], &format!("{}", i + 1), Align2::RIGHT_CENTER, if is_last { theme::GREEN } else { theme::FAINT }, 12.0, is_last);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                            cell_check(ui, cells[1], &mut sel);
                            cell_edit(ui, cells[2], &format!("pn{i}"), &mut p.name, txt_col);
                            cell_type(ui, cells[3], &format!("pt{i}"), &mut p.profile_type, &known, txt_col);
                            cell_drag(ui, cells[4], &format!("pk{i}"), &mut p.thickness, 0.1, 100.0, 0.5, txt_col);
                            cell_drag(ui, cells[5], &format!("pl{i}"), &mut p.length, 0.0, 100000.0, 10.0, txt_col);
                            cell_drag_int(ui, cells[6], &format!("pq{i}"), &mut p.qty, 1, 100000, txt_col);
                            cell_text(
                                ui,
                                cells[7],
                                &fmt_n(p.total_length()),
                                Align2::RIGHT_CENTER,
<<<<<<< HEAD
                                theme::TEXT_2(),
=======
<<<<<<< HEAD
                                theme::TEXT_2(),
=======
<<<<<<< HEAD
                                theme::TEXT_2(),
=======
<<<<<<< HEAD
                                theme::TEXT_2(),
=======
<<<<<<< HEAD
                                theme::TEXT_2(),
=======
<<<<<<< HEAD
                                theme::TEXT_2(),
=======
<<<<<<< HEAD
                                theme::TEXT_2(),
=======
<<<<<<< HEAD
                                theme::TEXT_2(),
=======
                                theme::TEXT_2,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                                12.5,
                                true,
                            );
                            del = cell_delete(ui, cells[8], &format!("px{i}"));
                        },
                    );

                    // çift tıklama: satırı hızlı giriş formuna yükle
                    if row_resp.double_clicked() {
                        app.load_row_to_entry(i);
                    }
                    // son eklenen: yeşil işaret çubuğu + bir kez görünüre kaydır
                    if is_last && !sel {
                        let p2 = ui.painter_at(row_resp.rect);
                        p2.rect_filled(
                            Rect::from_min_size(row_resp.rect.left_top(), Vec2::new(3.0, row_resp.rect.height())),
                            0.0,
<<<<<<< HEAD
                            theme::GREEN(),
=======
<<<<<<< HEAD
                            theme::GREEN(),
=======
<<<<<<< HEAD
                            theme::GREEN(),
=======
<<<<<<< HEAD
                            theme::GREEN(),
=======
<<<<<<< HEAD
                            theme::GREEN(),
=======
<<<<<<< HEAD
                            theme::GREEN(),
=======
<<<<<<< HEAD
                            theme::GREEN(),
=======
<<<<<<< HEAD
                            theme::GREEN(),
=======
                            theme::GREEN,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        );
                    }
                    if is_last && app.scroll_to_last {
                        row_resp.scroll_to_me(Some(egui::Align::Center));
                        app.scroll_to_last = false;
                    }
                    row_resp.on_hover_text(crate::i18n::t("Çift tık: satırı hızlı giriş formuna yükler"));

                    if del {
                        app.delete_row(i);
                        continue;
                    }
                    if sel != app.selected.contains(&i) {
                        if sel {
                            app.selected.insert(i);
                        } else {
                            app.selected.remove(&i);
                        }
                    }
                    if p != orig {
                        app.parts[i] = p;
                        app.mark_dirty();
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
<<<<<<< HEAD
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                if filter_active && shown == 0 {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(crate::i18n::t("Aramayla eşleşen satır yok."))
                            .size(12.5)
                            .color(theme::MUTED()),
                    );
                }

                // toplam satırı
                if valid_parts > 0 {
                    table_row(ui, &widths, 0, false, false, Some(theme::ACCENT_SOFT()), |ui, cells| {
                        let label = Rect::from_min_max(cells[0].left_top(), cells[6].right_bottom());
                        cell_text(ui, label, "TOPLAM", Align2::LEFT_CENTER, theme::ACCENT_DARK(), 12.0, true);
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
                // toplam satırı
                if valid_parts > 0 {
                    table_row(ui, &widths, 0, false, false, Some(theme::ACCENT_SOFT), |ui, cells| {
                        let label = Rect::from_min_max(cells[0].left_top(), cells[6].right_bottom());
                        cell_text(ui, label, "TOPLAM", Align2::LEFT_CENTER, theme::ACCENT_DARK, 12.0, true);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        cell_text(
                            ui,
                            cells[7],
                            &fmt_n(total),
                            Align2::RIGHT_CENTER,
<<<<<<< HEAD
                            theme::ACCENT_DARK(),
=======
<<<<<<< HEAD
                            theme::ACCENT_DARK(),
=======
<<<<<<< HEAD
                            theme::ACCENT_DARK(),
=======
<<<<<<< HEAD
                            theme::ACCENT_DARK(),
=======
<<<<<<< HEAD
                            theme::ACCENT_DARK(),
=======
<<<<<<< HEAD
                            theme::ACCENT_DARK(),
=======
<<<<<<< HEAD
                            theme::ACCENT_DARK(),
=======
<<<<<<< HEAD
                            theme::ACCENT_DARK(),
=======
                            theme::ACCENT_DARK,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                            13.0,
                            true,
                        );
                    });
                }
                // son satırın kart kenarına sıkışmasını önle
                ui.add_space(10.0);
            });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::new(16.0, 14.0), Sense::hover());
            let dot = Rect::from_min_size(r.left_top() + Vec2::new(2.0, 3.0), Vec2::splat(8.0));
            let p2 = ui.painter_at(dot);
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
            p2.rect_filled(dot, CornerRadius::same(2), theme::GREEN_SOFT());
            p2.rect_filled(
                Rect::from_min_size(dot.left_top(), Vec2::new(3.0, dot.height())),
                0.0,
                theme::GREEN(),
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
            p2.rect_filled(dot, CornerRadius::same(2), theme::GREEN_SOFT);
            p2.rect_filled(
                Rect::from_min_size(dot.left_top(), Vec2::new(3.0, dot.height())),
                0.0,
                theme::GREEN,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            );
            ui.label(
                RichText::new(crate::i18n::t("Son eklenen satır   •   Satıra çift tık: hızlı giriş formuna yükler   •   Enter: ekler"))
                    .size(10.5)
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
                    .color(theme::FAINT),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            );
        });
    });
}

/// Grup dağılımı (sekme bölmesinin "Gruplar" sekmesi içeriği).
fn groups_panel(ui: &mut egui::Ui, app: &mut App) {
    let mut groups: Vec<(String, f64, i32, f64)> = Vec::new();
    for p in app.parts.iter().filter(|p| p.is_valid()) {
        let key = crate::fmt::norm(&p.profile_type);
        if let Some(g) = groups
            .iter_mut()
            .find(|(t, th, _, _)| *t == key && (*th - p.thickness).abs() < 1e-9)
        {
            g.2 += p.qty;
            g.3 += p.total_length();
        } else {
            groups.push((p.profile_type.trim().to_string(), p.thickness, p.qty, p.total_length()));
        }
    }
    groups.sort_by(|a, b| {
        crate::fmt::cmp_ignore_case(&crate::fmt::norm(&a.0), &crate::fmt::norm(&b.0))
            .then(a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    });
    if groups.is_empty() {
        ui.label(
            RichText::new(crate::i18n::t("Henüz geçerli parça yok. Parça ekledikçe profil cinsi + kalınlık grupları burada listelenir."))
                .size(11.5)
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
                .color(theme::MUTED),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
        return;
    }
    ui.label(
        RichText::new(crate::tfmt!("Grup dağılımı ({} grup)", "Group distribution ({} groups)", groups.len()))
            .strong()
            .size(13.0)
<<<<<<< HEAD
            .color(theme::TEXT()),
=======
<<<<<<< HEAD
            .color(theme::TEXT()),
=======
<<<<<<< HEAD
            .color(theme::TEXT()),
=======
<<<<<<< HEAD
            .color(theme::TEXT()),
=======
<<<<<<< HEAD
            .color(theme::TEXT()),
=======
<<<<<<< HEAD
            .color(theme::TEXT()),
=======
<<<<<<< HEAD
            .color(theme::TEXT()),
=======
<<<<<<< HEAD
            .color(theme::TEXT()),
=======
            .color(theme::TEXT),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    );
    ui.add_space(6.0);
    let cols = [
        Col::flex(crate::i18n::t("CİNS"), 110.0, Align2::LEFT_CENTER),
        Col::new(crate::i18n::t("KALINLIK"), 64.0, Align2::RIGHT_CENTER),
        Col::new(crate::i18n::t("PARÇA"), 48.0, Align2::RIGHT_CENTER),
        Col::new(crate::i18n::t("TOPLAM (m)"), 66.0, Align2::RIGHT_CENTER),
    ];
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
    let widths = table_header(ui, "groups", &cols, ui.available_width());
    for (i, (t, th, q, total)) in groups.iter().enumerate() {
        table_row(ui, &widths, i, false, false, None, |ui, cells| {
            cell_text(ui, cells[0], t, Align2::LEFT_CENTER, theme::TEXT(), 12.0, false);
            cell_text(ui, cells[1], &fmt_n(*th), Align2::RIGHT_CENTER, theme::TEXT_2(), 12.0, false);
            cell_text(ui, cells[2], &q.to_string(), Align2::RIGHT_CENTER, theme::TEXT_2(), 12.0, false);
            cell_text(ui, cells[3], &fmt_n2(*total / 1000.0), Align2::RIGHT_CENTER, theme::TEXT_2(), 12.0, true);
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
    let widths = table_header(ui, &cols, ui.available_width());
    for (i, (t, th, q, total)) in groups.iter().enumerate() {
        table_row(ui, &widths, i, false, false, None, |ui, cells| {
            cell_text(ui, cells[0], t, Align2::LEFT_CENTER, theme::TEXT, 12.0, false);
            cell_text(ui, cells[1], &fmt_n(*th), Align2::RIGHT_CENTER, theme::TEXT_2, 12.0, false);
            cell_text(ui, cells[2], &q.to_string(), Align2::RIGHT_CENTER, theme::TEXT_2, 12.0, false);
            cell_text(ui, cells[3], &fmt_n2(*total / 1000.0), Align2::RIGHT_CENTER, theme::TEXT_2, 12.0, true);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        });
    }
}

// ============================================================================
// sayfa: Yerleşim planı
// ============================================================================

fn plan_page(ui: &mut egui::Ui, app: &mut App) {
    // üst istatistik şeridi
    let empty = app.results.is_empty();
    let bars: usize = app.results.iter().map(|r| r.bar_count()).sum();
    let pieces: usize = app.results.iter().map(|r| r.piece_count()).sum();
    let total_stock: f64 = app.results.iter().map(|r| r.total_stock()).sum();
    let waste: f64 = app.results.iter().map(|r| r.waste_length()).sum();
    let waste_pct = if total_stock > 0.0 { waste / total_stock * 100.0 } else { 0.0 };

    ui.horizontal_wrapped(|ui| {
        stat_card(
            ui,
            crate::i18n::t("BOY PROFİL"),
            &if empty { "–".into() } else { bars.to_string() },
            &if empty { String::new() } else { crate::tfmt!("{} grup", "{} groups", app.results.len()) },
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
<<<<<<< HEAD
            theme::ACCENT(),
=======
            theme::ACCENT,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
        stat_card(
            ui,
            crate::i18n::t("PARÇA"),
            &if empty { "–".into() } else { pieces.to_string() },
            crate::i18n::t("Kesilen parça sayısı"),
<<<<<<< HEAD
            theme::TEXT(),
=======
<<<<<<< HEAD
            theme::TEXT(),
=======
<<<<<<< HEAD
            theme::TEXT(),
=======
<<<<<<< HEAD
            theme::TEXT(),
=======
<<<<<<< HEAD
            theme::TEXT(),
=======
<<<<<<< HEAD
            theme::TEXT(),
=======
<<<<<<< HEAD
            theme::TEXT(),
=======
<<<<<<< HEAD
            theme::TEXT(),
=======
            theme::TEXT,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
        stat_card(
            ui,
            crate::i18n::t("ORTALAMA FIRE"),
            &if total_stock > 0.0 { format!("%{}", fmt_n1(waste_pct)) } else { "–".into() },
            &if total_stock > 0.0 { crate::tfmt!("{} mm fire", "{} mm waste", fmt_n(waste)) } else { String::new() },
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
            theme::AMBER,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
        stat_card(
            ui,
            crate::i18n::t("TOPLAM STOK"),
            &if total_stock > 0.0 { format!("{} mm", fmt_n(total_stock)) } else { "–".into() },
            "",
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
            theme::GREEN,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
    });
    ui.add_space(10.0);

    card(ui, |ui| {
        card_head(
            ui,
            crate::i18n::t("Yerleşim planı"),
            crate::i18n::t("Her çubuk bir stok boyudur; renkli dikdörtgenler parçaları, kırmızı aralık kerf payını gösterir."),
            |ui| {
                if btn(ui, crate::i18n::t("PNG olarak kaydet")).clicked() {
                    app.export_plan_png_dialog();
                }
                if btn(ui, crate::i18n::t("Panoya kopyala")).clicked() {
                    app.export_plan_clipboard();
                }
                ui.vertical(|ui| {
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Grup filtresi")).size(10.5).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Grup filtresi")).size(10.5).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Grup filtresi")).size(10.5).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Grup filtresi")).size(10.5).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Grup filtresi")).size(10.5).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Grup filtresi")).size(10.5).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Grup filtresi")).size(10.5).color(theme::FAINT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Grup filtresi")).size(10.5).color(theme::FAINT()));
=======
                    ui.label(RichText::new(crate::i18n::t("Grup filtresi")).size(10.5).color(theme::FAINT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    let mut sel = app.plan_filter;
                    let opts: Vec<String> = std::iter::once(crate::i18n::t("Tüm gruplar").to_string())
                        .chain(
                            app.results
                                .iter()
                                .map(|r| format!("{}  –  {} mm", r.profile_type, fmt_n(r.thickness))),
                        )
                        .collect();
                    let before = sel;
                    ComboBox::from_id_salt("plan_filter")
                        .width(220.0)
                        .selected_text(opts.get(sel).cloned().unwrap_or_default())
                        .show_ui(ui, |ui| {
                            for (i, o) in opts.iter().enumerate() {
                                ui.selectable_value(&mut sel, i, o);
                            }
                        });
                    if sel != before {
                        app.plan_filter = sel;
                    }
                });
            },
        );

        if empty {
            empty_state(
                ui,
                crate::i18n::t("Henüz hesaplama yapılmadı"),
                crate::i18n::t("Parçaları girip üstteki HESAPLA düğmesine basın (F5)"),
                160.0,
            );
            return;
        }

        // görüntülenecek gruplar (filtre uygulanmış) — lejant ve plan aynı listeyi kullanır
        let groups: Vec<&crate::models::GroupResult> =
            if app.plan_filter > 0 && app.plan_filter <= app.results.len() {
                vec![&app.results[app.plan_filter - 1]]
            } else {
                app.results.iter().collect()
            };

        // renk açıklaması — kaydırma alanının ÜSTÜNDE, hep görünür (eski sürümde
        // kaydırma alanının altında kaldığı için hiç görünmüyordu)
        let mut colors = crate::models::ColorMap::default();
        let mut names: Vec<String> = Vec::new();
        for grp in &groups {
            for b in &grp.bars {
                for pc in &b.pieces {
                    if !names.iter().any(|n| n.eq_ignore_ascii_case(&pc.name)) {
                        names.push(pc.name.clone());
                    }
                }
            }
        }
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Renk açıklaması:")).strong().size(11.0).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Renk açıklaması:")).strong().size(11.0).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Renk açıklaması:")).strong().size(11.0).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Renk açıklaması:")).strong().size(11.0).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Renk açıklaması:")).strong().size(11.0).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Renk açıklaması:")).strong().size(11.0).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Renk açıklaması:")).strong().size(11.0).color(theme::MUTED()));
=======
<<<<<<< HEAD
            ui.label(RichText::new(crate::i18n::t("Renk açıklaması:")).strong().size(11.0).color(theme::MUTED()));
=======
            ui.label(RichText::new(crate::i18n::t("Renk açıklaması:")).strong().size(11.0).color(theme::MUTED));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            for name in &names {
                let c = colors.get(name);
                legend_swatch(ui, name, Color32::from_rgb(c.0, c.1, c.2));
            }
            if !names.is_empty() {
                ui.separator();
            }
<<<<<<< HEAD
            legend_swatch(ui, crate::i18n::t("Kerf payı"), theme::KERF_RED);
=======
<<<<<<< HEAD
            legend_swatch(ui, crate::i18n::t("Kerf payı"), theme::KERF_RED);
=======
<<<<<<< HEAD
            legend_swatch(ui, crate::i18n::t("Kerf payı"), theme::KERF_RED);
=======
<<<<<<< HEAD
            legend_swatch(ui, crate::i18n::t("Kerf payı"), theme::KERF_RED);
=======
<<<<<<< HEAD
            legend_swatch(ui, crate::i18n::t("Kerf payı"), theme::KERF_RED);
=======
<<<<<<< HEAD
            legend_swatch(ui, crate::i18n::t("Kerf payı"), theme::KERF_RED);
=======
<<<<<<< HEAD
            legend_swatch(ui, crate::i18n::t("Kerf payı"), theme::KERF_RED);
=======
<<<<<<< HEAD
            legend_swatch(ui, crate::i18n::t("Kerf payı"), theme::KERF_RED());
=======
            legend_swatch(ui, crate::i18n::t("Kerf payı"), theme::KERF_RED);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            legend_swatch(ui, crate::i18n::t("Baş/son kırpma"), Color32::from_rgb(203, 213, 225));
        });
        ui.add_space(6.0);

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .id_salt("plan_scroll")
            .show(ui, |ui| {
                let avail = ui.available_width();
                let total_h = plan_height(ui, &groups, avail);
                let (rect, _) = ui.allocate_exact_size(Vec2::new(avail, total_h), Sense::hover());
                let painter = ui.painter_at(rect);
                let mut colors = crate::models::ColorMap::default();
                let mut y = rect.top() + 4.0;
                let w = avail - 12.0;
                let x = rect.left() + 6.0;
                for grp in &groups {
                    // grup başlığı
                    let hr = Rect::from_min_size(egui::Pos2::new(x, y), Vec2::new(w, 28.0));
<<<<<<< HEAD
                    painter.rect_filled(hr, CornerRadius::same(6), theme::TABLE_HEAD());
=======
<<<<<<< HEAD
                    painter.rect_filled(hr, CornerRadius::same(6), theme::TABLE_HEAD());
=======
<<<<<<< HEAD
                    painter.rect_filled(hr, CornerRadius::same(6), theme::TABLE_HEAD());
=======
<<<<<<< HEAD
                    painter.rect_filled(hr, CornerRadius::same(6), theme::TABLE_HEAD());
=======
<<<<<<< HEAD
                    painter.rect_filled(hr, CornerRadius::same(6), theme::TABLE_HEAD());
=======
<<<<<<< HEAD
                    painter.rect_filled(hr, CornerRadius::same(6), theme::TABLE_HEAD());
=======
<<<<<<< HEAD
                    painter.rect_filled(hr, CornerRadius::same(6), theme::TABLE_HEAD());
=======
<<<<<<< HEAD
                    painter.rect_filled(hr, CornerRadius::same(6), theme::TABLE_HEAD());
=======
                    painter.rect_filled(hr, CornerRadius::same(6), theme::TABLE_HEAD);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    painter.text(
                        egui::Pos2::new(x + 10.0, y + 14.0),
                        Align2::LEFT_CENTER,
                        &grp.title(),
                        FontId::proportional(12.0),
                        Color32::WHITE,
                    );
                    y += 36.0;

                    let max_len = grp.bars.iter().map(|b| b.stock_length).fold(1.0_f64, f64::max).max(1.0);
                    // ölçek cetveli
                    if max_len >= 2000.0 {
                        let sc = w / max_len as f32;
                        let mut m = 1000.0;
                        while m < max_len {
                            let tx = x + (m as f32 * sc);
                            painter.line_segment(
                                [egui::Pos2::new(tx, y + 6.0), egui::Pos2::new(tx, y + 12.0)],
<<<<<<< HEAD
                                Stroke::new(1.0, theme::BORDER_STRONG()),
=======
<<<<<<< HEAD
                                Stroke::new(1.0, theme::BORDER_STRONG()),
=======
<<<<<<< HEAD
                                Stroke::new(1.0, theme::BORDER_STRONG()),
=======
<<<<<<< HEAD
                                Stroke::new(1.0, theme::BORDER_STRONG()),
=======
<<<<<<< HEAD
                                Stroke::new(1.0, theme::BORDER_STRONG()),
=======
<<<<<<< HEAD
                                Stroke::new(1.0, theme::BORDER_STRONG()),
=======
<<<<<<< HEAD
                                Stroke::new(1.0, theme::BORDER_STRONG()),
=======
<<<<<<< HEAD
                                Stroke::new(1.0, theme::BORDER_STRONG()),
=======
                                Stroke::new(1.0, theme::BORDER_STRONG),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                            );
                            painter.text(
                                egui::Pos2::new(tx, y + 4.0),
                                Align2::CENTER_BOTTOM,
                                format!("{} m", m / 1000.0),
                                FontId::proportional(9.0),
<<<<<<< HEAD
                                theme::FAINT(),
=======
<<<<<<< HEAD
                                theme::FAINT(),
=======
<<<<<<< HEAD
                                theme::FAINT(),
=======
<<<<<<< HEAD
                                theme::FAINT(),
=======
<<<<<<< HEAD
                                theme::FAINT(),
=======
<<<<<<< HEAD
                                theme::FAINT(),
=======
<<<<<<< HEAD
                                theme::FAINT(),
=======
<<<<<<< HEAD
                                theme::FAINT(),
=======
                                theme::FAINT,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                            );
                            m += 1000.0;
                        }
                        painter.line_segment(
                            [egui::Pos2::new(x, y + 12.0), egui::Pos2::new(x + w, y + 12.0)],
<<<<<<< HEAD
                            Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
                            Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
                            Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
                            Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
                            Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
                            Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
                            Stroke::new(1.0, theme::BORDER()),
=======
<<<<<<< HEAD
                            Stroke::new(1.0, theme::BORDER()),
=======
                            Stroke::new(1.0, theme::BORDER),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        );
                        y += 16.0;
                    }

                    for row in grp.patterns() {
                        painter.text(
                            egui::Pos2::new(x, y + 9.0),
                            Align2::LEFT_CENTER,
                            &row.label(),
                            FontId::proportional(12.5),
<<<<<<< HEAD
                            theme::TEXT_2(),
=======
<<<<<<< HEAD
                            theme::TEXT_2(),
=======
<<<<<<< HEAD
                            theme::TEXT_2(),
=======
<<<<<<< HEAD
                            theme::TEXT_2(),
=======
<<<<<<< HEAD
                            theme::TEXT_2(),
=======
<<<<<<< HEAD
                            theme::TEXT_2(),
=======
<<<<<<< HEAD
                            theme::TEXT_2(),
=======
<<<<<<< HEAD
                            theme::TEXT_2(),
=======
                            theme::TEXT_2,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        );
                        y += 20.0;
                        draw_plan_bar(&painter, &row.bar, x, y, w, 42.0, max_len, &mut colors, ui);
                        y += 48.0;
                        let mut items = row.bar.summary_items();
                        items.push(crate::tfmt!("Kalan: {} mm", "Remaining: {} mm", fmt_n(row.bar.free())));
                        for ln in wrap_items_ui(ui, &items, "   •   ", 11.5, w) {
                            painter.text(
                                egui::Pos2::new(x, y + 8.0),
                                Align2::LEFT_CENTER,
                                &ln,
                                FontId::proportional(11.5),
<<<<<<< HEAD
                                theme::MUTED(),
=======
<<<<<<< HEAD
                                theme::MUTED(),
=======
<<<<<<< HEAD
                                theme::MUTED(),
=======
<<<<<<< HEAD
                                theme::MUTED(),
=======
<<<<<<< HEAD
                                theme::MUTED(),
=======
<<<<<<< HEAD
                                theme::MUTED(),
=======
<<<<<<< HEAD
                                theme::MUTED(),
=======
<<<<<<< HEAD
                                theme::MUTED(),
=======
                                theme::MUTED,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                            );
                            y += 16.0;
                        }
                        y += 10.0;
                    }

                    let parts: Vec<String> = grp
                        .part_summary()
                        .iter()
                        .map(|p| format!("{} {} mm × {}", p.name, fmt_n(p.length), p.qty))
                        .collect();
                    painter.text(
                        egui::Pos2::new(x, y + 9.0),
                        Align2::LEFT_CENTER,
                        crate::i18n::t("Parça dökümü:"),
                        FontId::proportional(12.0),
<<<<<<< HEAD
                        theme::FAINT(),
=======
<<<<<<< HEAD
                        theme::FAINT(),
=======
<<<<<<< HEAD
                        theme::FAINT(),
=======
<<<<<<< HEAD
                        theme::FAINT(),
=======
<<<<<<< HEAD
                        theme::FAINT(),
=======
<<<<<<< HEAD
                        theme::FAINT(),
=======
<<<<<<< HEAD
                        theme::FAINT(),
=======
<<<<<<< HEAD
                        theme::FAINT(),
=======
                        theme::FAINT,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    );
                    y += 17.0;
                    for ln in wrap_items_ui(ui, &parts, "   •   ", 12.5, w) {
                        painter.text(
                            egui::Pos2::new(x, y + 8.0),
                            Align2::LEFT_CENTER,
                            &ln,
                            FontId::proportional(12.5),
<<<<<<< HEAD
                            theme::TEXT(),
=======
<<<<<<< HEAD
                            theme::TEXT(),
=======
<<<<<<< HEAD
                            theme::TEXT(),
=======
<<<<<<< HEAD
                            theme::TEXT(),
=======
<<<<<<< HEAD
                            theme::TEXT(),
=======
<<<<<<< HEAD
                            theme::TEXT(),
=======
<<<<<<< HEAD
                            theme::TEXT(),
=======
<<<<<<< HEAD
                            theme::TEXT(),
=======
                            theme::TEXT,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        );
                        y += 17.0;
                    }
                    y += 4.0;
                    if !grp.rejected.is_empty() {
                        let rej: Vec<String> = grp
                            .rejected
                            .iter()
                            .map(|r| format!("{} {} mm", r.name, fmt_n(r.length)))
                            .collect();
                        painter.text(
                            egui::Pos2::new(x, y + 8.0),
                            Align2::LEFT_CENTER,
                            crate::i18n::t("SIĞMAYAN:"),
                            FontId::proportional(11.5),
<<<<<<< HEAD
                            theme::RED(),
=======
<<<<<<< HEAD
                            theme::RED(),
=======
<<<<<<< HEAD
                            theme::RED(),
=======
<<<<<<< HEAD
                            theme::RED(),
=======
<<<<<<< HEAD
                            theme::RED(),
=======
<<<<<<< HEAD
                            theme::RED(),
=======
<<<<<<< HEAD
                            theme::RED(),
=======
<<<<<<< HEAD
                            theme::RED(),
=======
                            theme::RED,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        );
                        y += 17.0;
                        for ln in wrap_items_ui(ui, &rej, ", ", 12.5, w) {
                            painter.text(
                                egui::Pos2::new(x, y + 8.0),
                                Align2::LEFT_CENTER,
                                &ln,
                                FontId::proportional(12.5),
<<<<<<< HEAD
                                theme::FIREBRICK(),
=======
<<<<<<< HEAD
                                theme::FIREBRICK(),
=======
<<<<<<< HEAD
                                theme::FIREBRICK(),
=======
<<<<<<< HEAD
                                theme::FIREBRICK(),
=======
<<<<<<< HEAD
                                theme::FIREBRICK(),
=======
<<<<<<< HEAD
                                theme::FIREBRICK(),
=======
<<<<<<< HEAD
                                theme::FIREBRICK(),
=======
<<<<<<< HEAD
                                theme::FIREBRICK(),
=======
                                theme::FIREBRICK,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                            );
                            y += 17.0;
                        }
                        y += 4.0;
                    }
                    y += 20.0;
                }
            });
    });
}

fn tw(ui: &egui::Ui, s: impl Into<String>, size: f32) -> f32 {
    let s = s.into();
    ui.painter()
        .layout_no_wrap(s.to_string(), FontId::proportional(size), Color32::WHITE)
        .rect
        .width()
}

/// Lejant öğesi: küçük kenarlıklı renk karesi + etiket (plan parçalarıyla aynı görünüm).
fn legend_swatch(ui: &mut egui::Ui, label: impl Into<String>, c: Color32) {
    let label = label.into();
    let font = FontId::proportional(11.5);
    let tw = ui
        .painter()
<<<<<<< HEAD
        .layout_no_wrap(label.to_string(), font.clone(), theme::TEXT_2())
=======
<<<<<<< HEAD
        .layout_no_wrap(label.to_string(), font.clone(), theme::TEXT_2())
=======
<<<<<<< HEAD
        .layout_no_wrap(label.to_string(), font.clone(), theme::TEXT_2())
=======
<<<<<<< HEAD
        .layout_no_wrap(label.to_string(), font.clone(), theme::TEXT_2())
=======
<<<<<<< HEAD
        .layout_no_wrap(label.to_string(), font.clone(), theme::TEXT_2())
=======
<<<<<<< HEAD
        .layout_no_wrap(label.to_string(), font.clone(), theme::TEXT_2())
=======
<<<<<<< HEAD
        .layout_no_wrap(label.to_string(), font.clone(), theme::TEXT_2())
=======
<<<<<<< HEAD
        .layout_no_wrap(label.to_string(), font.clone(), theme::TEXT_2())
=======
        .layout_no_wrap(label.to_string(), font.clone(), theme::TEXT_2)
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        .rect
        .width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(tw + 28.0, 20.0), Sense::hover());
    let p = ui.painter_at(rect);
    let sw = Rect::from_min_size(
        egui::Pos2::new(rect.left() + 4.0, rect.center().y - 6.0),
        Vec2::splat(12.0),
    );
    p.rect_filled(sw, CornerRadius::same(3), c);
    p.rect_stroke(
        sw,
        CornerRadius::same(3),
        Stroke::new(1.0, theme::PLAN_PIECE_EDGE),
        egui::StrokeKind::Inside,
    );
    p.text(
        egui::Pos2::new(rect.left() + 24.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
<<<<<<< HEAD
        theme::TEXT_2(),
=======
<<<<<<< HEAD
        theme::TEXT_2(),
=======
<<<<<<< HEAD
        theme::TEXT_2(),
=======
<<<<<<< HEAD
        theme::TEXT_2(),
=======
<<<<<<< HEAD
        theme::TEXT_2(),
=======
<<<<<<< HEAD
        theme::TEXT_2(),
=======
<<<<<<< HEAD
        theme::TEXT_2(),
=======
<<<<<<< HEAD
        theme::TEXT_2(),
=======
        theme::TEXT_2,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    );
}

fn wrap_items_ui(ui: &egui::Ui, items: &[String], sep: &str, size: f32, width: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for it in items {
        let trial = if cur.is_empty() { it.clone() } else { format!("{cur}{sep}{it}") };
        if !cur.is_empty() && tw(ui, &trial, size) > width {
            lines.push(cur);
            cur = it.clone();
        } else {
            cur = trial;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn plan_height(ui: &egui::Ui, groups: &[&crate::models::GroupResult], avail: f32) -> f32 {
    let w = avail - 12.0;
    let mut y = 4.0_f32;
    for grp in groups {
        y += 36.0;
        let max_len = grp.bars.iter().map(|b| b.stock_length).fold(1.0_f64, f64::max).max(1.0);
        if max_len >= 2000.0 {
            y += 16.0;
        }
        for row in grp.patterns() {
            y += 20.0 + 48.0;
            let mut items = row.bar.summary_items();
            items.push(crate::tfmt!("Kalan: {} mm", "Remaining: {} mm", fmt_n(row.bar.free())));
            let lines = wrap_items_ui(ui, &items, "   •   ", 11.5, w);
            y += lines.len() as f32 * 16.0 + 10.0;
        }
        let parts: Vec<String> = grp
            .part_summary()
            .iter()
            .map(|p| format!("{} {} mm × {}", p.name, fmt_n(p.length), p.qty))
            .collect();
        y += 17.0;
        y += wrap_items_ui(ui, &parts, "   •   ", 12.5, w).len() as f32 * 17.0 + 4.0;
        if !grp.rejected.is_empty() {
            let rej: Vec<String> = grp
                .rejected
                .iter()
                .map(|r| format!("{} {} mm", r.name, fmt_n(r.length)))
                .collect();
            y += 17.0;
            y += wrap_items_ui(ui, &rej, ", ", 12.5, w).len() as f32 * 17.0 + 4.0;
        }
        y += 20.0;
    }
    y
}

#[allow(clippy::too_many_arguments)]
fn draw_plan_bar(
    p: &egui::Painter,
    bar: &crate::models::Bar,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    max_len: f64,
    colors: &mut crate::models::ColorMap,
    ui: &egui::Ui,
) {
    let sc = w / max_len as f32;
    let w = (bar.stock_length as f32 * sc).max(1.0);
    let bg = Color32::WHITE;
    p.rect_filled(Rect::from_min_size(egui::Pos2::new(x, y), Vec2::new(w, h)), 3.0, bg);
    if bar.trim_start > 0.0 {
        let r = Rect::from_min_size(egui::Pos2::new(x, y), Vec2::new(bar.trim_start as f32 * sc, h));
        p.rect_filled(r, 0.0, Color32::from_rgb(203, 213, 225));
        hatch(p, r);
    }
    if bar.trim_end > 0.0 {
        let r = Rect::from_min_size(
            egui::Pos2::new(x + w - bar.trim_end as f32 * sc, y),
            Vec2::new(bar.trim_end as f32 * sc, h),
        );
        p.rect_filled(r, 0.0, Color32::from_rgb(203, 213, 225));
        hatch(p, r);
    }
    let mut pos = bar.trim_start;
    let n = bar.pieces.len();
    for (i, piece) in bar.pieces.iter().enumerate() {
        let px = x + pos as f32 * sc;
        let pw = (piece.length as f32 * sc).max(0.5);
        let cc = colors.get(&piece.name);
        let piece_col = Color32::from_rgb(cc.0, cc.1, cc.2);
        let pr = Rect::from_min_size(egui::Pos2::new(px, y), Vec2::new(pw, h));
        p.rect_filled(pr, 0.0, piece_col);
        // C# Pens.Black karşılığı: parça kenarlığı koyu — bitişik aynı renkli parçalar
        // birbirinin içine girmiş gibi görünmez, her parça net ayrılır.
        p.rect_stroke(
            pr,
            0.0,
            Stroke::new(1.0, theme::PLAN_PIECE_EDGE),
            egui::StrokeKind::Inside,
        );
        let full = format!("{}\n{}", piece.name, fmt_n(piece.length));
        let len_only = fmt_n(piece.length);
        let cx = px + pw / 2.0;
        let cy = y + h / 2.0;
        if tw(ui, &full, 9.5) <= pw - 4.0 {
            p.text(
                egui::Pos2::new(cx, cy - 6.0),
                Align2::CENTER_CENTER,
                &piece.name,
                FontId::proportional(9.5),
                Color32::BLACK,
            );
            p.text(
                egui::Pos2::new(cx, cy + 6.0),
                Align2::CENTER_CENTER,
                &len_only,
                FontId::proportional(9.5),
                Color32::BLACK,
            );
        } else if tw(ui, &len_only, 9.5) <= pw - 4.0 {
            p.text(egui::Pos2::new(cx, cy), Align2::CENTER_CENTER, &len_only, FontId::proportional(9.5), Color32::BLACK);
        }
        pos += piece.length;
        if i < n - 1 {
            let kw = (bar.kerf as f32 * sc).max(1.0);
            p.rect_filled(
                Rect::from_min_size(egui::Pos2::new(x + pos as f32 * sc, y), Vec2::new(kw, h)),
                0.0,
<<<<<<< HEAD
                theme::KERF_RED,
=======
<<<<<<< HEAD
                theme::KERF_RED,
=======
<<<<<<< HEAD
                theme::KERF_RED,
=======
<<<<<<< HEAD
                theme::KERF_RED,
=======
<<<<<<< HEAD
                theme::KERF_RED,
=======
<<<<<<< HEAD
                theme::KERF_RED,
=======
<<<<<<< HEAD
                theme::KERF_RED,
=======
<<<<<<< HEAD
                theme::KERF_RED(),
=======
                theme::KERF_RED,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            );
            pos += bar.kerf;
        }
    }
    let fx = x + pos as f32 * sc;
    let fw = x + w - bar.trim_end as f32 * sc - fx;
    if fw > 1.0 {
        let fr = Rect::from_min_size(egui::Pos2::new(fx, y), Vec2::new(fw, h));
        p.rect_filled(fr, 0.0, Color32::from_rgb(226, 232, 240));
<<<<<<< HEAD
        p.rect_stroke(fr, 0.0, Stroke::new(1.0, theme::FAINT()), egui::StrokeKind::Inside);
=======
<<<<<<< HEAD
        p.rect_stroke(fr, 0.0, Stroke::new(1.0, theme::FAINT()), egui::StrokeKind::Inside);
=======
<<<<<<< HEAD
        p.rect_stroke(fr, 0.0, Stroke::new(1.0, theme::FAINT()), egui::StrokeKind::Inside);
=======
<<<<<<< HEAD
        p.rect_stroke(fr, 0.0, Stroke::new(1.0, theme::FAINT()), egui::StrokeKind::Inside);
=======
<<<<<<< HEAD
        p.rect_stroke(fr, 0.0, Stroke::new(1.0, theme::FAINT()), egui::StrokeKind::Inside);
=======
<<<<<<< HEAD
        p.rect_stroke(fr, 0.0, Stroke::new(1.0, theme::FAINT()), egui::StrokeKind::Inside);
=======
<<<<<<< HEAD
        p.rect_stroke(fr, 0.0, Stroke::new(1.0, theme::FAINT()), egui::StrokeKind::Inside);
=======
<<<<<<< HEAD
        p.rect_stroke(fr, 0.0, Stroke::new(1.0, theme::FAINT()), egui::StrokeKind::Inside);
=======
        p.rect_stroke(fr, 0.0, Stroke::new(1.0, theme::FAINT), egui::StrokeKind::Inside);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        let t = crate::tfmt!("Kalan {}", "Remaining {}", fmt_n(bar.free()));
        if tw(ui, &t, 9.5) <= fw - 4.0 {
            p.text(
                egui::Pos2::new(fx + fw / 2.0, y + h / 2.0),
                Align2::CENTER_CENTER,
                &t,
                FontId::proportional(9.5),
<<<<<<< HEAD
                theme::MUTED(),
=======
<<<<<<< HEAD
                theme::MUTED(),
=======
<<<<<<< HEAD
                theme::MUTED(),
=======
<<<<<<< HEAD
                theme::MUTED(),
=======
<<<<<<< HEAD
                theme::MUTED(),
=======
<<<<<<< HEAD
                theme::MUTED(),
=======
<<<<<<< HEAD
                theme::MUTED(),
=======
<<<<<<< HEAD
                theme::MUTED(),
=======
                theme::MUTED,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            );
        }
    }
    p.rect_stroke(
        Rect::from_min_size(egui::Pos2::new(x, y), Vec2::new(w, h)),
        3.0,
        Stroke::new(1.0, theme::PLAN_BAR_EDGE),
        egui::StrokeKind::Inside,
    );
}

/// Kırpma bölgeleri için çapraz tarama deseni.
fn hatch(p: &egui::Painter, r: Rect) {
    if r.width() < 3.0 {
        return;
    }
    let st = Stroke::new(1.0, Color32::from_rgb(148, 163, 184));
    let mut d = 0.0;
    while d < r.height() + r.width() {
        let x0 = r.left() + d;
        if x0 > r.right() {
            break;
        }
        let top = egui::Pos2::new(x0.min(r.right()), r.top());
        let bot = egui::Pos2::new((x0 - r.height()).max(r.left()), r.bottom());
        p.line_segment([top, bot], st);
        d += 7.0;
    }
}

// ============================================================================
// sayfa: Özet
// ============================================================================

fn summary_page(ui: &mut egui::Ui, app: &mut App) {
    let empty = app.results.is_empty();
    let bars: usize = app.results.iter().map(|r| r.bar_count()).sum();
    let pieces: usize = app.results.iter().map(|r| r.piece_count()).sum();
    let total_stock: f64 = app.results.iter().map(|r| r.total_stock()).sum();
    let waste: f64 = app.results.iter().map(|r| r.waste_length()).sum();
    let waste_pct = if total_stock > 0.0 { waste / total_stock * 100.0 } else { 0.0 };
    let mat_cost: f64 = app.results.iter().map(|r| r.stock_cost()).sum();
    let waste_cost: f64 = app.results.iter().map(|r| r.waste_cost()).sum();

    ui.horizontal(|ui| {
<<<<<<< HEAD
        stat_card(ui, crate::i18n::t("BOY PROFİL"), &if empty { "–".into() } else { bars.to_string() }, "", theme::ACCENT());
        stat_card(ui, crate::i18n::t("PARÇA"), &if empty { "–".into() } else { pieces.to_string() }, "", theme::TEXT());
=======
<<<<<<< HEAD
        stat_card(ui, crate::i18n::t("BOY PROFİL"), &if empty { "–".into() } else { bars.to_string() }, "", theme::ACCENT());
        stat_card(ui, crate::i18n::t("PARÇA"), &if empty { "–".into() } else { pieces.to_string() }, "", theme::TEXT());
=======
<<<<<<< HEAD
        stat_card(ui, crate::i18n::t("BOY PROFİL"), &if empty { "–".into() } else { bars.to_string() }, "", theme::ACCENT());
        stat_card(ui, crate::i18n::t("PARÇA"), &if empty { "–".into() } else { pieces.to_string() }, "", theme::TEXT());
=======
<<<<<<< HEAD
        stat_card(ui, crate::i18n::t("BOY PROFİL"), &if empty { "–".into() } else { bars.to_string() }, "", theme::ACCENT());
        stat_card(ui, crate::i18n::t("PARÇA"), &if empty { "–".into() } else { pieces.to_string() }, "", theme::TEXT());
=======
<<<<<<< HEAD
        stat_card(ui, crate::i18n::t("BOY PROFİL"), &if empty { "–".into() } else { bars.to_string() }, "", theme::ACCENT());
        stat_card(ui, crate::i18n::t("PARÇA"), &if empty { "–".into() } else { pieces.to_string() }, "", theme::TEXT());
=======
<<<<<<< HEAD
        stat_card(ui, crate::i18n::t("BOY PROFİL"), &if empty { "–".into() } else { bars.to_string() }, "", theme::ACCENT());
        stat_card(ui, crate::i18n::t("PARÇA"), &if empty { "–".into() } else { pieces.to_string() }, "", theme::TEXT());
=======
<<<<<<< HEAD
        stat_card(ui, crate::i18n::t("BOY PROFİL"), &if empty { "–".into() } else { bars.to_string() }, "", theme::ACCENT());
        stat_card(ui, crate::i18n::t("PARÇA"), &if empty { "–".into() } else { pieces.to_string() }, "", theme::TEXT());
=======
<<<<<<< HEAD
        stat_card(ui, crate::i18n::t("BOY PROFİL"), &if empty { "–".into() } else { bars.to_string() }, "", theme::ACCENT());
        stat_card(ui, crate::i18n::t("PARÇA"), &if empty { "–".into() } else { pieces.to_string() }, "", theme::TEXT());
=======
        stat_card(ui, crate::i18n::t("BOY PROFİL"), &if empty { "–".into() } else { bars.to_string() }, "", theme::ACCENT);
        stat_card(ui, crate::i18n::t("PARÇA"), &if empty { "–".into() } else { pieces.to_string() }, "", theme::TEXT);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        stat_card(
            ui,
            crate::i18n::t("ORTALAMA FIRE"),
            &if total_stock > 0.0 { format!("%{}", fmt_n1(waste_pct)) } else { "–".into() },
            "",
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
<<<<<<< HEAD
            theme::AMBER(),
=======
            theme::AMBER,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
        stat_card(
            ui,
            crate::i18n::t("MALZEME MALİYETİ"),
            &if mat_cost > 0.0 { fmt_n2(mat_cost) } else { "–".into() },
            &if waste_cost > 0.0 { crate::tfmt!("fire: {}", "waste: {}", fmt_n2(waste_cost)) } else { String::new() },
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
<<<<<<< HEAD
            theme::GREEN(),
=======
            theme::GREEN,
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
    });
    ui.add_space(10.0);

    card(ui, |ui| {
        card_head(ui, crate::i18n::t("Grup özeti"), crate::i18n::t("Her satır bir profil cinsi + kalınlık grubudur."), |_ui| {});
        if empty {
            empty_state(ui, crate::i18n::t("Henüz hesaplama yapılmadı"), crate::i18n::t("Parçaları girip HESAPLA'ya basın (F5)"), 160.0);
            return;
        }
        ScrollArea::both()
            .auto_shrink([false, false])
            .id_salt("summary_scroll")
            .show(ui, |ui| {
                let avail = ui.available_width().max(1150.0);
                let cols = [
                    Col::flex(crate::i18n::t("CİNS"), 104.0, Align2::LEFT_CENTER),
                    Col::new(crate::i18n::t("KALINLIK (mm)"), 82.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("STOK BOYU (mm)"), 100.0, Align2::LEFT_CENTER),
                    Col::new(crate::i18n::t("BOY PROFİL"), 72.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("PARÇA"), 62.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("PARÇA TOPLAMI (mm)"), 124.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("FIRE (mm)"), 92.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("FIRE %"), 62.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("STOK KG"), 76.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("MALZEME MALİYETİ"), 108.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("FIRE MALİYETİ"), 96.0, Align2::RIGHT_CENTER),
                    Col::new(crate::i18n::t("SIĞMAYAN"), 68.0, Align2::RIGHT_CENTER),
                ];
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
                let widths = table_header(ui, "summary", &cols, avail);
                for (i, r) in app.results.iter().enumerate() {
                    let pct = r.waste_percent();
                    let pct_col = if pct < 5.0 {
                        theme::GREEN()
                    } else if pct < 15.0 {
                        theme::AMBER()
                    } else {
                        theme::RED()
                    };
                    let rej_col = if r.rejected.is_empty() { theme::TEXT_2() } else { theme::RED() };
                    table_row(ui, &widths, i, false, false, None, |ui, cells| {
                        cell_text(ui, cells[0], &r.profile_type, Align2::LEFT_CENTER, theme::TEXT(), 12.5, true);
                        cell_text(ui, cells[1], &fmt_n(r.thickness), Align2::RIGHT_CENTER, theme::TEXT_2(), 12.0, false);
                        cell_text(ui, cells[2], &r.stock_length_text(), Align2::LEFT_CENTER, theme::TEXT_2(), 12.0, false);
                        cell_text(ui, cells[3], &r.bar_count().to_string(), Align2::RIGHT_CENTER, theme::TEXT(), 12.0, true);
                        cell_text(ui, cells[4], &r.piece_count().to_string(), Align2::RIGHT_CENTER, theme::TEXT_2(), 12.0, false);
                        cell_text(ui, cells[5], &fmt_n1(r.parts_length()), Align2::RIGHT_CENTER, theme::TEXT_2(), 12.0, false);
                        cell_text(ui, cells[6], &fmt_n1(r.waste_length()), Align2::RIGHT_CENTER, theme::TEXT_2(), 12.0, false);
                        cell_text(ui, cells[7], &format!("%{}", fmt_n2(pct)), Align2::RIGHT_CENTER, pct_col, 12.0, true);
                        cell_text(ui, cells[8], &fmt_n2(r.stock_kg()), Align2::RIGHT_CENTER, theme::TEXT_2(), 12.0, false);
                        cell_text(ui, cells[9], &fmt_n2(r.stock_cost()), Align2::RIGHT_CENTER, theme::TEXT_2(), 12.0, false);
                        cell_text(ui, cells[10], &fmt_n2(r.waste_cost()), Align2::RIGHT_CENTER, theme::TEXT_2(), 12.0, false);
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
                let widths = table_header(ui, &cols, avail);
                for (i, r) in app.results.iter().enumerate() {
                    let pct = r.waste_percent();
                    let pct_col = if pct < 5.0 {
                        theme::GREEN
                    } else if pct < 15.0 {
                        theme::AMBER
                    } else {
                        theme::RED
                    };
                    let rej_col = if r.rejected.is_empty() { theme::TEXT_2 } else { theme::RED };
                    table_row(ui, &widths, i, false, false, None, |ui, cells| {
                        cell_text(ui, cells[0], &r.profile_type, Align2::LEFT_CENTER, theme::TEXT, 12.5, true);
                        cell_text(ui, cells[1], &fmt_n(r.thickness), Align2::RIGHT_CENTER, theme::TEXT_2, 12.0, false);
                        cell_text(ui, cells[2], &r.stock_length_text(), Align2::LEFT_CENTER, theme::TEXT_2, 12.0, false);
                        cell_text(ui, cells[3], &r.bar_count().to_string(), Align2::RIGHT_CENTER, theme::TEXT, 12.0, true);
                        cell_text(ui, cells[4], &r.piece_count().to_string(), Align2::RIGHT_CENTER, theme::TEXT_2, 12.0, false);
                        cell_text(ui, cells[5], &fmt_n1(r.parts_length()), Align2::RIGHT_CENTER, theme::TEXT_2, 12.0, false);
                        cell_text(ui, cells[6], &fmt_n1(r.waste_length()), Align2::RIGHT_CENTER, theme::TEXT_2, 12.0, false);
                        cell_text(ui, cells[7], &format!("%{}", fmt_n2(pct)), Align2::RIGHT_CENTER, pct_col, 12.0, true);
                        cell_text(ui, cells[8], &fmt_n2(r.stock_kg()), Align2::RIGHT_CENTER, theme::TEXT_2, 12.0, false);
                        cell_text(ui, cells[9], &fmt_n2(r.stock_cost()), Align2::RIGHT_CENTER, theme::TEXT_2, 12.0, false);
                        cell_text(ui, cells[10], &fmt_n2(r.waste_cost()), Align2::RIGHT_CENTER, theme::TEXT_2, 12.0, false);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        cell_text(ui, cells[11], &r.rejected.len().to_string(), Align2::RIGHT_CENTER, rej_col, 12.0, true);
                    });
                }
                // TOPLAM satırı
                let tot_parts: usize = app.results.iter().map(|r| r.piece_count()).sum();
                let tot_parts_len: f64 = app.results.iter().map(|r| r.parts_length()).sum();
                let tot_kg: f64 = app.results.iter().map(|r| r.stock_kg()).sum();
                let tot_rej: usize = app.results.iter().map(|r| r.rejected.len()).sum();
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
                table_row(ui, &widths, 0, false, false, Some(theme::ACCENT_SOFT()), |ui, cells| {
                    cell_text(ui, cells[0], "TOPLAM", Align2::LEFT_CENTER, theme::ACCENT_DARK(), 12.0, true);
                    cell_text(ui, cells[4], &tot_parts.to_string(), Align2::RIGHT_CENTER, theme::ACCENT_DARK(), 12.0, true);
                    cell_text(ui, cells[5], &fmt_n1(tot_parts_len), Align2::RIGHT_CENTER, theme::ACCENT_DARK(), 12.0, true);
                    cell_text(ui, cells[6], &fmt_n1(waste), Align2::RIGHT_CENTER, theme::ACCENT_DARK(), 12.0, true);
                    cell_text(ui, cells[8], &fmt_n2(tot_kg), Align2::RIGHT_CENTER, theme::ACCENT_DARK(), 12.0, true);
                    cell_text(ui, cells[9], &fmt_n2(mat_cost), Align2::RIGHT_CENTER, theme::ACCENT_DARK(), 12.0, true);
                    cell_text(ui, cells[10], &fmt_n2(waste_cost), Align2::RIGHT_CENTER, theme::ACCENT_DARK(), 12.0, true);
                    cell_text(ui, cells[11], &tot_rej.to_string(), Align2::RIGHT_CENTER, theme::ACCENT_DARK(), 12.0, true);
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
                table_row(ui, &widths, 0, false, false, Some(theme::ACCENT_SOFT), |ui, cells| {
                    cell_text(ui, cells[0], "TOPLAM", Align2::LEFT_CENTER, theme::ACCENT_DARK, 12.0, true);
                    cell_text(ui, cells[4], &tot_parts.to_string(), Align2::RIGHT_CENTER, theme::ACCENT_DARK, 12.0, true);
                    cell_text(ui, cells[5], &fmt_n1(tot_parts_len), Align2::RIGHT_CENTER, theme::ACCENT_DARK, 12.0, true);
                    cell_text(ui, cells[6], &fmt_n1(waste), Align2::RIGHT_CENTER, theme::ACCENT_DARK, 12.0, true);
                    cell_text(ui, cells[8], &fmt_n2(tot_kg), Align2::RIGHT_CENTER, theme::ACCENT_DARK, 12.0, true);
                    cell_text(ui, cells[9], &fmt_n2(mat_cost), Align2::RIGHT_CENTER, theme::ACCENT_DARK, 12.0, true);
                    cell_text(ui, cells[10], &fmt_n2(waste_cost), Align2::RIGHT_CENTER, theme::ACCENT_DARK, 12.0, true);
                    cell_text(ui, cells[11], &tot_rej.to_string(), Align2::RIGHT_CENTER, theme::ACCENT_DARK, 12.0, true);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                });
            });
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                "Fire: açılan yeni stoktaki kullanılmayan kısım. Maliyet sütunları, eski proje \
                 dosyasındaki kg/m ve Fiyat/m değerleri doluysa hesaplanır.",
            )
            .size(11.0)
<<<<<<< HEAD
            .color(theme::FAINT()),
=======
<<<<<<< HEAD
            .color(theme::FAINT()),
=======
<<<<<<< HEAD
            .color(theme::FAINT()),
=======
<<<<<<< HEAD
            .color(theme::FAINT()),
=======
<<<<<<< HEAD
            .color(theme::FAINT()),
=======
<<<<<<< HEAD
            .color(theme::FAINT()),
=======
<<<<<<< HEAD
            .color(theme::FAINT()),
=======
<<<<<<< HEAD
            .color(theme::FAINT()),
=======
            .color(theme::FAINT),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
    });
}

// ============================================================================
// sayfa: Teklif
// ============================================================================

fn supplier_opts() -> [String; 2] {
    [crate::i18n::t("Malzemeyi firmamız temin eder"), crate::i18n::t("Malzemeyi müşteri temin eder (yalnızca kesim)")]
}
fn basis_opts() -> [String; 2] {
    [crate::i18n::t("Kullanılan stok boyu (fire dahil)"), crate::i18n::t("Yalnızca parça boyu (fire hariç)")]
}
fn method_opts() -> [String; 3] {
    [crate::i18n::t("Testere kesim"), crate::i18n::t("Lazer kesim"), crate::i18n::t("Testere + Lazer kesim")]
}
fn cutmode_opts() -> [String; 3] {
    [crate::i18n::t("Kesim (parça) başına"), crate::i18n::t("Metre başına (parça boyu)"), crate::i18n::t("Boy Profil başına")]
}
fn currency_opts() -> [String; 3] {
    ["TL".into(), "USD".into(), "EUR".into()]
}
fn vat_presets() -> [String; 4] {
    ["0".into(), "1".into(), "10".into(), "20".into()]
}
fn wh_presets() -> [String; 7] {
    [crate::i18n::t("Yok"), "2/10".into(), "3/10".into(), "4/10".into(), "5/10".into(), "7/10".into(), "9/10".into()]
}
fn pricemode_opts() -> [String; 3] {
    [
        crate::i18n::t("Birim fiyatlarla otomatik hesaplanır"),
        crate::i18n::t("Elle girilen tutar (KDV hariç)"),
        crate::i18n::t("Elle girilen tutar (KDV dahil)"),
    ]
}
fn round_mode_opts() -> [String; 3] {
    [crate::i18n::t("Yukarı (tavan)"), crate::i18n::t("En yakın"), crate::i18n::t("Aşağı (taban)")]
}
fn round_dir_words() -> [String; 3] {
    [crate::i18n::t("yukarı"), crate::i18n::t("en yakın"), crate::i18n::t("aşağı")]
}
fn round_to_presets() -> [String; 9] {
    ["0".into(), "1".into(), "5".into(), "10".into(), "25".into(), "50".into(), "100".into(), "500".into(), "1000".into()]
}

/// Parçalardan profil cinsi + kalınlık gruplarını (sıralı, tekil) döner.
fn part_groups(app: &App) -> Vec<(String, f64)> {
    let mut groups: Vec<(String, f64)> = Vec::new();
    for p in app.parts.iter().filter(|p| p.is_valid()) {
        let t = p.profile_type.trim().to_string();
        if t.is_empty() {
            continue;
        }
        if !groups
            .iter()
            .any(|(pt, th)| pt.eq_ignore_ascii_case(&t) && (*th - p.thickness).abs() < 1.0e-9)
        {
            groups.push((t, p.thickness));
        }
    }
    groups.sort_by(|a, b| {
        crate::fmt::cmp_ignore_case(&a.0, &b.0)
            .then(a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    });
    groups
}

/// Tabloda gösterilen fiyat/m: önce Teklif sayfası girişi, yoksa eski proje
/// dosyasındaki stok satırından gelen fiyat.
fn shown_material_price(app: &App, ptype: &str, th: f64) -> f64 {
    if let Some(v) = app.quote.material_price_for(ptype, th) {
        return v;
    }
    let key = ptype.trim().to_lowercase();
    app.stocks
        .iter()
        .find(|s| s.profile_type.trim().to_lowercase() == key && (s.thickness - th).abs() < 1.0e-9)
        .map(|s| s.price_per_meter)
        .unwrap_or(0.0)
}

/// Fiyat/m girişini teklifin malzeme fiyat listesine yazar (satır yoksa ekler).
fn set_material_price(app: &mut App, ptype: &str, th: f64, price: f64) {
    let key = ptype.trim().to_lowercase();
    if let Some(m) = app
        .quote
        .material_prices
        .iter_mut()
        .find(|m| m.profile_type.trim().to_lowercase() == key && (m.thickness - th).abs() < 1.0e-9)
    {
        m.price_per_meter = price;
        return;
    }
    app.quote.material_prices.push(crate::quote::MaterialPrice {
        profile_type: ptype.trim().to_string(),
        thickness: th,
        price_per_meter: price,
    });
}

/// Teklif sayfası: malzeme fiyatları tablosu (profil grubu başına fiyat/m).
/// "Stok Boyları" sayfası kaldırıldığından malzeme fiyatı buradan girilir.
fn material_price_editor(ui: &mut egui::Ui, app: &mut App) {
    ui.label(
        RichText::new(crate::i18n::t("MALZEME FİYATLARI"))
            .strong()
            .size(12.5)
<<<<<<< HEAD
            .color(theme::ACCENT_DARK()),
=======
<<<<<<< HEAD
            .color(theme::ACCENT_DARK()),
=======
<<<<<<< HEAD
            .color(theme::ACCENT_DARK()),
=======
<<<<<<< HEAD
            .color(theme::ACCENT_DARK()),
=======
<<<<<<< HEAD
            .color(theme::ACCENT_DARK()),
=======
<<<<<<< HEAD
            .color(theme::ACCENT_DARK()),
=======
<<<<<<< HEAD
            .color(theme::ACCENT_DARK()),
=======
<<<<<<< HEAD
            .color(theme::ACCENT_DARK()),
=======
            .color(theme::ACCENT_DARK),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    );
    ui.label(
        RichText::new(crate::i18n::t(
            "Fiyat/m teklifin para birimindedir; girilmezse eski proje dosyasındaki stok fiyatı kullanılır.",
        ))
        .size(10.5)
<<<<<<< HEAD
        .color(theme::FAINT()),
=======
<<<<<<< HEAD
        .color(theme::FAINT()),
=======
<<<<<<< HEAD
        .color(theme::FAINT()),
=======
<<<<<<< HEAD
        .color(theme::FAINT()),
=======
<<<<<<< HEAD
        .color(theme::FAINT()),
=======
<<<<<<< HEAD
        .color(theme::FAINT()),
=======
<<<<<<< HEAD
        .color(theme::FAINT()),
=======
<<<<<<< HEAD
        .color(theme::FAINT()),
=======
        .color(theme::FAINT),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    );
    ui.add_space(2.0);
    let groups = part_groups(app);
    if groups.is_empty() {
        ui.label(
            RichText::new(crate::i18n::t("Parça girince profil grupları burada listelenir."))
                .size(11.0)
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                .color(theme::MUTED()),
=======
                .color(theme::MUTED),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        );
        return;
    }
    ui.horizontal(|ui| {
        for (cap, w) in [
            (crate::i18n::t("PROFİL"), 150.0),
            (crate::i18n::t("KALINLIK"), 74.0),
            (crate::i18n::t("FİYAT/M"), 104.0),
        ] {
            ui.add_sized(
                [w, 12.0],
<<<<<<< HEAD
                Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
                Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT)),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            );
        }
    });
    for (ptype, th) in &groups {
        ui.horizontal(|ui| {
            ui.add_sized(
                [150.0, 24.0],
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
                Label::new(RichText::new(ptype.clone()).size(12.5).color(theme::TEXT())),
            );
            ui.add_sized(
                [74.0, 24.0],
                Label::new(RichText::new(fmt_n(*th)).size(12.0).color(theme::TEXT_2())),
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
                Label::new(RichText::new(ptype.clone()).size(12.5).color(theme::TEXT)),
            );
            ui.add_sized(
                [74.0, 24.0],
                Label::new(RichText::new(fmt_n(*th)).size(12.0).color(theme::TEXT_2)),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            );
            let mut v = shown_material_price(app, ptype, *th);
            let r = drag(ui, &mut v, 0.0, 1.0e9, 1.0, 104.0);
            if r.changed() {
                set_material_price(app, ptype, *th, v);
                app.mark_dirty();
            }
        });
        ui.add_space(2.0);
    }
}

/// Ayar bölümü: açık gri kutu + mavi başlık.
fn q_section<R>(ui: &mut egui::Ui, title: impl Into<String>, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    Frame::new()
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
        .fill(theme::PAGE())
        .corner_radius(8.0)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.label(RichText::new(title).strong().size(12.5).color(theme::ACCENT_DARK()));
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
        .fill(theme::PAGE)
        .corner_radius(8.0)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.label(RichText::new(title).strong().size(12.5).color(theme::ACCENT_DARK));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            ui.add_space(4.0);
            add(ui)
        })
        .inner
}
fn quote_page(ui: &mut egui::Ui, app: &mut App) {
    Panel::left("quote_left")
        .min_size(470.0)
        .max_size(480.0)
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::CARD()))
=======
        .frame(Frame::new().fill(theme::CARD))
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        .show(ui, |ui| {
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                q_section(ui, crate::i18n::t("FİRMA VE MÜŞTERİ"), |ui| {
                    if btn(ui, crate::i18n::t("Firma / müşteri bilgilerini düzenle…")).clicked() {
                        app.open_report_info();
                    }
                });
                ui.add_space(8.0);

                q_section(ui, crate::i18n::t("MALZEME TEDARİKİ"), |ui| {
                    labeled(ui, crate::i18n::t("Malzemeyi kim temin ediyor?"), |ui| {
                        let mut sel = app.quote.supplier as usize;
                        if combo_changed(ui, "q_supplier", &mut sel, &supplier_opts(), 400.0) {
                            app.quote.supplier = num_to_supplier(sel);
                            app.mark_dirty();
                        }
                    });
                    let company_supplies = app.quote.supplier == crate::quote::MaterialSupplier::Company;
                    if company_supplies {
                        ui.add_space(4.0);
                        labeled(ui, crate::i18n::t("Malzeme ücreti neye göre hesaplansın?"), |ui| {
                            let mut sel = app.quote.basis as usize;
                            if combo_changed(ui, "q_basis", &mut sel, &basis_opts(), 400.0) {
                                app.quote.basis = num_to_basis(sel);
                                app.mark_dirty();
                            }
                        });
                        labeled(ui, "Malzemeye ekleme / kâr (%)", |ui| {
                            let r = drag(ui, &mut app.quote.material_markup_pct, -100.0, 1000.0, 1.0, 180.0);
                            if r.changed() {
                                app.mark_dirty();
                            }
                        });
                        ui.add_space(8.0);
                        material_price_editor(ui, app);
                    }
                    ui.add_space(4.0);
                    labeled(ui, crate::i18n::t("Para birimi"), |ui| {
                        let sel = currency_opts().iter().position(|c| *c == app.quote.currency).unwrap_or(0);
                        let mut sel = sel;
                        if combo_changed(ui, "q_cur", &mut sel, &currency_opts(), 180.0) {
                            app.quote.currency = currency_opts()[sel].clone();
                            app.mark_dirty();
                        }
                    });
                });
                ui.add_space(8.0);

                q_section(ui, crate::i18n::t("KESİM ÜCRETİ"), |ui| {
                    labeled(ui, crate::i18n::t("Kesim yöntemi"), |ui| {
                        let mut sel = app.quote.method as usize;
                        if combo_changed(ui, "q_method", &mut sel, &method_opts(), 400.0) {
                            app.quote.method = num_to_method(sel);
                            app.mark_dirty();
                        }
                    });
                    labeled(ui, crate::i18n::t("Kesim ücreti nasıl hesaplansın?"), |ui| {
                        let mut sel = app.quote.cut_mode as usize;
                        if combo_changed(ui, "q_cutmode", &mut sel, &cutmode_opts(), 400.0) {
                            app.quote.cut_mode = num_to_pricing(sel);
                            app.mark_dirty();
                        }
                    });
                    let method = app.quote.method;
                    if method != crate::quote::CutMethod::Laser {
                        labeled(ui, crate::i18n::t("Testere kesim birim fiyatı"), |ui| {
                            let r = drag(ui, &mut app.quote.cut_unit_price, 0.0, 1000000.0, 1.0, 180.0);
                            if r.changed() {
                                app.mark_dirty();
                            }
                        });
                    }
                    if method != crate::quote::CutMethod::Saw {
                        labeled(ui, crate::i18n::t("Lazer kesim birim fiyatı"), |ui| {
                            let r = drag(ui, &mut app.quote.laser_unit_price, 0.0, 1000000.0, 1.0, 180.0);
                            if r.changed() {
                                app.mark_dirty();
                            }
                        });
                    }
                    labeled(ui, crate::i18n::t("Asgari kesim ücreti"), |ui| {
                        let r = drag(ui, &mut app.quote.min_cut_charge, 0.0, 1000000.0, 10.0, 180.0);
                        if r.changed() {
                            app.mark_dirty();
                        }
                    });
                });
                ui.add_space(8.0);

                q_section(ui, crate::i18n::t("EK KALEMLER"), |ui| {
                    ui.label(
                        RichText::new(
                            crate::i18n::t("Nakliye, kaynak, boya, montaj gibi kalemler teklife eklenir ve ara toplama dahil edilir."),
                        )
                        .size(11.0)
<<<<<<< HEAD
                        .color(theme::FAINT()),
=======
<<<<<<< HEAD
                        .color(theme::FAINT()),
=======
<<<<<<< HEAD
                        .color(theme::FAINT()),
=======
<<<<<<< HEAD
                        .color(theme::FAINT()),
=======
<<<<<<< HEAD
                        .color(theme::FAINT()),
=======
<<<<<<< HEAD
                        .color(theme::FAINT()),
=======
<<<<<<< HEAD
                        .color(theme::FAINT()),
=======
<<<<<<< HEAD
                        .color(theme::FAINT()),
=======
                        .color(theme::FAINT),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    );
                    ui.add_space(4.0);
                    if !app.quote.extra_items.is_empty() {
                        ui.horizontal(|ui| {
                            for (cap, w) in [(crate::i18n::t("AÇIKLAMA"), 108.0), (crate::i18n::t("ADET"), 50.0), (crate::i18n::t("BİRİM"), 44.0), (crate::i18n::t("BİRİM FİYAT"), 82.0)] {
                                ui.add_sized(
                                    [w, 12.0],
<<<<<<< HEAD
                                    Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                                    Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                                    Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                                    Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                                    Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                                    Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                                    Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
<<<<<<< HEAD
                                    Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT())),
=======
                                    Label::new(RichText::new(cap).strong().size(9.5).color(theme::FAINT)),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                                );
                            }
                        });
                    }
                    let mut del: Option<usize> = None;
                    for i in 0..app.quote.extra_items.len() {
                        let mut e = app.quote.extra_items[i].clone();
                        ui.horizontal(|ui| {
                            let d = ui
                                .add_sized(
                                    [108.0, 26.0],
                                    TextEdit::singleline(&mut e.description).hint_text(crate::i18n::t("ör. Nakliye")),
                                )
                                .changed();
                            let q = drag(ui, &mut e.qty, 0.0, 1.0e6, 1.0, 50.0).changed();
                            let u = ui
                                .add_sized([44.0, 26.0], TextEdit::singleline(&mut e.unit).hint_text("birim"))
                                .changed();
                            let p = drag(ui, &mut e.unit_price, 0.0, 1.0e9, 10.0, 82.0).changed();
                            if d || q || u || p {
                                app.quote.extra_items[i] = e;
                                app.mark_dirty();
                            }
                            if btn_sm(ui, crate::i18n::t("Sil")).clicked() {
                                del = Some(i);
                            }
                        });
                        ui.add_space(3.0);
                    }
                    if let Some(i) = del {
                        app.quote.extra_items.remove(i);
                        app.mark_dirty();
                    }
                    if btn_sm(ui, crate::i18n::t("+ Kalem ekle")).clicked() {
                        app.quote.extra_items.push(crate::quote::ExtraItem::default());
                        app.mark_dirty();
                    }
                });
                ui.add_space(8.0);

                q_section(ui, crate::i18n::t("İSKONTO VE KDV"), |ui| {
                    labeled(ui, crate::i18n::t("İskonto (%)"), |ui| {
                        let r = drag(ui, &mut app.quote.discount_pct, 0.0, 100.0, 1.0, 180.0);
                        if r.changed() {
                            app.mark_dirty();
                        }
                    });
                    labeled(ui, crate::i18n::t("KDV oranı (%)"), |ui| {
                        ui.horizontal(|ui| {
                            let r = text_field(ui, &mut app.vat_text, 90.0);
                            if r.changed() {
                                app.mark_dirty();
                            }
                            preset_handle(ui, "q_vat_handle", &mut app.vat_text, &vat_presets(), crate::i18n::t("Hazır KDV oranları"));
                        });
                    });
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
                    labeled_tip(
                        ui,
                        crate::i18n::t("KDV tevkifatı (ör. 5/10)"),
                        crate::i18n::t("KDV'nin bir kısmının alıcı tarafından doğrudan vergi dairesine ödenmesi (ör. 5/10 = hesaplanan KDV'nin 5/10'u alıcıda kalır). Uygulanmıyorsa boş bırakın."),
                        |ui| {
                            ui.horizontal(|ui| {
                                let r = text_field(ui, &mut app.withholding_text, 90.0);
                                if r.changed() {
                                    app.mark_dirty();
                                }
                                preset_handle(ui, "q_wh_handle", &mut app.withholding_text, &wh_presets(), crate::i18n::t("Hazır tevkifat seçenekleri"));
                            });
                        },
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
                    labeled(ui, crate::i18n::t("KDV tevkifatı (ör. 5/10)"), |ui| {
                        ui.horizontal(|ui| {
                            let r = text_field(ui, &mut app.withholding_text, 90.0);
                            if r.changed() {
                                app.mark_dirty();
                            }
                            preset_handle(ui, "q_wh_handle", &mut app.withholding_text, &wh_presets(), crate::i18n::t("Hazır tevkifat seçenekleri"));
                        });
                    });
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                });
                ui.add_space(8.0);

                q_section(ui, crate::i18n::t("TOPLAM ÜCRET VE YUVARLAMA"), |ui| {
                    // elle modda "Hesaplananı kullan" için birim fiyatlı referans tutar
                    let eff = app.read_quote();
                    let auto_total = crate::quote::compute(
                        &app.results,
                        &crate::quote::QuoteInfo { price_mode: crate::quote::PriceMode::Calculated, ..eff.clone() },
                    )
                    .subtotal;

                    labeled(ui, crate::i18n::t("Toplam ücret nasıl belirlensin?"), |ui| {
                        let mut sel = app.quote.price_mode as usize;
                        if combo_changed(ui, "q_pricemode", &mut sel, &pricemode_opts(), 400.0) {
                            app.quote.price_mode = num_to_price_mode(sel);
                            app.mark_dirty();
                        }
                    });
                    if app.quote.price_mode != crate::quote::PriceMode::Calculated {
                        ui.add_space(4.0);
                        let gross_mode = app.quote.price_mode == crate::quote::PriceMode::ManualGross;
                        labeled(
                            ui,
                            if gross_mode { crate::i18n::t("Toplam ücret (KDV dahil)") } else { crate::i18n::t("Toplam ücret (KDV hariç)") },
                            |ui| {
                                ui.horizontal(|ui| {
                                    let r = text_field(ui, &mut app.manual_total_text, 180.0);
                                    if r.changed() {
                                        app.mark_dirty();
                                    }
                                    if btn_sm(ui, crate::i18n::t("Hesaplananı kullan")).clicked() {
                                        app.manual_total_text = fmt_n(auto_total);
                                        app.mark_dirty();
                                    }
                                });
                            },
                        );
                        ui.label(
                            RichText::new(if gross_mode {
                                crate::i18n::t("Yazdığınız tutar teklifin toplamı olur; KDV bu tutarın içinde sayılır ve matrah ayrıştırılır. Malzeme ve kesim birim fiyatları, yazdığınız tutara (yuvarlama dahil) göre otomatik ayarlanır; ek kalemler sabit kalır.")
                            } else {
                                crate::i18n::t("Yazdığınız tutar teklifin toplamı olur; KDV bu tutarın üzerine eklenir. Malzeme ve kesim birim fiyatları, yazdığınız tutara (yuvarlama dahil) göre otomatik ayarlanır; ek kalemler sabit kalır.")
                            })
                            .size(11.0)
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
                            .color(theme::FAINT),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        );
                        if auto_total > 0.0 {
                            ui.label(
                                RichText::new(crate::tfmt!(
                                    "Birim fiyatlarla hesaplanan tutar: {} {}",
                                    "Amount calculated from unit prices: {} {}",
                                    fmt_n2(auto_total),
                                    app.quote.currency
                                ))
                                .size(11.0)
<<<<<<< HEAD
                                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                                .color(theme::MUTED()),
=======
<<<<<<< HEAD
                                .color(theme::MUTED()),
=======
                                .color(theme::MUTED),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                            );
                        }
                    }
                    ui.add_space(6.0);
                    labeled(ui, crate::i18n::t("Genel toplamı yuvarla (adım, 0 = kapalı)"), |ui| {
                        ui.horizontal(|ui| {
                            let r = text_field(ui, &mut app.round_to_text, 90.0);
                            if r.changed() {
                                app.mark_dirty();
                            }
                            preset_handle(ui, "q_round_handle", &mut app.round_to_text, &round_to_presets(), crate::i18n::t("Hazır yuvarlama adımları"));
                            if app.quote.round_to > 0.0 {
                                let mut rsel = app.quote.round_mode as usize;
                                if combo_changed(ui, "q_roundmode", &mut rsel, &round_mode_opts(), 170.0) {
                                    app.quote.round_mode = num_to_round_mode(rsel);
                                    app.mark_dirty();
                                }
                            }
                        });
                    });
                    if app.quote.round_to > 0.0 {
                        let dir = round_dir_words()[app.quote.round_mode as usize].clone();
                        let sample = 737.0;
                        ui.label(
                            RichText::new(crate::tfmt!(
                                "Örnek: {} {} → {} {} ({to} {dir} yuvarlar)",
                                "Example: {} {} → {} {} (rounds {dir} to {to})",
                                fmt_n2(sample),
                                app.quote.currency,
                                fmt_n2(crate::quote::round_price(sample, app.quote.round_to, app.quote.round_mode)),
                                app.quote.currency,
                                to = fmt_n(app.quote.round_to),
                                dir = dir
                            ))
                            .size(11.0)
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
                            .color(theme::FAINT),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        );
                    }
                });
                ui.add_space(8.0);

                q_section(ui, crate::i18n::t("TEKLİF METNİ"), |ui| {
                    labeled(ui, crate::i18n::t("Teklif no"), |ui| {
                        let r = text_field(ui, &mut app.quote.quote_no, 180.0);
                        if r.changed() {
                            app.mark_dirty();
                        }
                    });
                    labeled(ui, crate::i18n::t("Geçerlilik (gün)"), |ui| {
                        let mut v = app.quote.valid_days;
                        if drag_int(ui, &mut v, 1, 365, 180.0).changed() {
                            app.quote.valid_days = v;
                            app.mark_dirty();
                        }
                    });
                    labeled(ui, crate::i18n::t("Teslim süresi"), |ui| {
                        let r = text_field(ui, &mut app.quote.delivery, 400.0);
                        if r.changed() {
                            app.mark_dirty();
                        }
                    });
                    labeled(ui, crate::i18n::t("Ödeme şartları"), |ui| {
                        let r = text_field_ml(ui, &mut app.quote.payment, 400.0, 52.0);
                        if r.changed() {
                            app.mark_dirty();
                        }
                    });
                    labeled(ui, crate::i18n::t("Notlar"), |ui| {
                        let r = text_field_ml(ui, &mut app.quote.note, 400.0, 70.0);
                        if r.changed() {
                            app.mark_dirty();
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if btn_primary(ui, crate::i18n::t("Varsayılan olarak kaydet")).clicked() {
                            app.save_quote_defaults();
                        }
                        if btn(ui, crate::i18n::t("Varsayılanları yükle")).clicked() {
                            app.load_quote_defaults();
                        }
                    });
                });
                ui.add_space(8.0);
                ui.label(
                    RichText::new(
                        "\"Varsayılan olarak kaydet\" ödeme şartları, notlar, fiyatlar, KDV ve diğer teklif \
                         ayarlarını (teklif no hariç) kalıcı kaydeder; yeni projelerde ve program açılışında hazır gelir.",
                    )
                    .size(11.0)
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
                    .color(theme::FAINT),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                );
            });
        });

    CentralPanel::default()
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()))
=======
<<<<<<< HEAD
        .frame(Frame::new().fill(theme::PAGE()))
=======
        .frame(Frame::new().fill(theme::PAGE))
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        .show(ui, |ui| {
            app.refresh_quote();
            let q = app.read_quote();
            let r = app.quote_result.clone();

            card(ui, |ui| {
                card_head(ui, crate::i18n::t("Teklif önizleme"), crate::i18n::t("Soldaki ayarlarla anında hesaplanır."), |ui| {
                    if btn_primary(ui, crate::i18n::t("Teklif PDF oluştur")).clicked() {
                        app.export_quote_pdf();
                    }
                    if btn(ui, crate::i18n::t("Yeniden hesapla")).clicked() {
                        on_quote_page_shown(app);
                    }
                });

                let mut warns: Vec<String> = r.warnings.clone();
                if app.results.is_empty() {
                    warns.insert(0, crate::i18n::t("Henüz hesaplanmış plan yok. Parçalar sayfasında parça girin.").into());
                }
                warn_banner(ui, &warns);
                ui.add_space(6.0);

                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let avail = ui.available_width().max(560.0);
                    let cols = [
                        Col::new(crate::i18n::t("BÖLÜM"), 86.0, Align2::LEFT_CENTER),
                        Col::flex(crate::i18n::t("AÇIKLAMA"), 240.0, Align2::LEFT_CENTER),
                        Col::new(crate::i18n::t("MİKTAR"), 84.0, Align2::RIGHT_CENTER),
                        Col::new(crate::i18n::t("BİRİM"), 90.0, Align2::LEFT_CENTER),
                        Col::new(crate::i18n::t("BİRİM FİYAT"), 100.0, Align2::RIGHT_CENTER),
                        Col::new(crate::i18n::t("TUTAR"), 110.0, Align2::RIGHT_CENTER),
                    ];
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
                    let widths = table_header(ui, "quote", &cols, avail);
                    for (i, l) in r.lines.iter().enumerate() {
                        table_row(ui, &widths, i, false, false, None, |ui, cells| {
                            cell_text(ui, cells[0], &crate::i18n::t_section(&l.section), Align2::LEFT_CENTER, theme::MUTED(), 12.0, false);
                            cell_text(ui, cells[1], &l.description, Align2::LEFT_CENTER, theme::TEXT(), 12.5, false);
                            cell_text(ui, cells[2], &fmt_n2(l.qty), Align2::RIGHT_CENTER, theme::TEXT_2(), 12.0, false);
                            cell_text(ui, cells[3], &l.unit, Align2::LEFT_CENTER, theme::MUTED(), 12.0, false);
                            cell_text(ui, cells[4], &fmt_n2(l.unit_price), Align2::RIGHT_CENTER, theme::TEXT_2(), 12.0, false);
                            cell_text(ui, cells[5], &fmt_n2(l.amount), Align2::RIGHT_CENTER, theme::TEXT(), 12.0, true);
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
                    let widths = table_header(ui, &cols, avail);
                    for (i, l) in r.lines.iter().enumerate() {
                        table_row(ui, &widths, i, false, false, None, |ui, cells| {
                            cell_text(ui, cells[0], &crate::i18n::t_section(&l.section), Align2::LEFT_CENTER, theme::MUTED, 12.0, false);
                            cell_text(ui, cells[1], &l.description, Align2::LEFT_CENTER, theme::TEXT, 12.5, false);
                            cell_text(ui, cells[2], &fmt_n2(l.qty), Align2::RIGHT_CENTER, theme::TEXT_2, 12.0, false);
                            cell_text(ui, cells[3], &l.unit, Align2::LEFT_CENTER, theme::MUTED, 12.0, false);
                            cell_text(ui, cells[4], &fmt_n2(l.unit_price), Align2::RIGHT_CENTER, theme::TEXT_2, 12.0, false);
                            cell_text(ui, cells[5], &fmt_n2(l.amount), Align2::RIGHT_CENTER, theme::TEXT, 12.0, true);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        });
                    }

                    ui.add_space(12.0);

                    let cur = q.currency.clone();
                    let money = |v: f64| format!("{} {}", fmt_n2(v), cur);
                    let company = q.supplier == crate::quote::MaterialSupplier::Company;
                    let wo = r.withholding_ratio > 0.0;
                    let gross_mode = q.price_mode == crate::quote::PriceMode::ManualGross;
                    let w = ui.available_width();

                    if r.manual_mode {
                        ui.label(
                            RichText::new(
                                crate::i18n::t("Toplam ücret elle girildi; birim fiyatlar bu tutara (yuvarlama dahil) göre otomatik ayarlandı."),
                            )
                            .size(11.5)
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
<<<<<<< HEAD
                            .color(theme::FAINT()),
=======
                            .color(theme::FAINT),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        );
                    }

                    let mut rows: Vec<(String, String, bool)> = Vec::new();
                    if r.manual_mode {
                        let cap = if gross_mode { crate::i18n::t("Teklif Tutarı (KDV dahil)") } else { crate::i18n::t("Teklif Tutarı (KDV hariç)") };
                        rows.push((cap.into(), money(if gross_mode { r.gross } else { r.tax_base }), true));
                        if gross_mode {
                            rows.push((crate::i18n::t("İçindeki KDV Matrahı").into(), money(r.tax_base), false));
                        }
                    } else {
                        if company {
                            rows.push((crate::i18n::t("Malzeme Ücreti").into(), money(r.material_total), false));
                        }
                        rows.push((crate::i18n::t("Kesim Ücreti").into(), money(r.cut_total), false));
                        if r.extras_total > 0.0 {
                            rows.push((crate::i18n::t("Ek Kalemler").into(), money(r.extras_total), false));
                        }
                        rows.push((crate::i18n::t("Ara Toplam").into(), money(r.subtotal), true));
                        if r.discount > 0.0 {
                            rows.push((crate::tfmt!("İskonto (%{})", "Discount (%{})", fmt_n(q.discount_pct)), format!("-{}", money(r.discount)), false));
                        }
                        rows.push((crate::i18n::t("KDV Matrahı").into(), money(r.tax_base), false));
                    }
                    rows.push((crate::tfmt!("KDV (%{})", "VAT (%{})", fmt_n(q.vat_pct)), money(r.vat), false));
                    if wo {
                        rows.push((crate::i18n::t("Toplam (KDV dahil)").into(), money(r.gross), false));
                        rows.push((crate::tfmt!("KDV Tevkifatı ({})", "VAT Withholding ({})", q.withholding), format!("-{}", money(r.withholding)), false));
                    }
                    if r.round_diff != 0.0 {
                        let dir = round_dir_words()[q.round_mode as usize].clone();
                        rows.push((
                            crate::tfmt!("Yuvarlama ({} {})", "Rounding ({} {})", fmt_n(q.round_to), dir),
                            format!("{}{}", if r.round_diff > 0.0 { "+" } else { "-" }, money(r.round_diff.abs())),
                            false,
                        ));
                    }
                    ui.add_space(4.0);
                    for (cap, val, strong) in &rows {
                        total_row(ui, cap, val, *strong, w);
                    }
                    ui.add_space(10.0);

                    // genel toplam kutusu
                    let total_label = if wo { crate::i18n::t("ÖDENECEK TOPLAM") } else { crate::i18n::t("GENEL TOPLAM") };
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 48.0), Sense::hover());
                    let p = ui.painter_at(rect);
<<<<<<< HEAD
                    p.rect_filled(rect, CornerRadius::same(8), theme::ACCENT());
=======
<<<<<<< HEAD
                    p.rect_filled(rect, CornerRadius::same(8), theme::ACCENT());
=======
<<<<<<< HEAD
                    p.rect_filled(rect, CornerRadius::same(8), theme::ACCENT());
=======
<<<<<<< HEAD
                    p.rect_filled(rect, CornerRadius::same(8), theme::ACCENT());
=======
<<<<<<< HEAD
                    p.rect_filled(rect, CornerRadius::same(8), theme::ACCENT());
=======
<<<<<<< HEAD
                    p.rect_filled(rect, CornerRadius::same(8), theme::ACCENT());
=======
<<<<<<< HEAD
                    p.rect_filled(rect, CornerRadius::same(8), theme::ACCENT());
=======
<<<<<<< HEAD
                    p.rect_filled(rect, CornerRadius::same(8), theme::ACCENT());
=======
                    p.rect_filled(rect, CornerRadius::same(8), theme::ACCENT);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    p.text(
                        egui::Pos2::new(rect.left() + 14.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        total_label,
                        FontId::proportional(13.5),
                        Color32::WHITE,
                    );
                    p.text(
                        egui::Pos2::new(rect.right() - 14.0, rect.center().y),
                        Align2::RIGHT_CENTER,
                        &money(r.total),
                        FontId::proportional(18.0),
                        Color32::WHITE,
                    );
                });
            });
        });
}

fn num_to_supplier(i: usize) -> crate::quote::MaterialSupplier {
    match i {
        1 => crate::quote::MaterialSupplier::Customer,
        _ => crate::quote::MaterialSupplier::Company,
    }
}
fn num_to_basis(i: usize) -> crate::quote::MaterialBasis {
    match i {
        1 => crate::quote::MaterialBasis::PartsOnly,
        _ => crate::quote::MaterialBasis::StockUsed,
    }
}
fn num_to_method(i: usize) -> crate::quote::CutMethod {
    match i {
        1 => crate::quote::CutMethod::Laser,
        2 => crate::quote::CutMethod::Both,
        _ => crate::quote::CutMethod::Saw,
    }
}
fn num_to_pricing(i: usize) -> crate::quote::CutPricing {
    match i {
        1 => crate::quote::CutPricing::PerMeter,
        2 => crate::quote::CutPricing::PerBar,
        _ => crate::quote::CutPricing::PerCut,
    }
}
fn num_to_price_mode(i: usize) -> crate::quote::PriceMode {
    match i {
        1 => crate::quote::PriceMode::ManualNet,
        2 => crate::quote::PriceMode::ManualGross,
        _ => crate::quote::PriceMode::Calculated,
    }
}
fn num_to_round_mode(i: usize) -> crate::quote::RoundMode {
    match i {
        1 => crate::quote::RoundMode::Nearest,
        2 => crate::quote::RoundMode::Down,
        _ => crate::quote::RoundMode::Up,
    }
}

fn total_row(ui: &mut egui::Ui, cap: &str, val: &str, strong: bool, w: f32) {
    ui.allocate_ui_with_layout(Vec2::new(w, 20.0), Layout::left_to_right(Align::Center), |ui| {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            let cap_text = if strong {
<<<<<<< HEAD
                RichText::new(cap).strong().size(12.5).color(theme::TEXT())
            } else {
                RichText::new(cap).size(12.5).color(theme::MUTED())
=======
<<<<<<< HEAD
                RichText::new(cap).strong().size(12.5).color(theme::TEXT())
            } else {
                RichText::new(cap).size(12.5).color(theme::MUTED())
=======
<<<<<<< HEAD
                RichText::new(cap).strong().size(12.5).color(theme::TEXT())
            } else {
                RichText::new(cap).size(12.5).color(theme::MUTED())
=======
<<<<<<< HEAD
                RichText::new(cap).strong().size(12.5).color(theme::TEXT())
            } else {
                RichText::new(cap).size(12.5).color(theme::MUTED())
=======
<<<<<<< HEAD
                RichText::new(cap).strong().size(12.5).color(theme::TEXT())
            } else {
                RichText::new(cap).size(12.5).color(theme::MUTED())
=======
<<<<<<< HEAD
                RichText::new(cap).strong().size(12.5).color(theme::TEXT())
            } else {
                RichText::new(cap).size(12.5).color(theme::MUTED())
=======
<<<<<<< HEAD
                RichText::new(cap).strong().size(12.5).color(theme::TEXT())
            } else {
                RichText::new(cap).size(12.5).color(theme::MUTED())
=======
<<<<<<< HEAD
                RichText::new(cap).strong().size(12.5).color(theme::TEXT())
            } else {
                RichText::new(cap).size(12.5).color(theme::MUTED())
=======
                RichText::new(cap).strong().size(12.5).color(theme::TEXT)
            } else {
                RichText::new(cap).size(12.5).color(theme::MUTED)
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            };
            ui.label(cap_text);
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let vt = if strong {
<<<<<<< HEAD
                RichText::new(val).strong().size(13.0).color(theme::TEXT())
            } else {
                RichText::new(val).size(12.5).color(theme::TEXT_2())
=======
<<<<<<< HEAD
                RichText::new(val).strong().size(13.0).color(theme::TEXT())
            } else {
                RichText::new(val).size(12.5).color(theme::TEXT_2())
=======
<<<<<<< HEAD
                RichText::new(val).strong().size(13.0).color(theme::TEXT())
            } else {
                RichText::new(val).size(12.5).color(theme::TEXT_2())
=======
<<<<<<< HEAD
                RichText::new(val).strong().size(13.0).color(theme::TEXT())
            } else {
                RichText::new(val).size(12.5).color(theme::TEXT_2())
=======
<<<<<<< HEAD
                RichText::new(val).strong().size(13.0).color(theme::TEXT())
            } else {
                RichText::new(val).size(12.5).color(theme::TEXT_2())
=======
<<<<<<< HEAD
                RichText::new(val).strong().size(13.0).color(theme::TEXT())
            } else {
                RichText::new(val).size(12.5).color(theme::TEXT_2())
=======
<<<<<<< HEAD
                RichText::new(val).strong().size(13.0).color(theme::TEXT())
            } else {
                RichText::new(val).size(12.5).color(theme::TEXT_2())
=======
<<<<<<< HEAD
                RichText::new(val).strong().size(13.0).color(theme::TEXT())
            } else {
                RichText::new(val).size(12.5).color(theme::TEXT_2())
=======
                RichText::new(val).strong().size(13.0).color(theme::TEXT)
            } else {
                RichText::new(val).size(12.5).color(theme::TEXT_2)
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            };
            ui.label(vt);
        });
    });
    if strong {
        ui.add_space(2.0);
        hairline(ui);
    }
}

// ============================================================================
// sayfa: Hakkında
// ============================================================================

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
/// Hakkında sayfasındaki numaralı/maddeli satır: küçük mavi numara/rota + metin.
fn about_row(ui: &mut egui::Ui, badge: &str, text: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.add_sized(
            [22.0, 16.0],
            Label::new(RichText::new(badge).strong().size(11.0).color(theme::ACCENT())),
        );
        ui.label(RichText::new(text).size(12.5).color(theme::TEXT_2()));
    });
    ui.add_space(3.0);
}

/// Tek bir "özellik" maddesi: yeşil nokta + metin.
fn about_bullet(ui: &mut egui::Ui, text: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.add_sized([22.0, 16.0], Label::new(RichText::new("•").strong().size(12.0).color(theme::GREEN())));
        ui.label(RichText::new(text).size(12.5).color(theme::TEXT_2()));
    });
    ui.add_space(3.0);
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
/// Hakkında sayfası özellik karoları simgeleri.
#[derive(Clone, Copy)]
enum AboutIcon {
    Shuffle,
    Sliders,
    Doc,
    Tray,
    Cube,
    Globe,
}

/// 20x20 koordinat uzayında karo simgesi çizer (draw_glyph ile aynı ölçek mantığı).
fn draw_about_icon(p: &egui::Painter, g: AboutIcon, c: egui::Pos2, size: f32, col: Color32) {
    let s = size / 20.0;
    let x0 = c.x - size / 2.0;
    let y0 = c.y - size / 2.0;
    let pt = |px: f32, py: f32| egui::Pos2::new(x0 + px * s, y0 + py * s);
    let stroke = Stroke::new(1.7 * s, col);
    match g {
        // parça karıştırma: çapraz iki ok
        AboutIcon::Shuffle => {
            p.line_segment([pt(3.0, 6.0), pt(15.5, 6.0)], stroke);
            p.add(egui::Shape::convex_polygon(
                vec![pt(13.0, 3.0), pt(17.5, 6.0), pt(13.0, 9.0)],
                col,
                Stroke::NONE,
            ));
            p.line_segment([pt(17.0, 14.0), pt(4.5, 14.0)], stroke);
            p.add(egui::Shape::convex_polygon(
                vec![pt(7.0, 11.0), pt(2.5, 14.0), pt(7.0, 17.0)],
                col,
                Stroke::NONE,
            ));
        }
        // kesim ayarları: kaydırıcılar
        AboutIcon::Sliders => {
            p.line_segment([pt(3.0, 5.0), pt(17.0, 5.0)], stroke);
            p.line_segment([pt(3.0, 10.0), pt(17.0, 10.0)], stroke);
            p.line_segment([pt(3.0, 15.0), pt(17.0, 15.0)], stroke);
            p.circle_filled(pt(12.5, 5.0), 2.6 * s, col);
            p.circle_filled(pt(6.5, 10.0), 2.6 * s, col);
            p.circle_filled(pt(13.5, 15.0), 2.6 * s, col);
        }
        // rapor / PDF sayfası
        AboutIcon::Doc => {
            p.line_segment([pt(5.0, 2.5), pt(11.5, 2.5)], stroke);
            p.line_segment([pt(11.5, 2.5), pt(11.5, 6.0)], stroke);
            p.line_segment([pt(11.5, 6.0), pt(15.0, 6.0)], stroke);
            p.line_segment([pt(15.0, 6.0), pt(15.0, 17.5)], stroke);
            p.line_segment([pt(15.0, 17.5), pt(5.0, 17.5)], stroke);
            p.line_segment([pt(5.0, 17.5), pt(5.0, 2.5)], stroke);
            p.line_segment([pt(11.5, 2.5), pt(15.0, 6.0)], stroke);
            p.line_segment([pt(7.5, 10.5), pt(12.5, 10.5)], stroke);
            p.line_segment([pt(7.5, 13.5), pt(12.5, 13.5)], stroke);
        }
        // içe aktarma: tepsiye düşen ok
        AboutIcon::Tray => {
            p.line_segment([pt(10.0, 3.0), pt(10.0, 11.5)], stroke);
            p.add(egui::Shape::convex_polygon(
                vec![pt(6.5, 8.5), pt(10.0, 12.5), pt(13.5, 8.5)],
                col,
                Stroke::NONE,
            ));
            p.line_segment([pt(3.0, 13.0), pt(3.0, 17.0)], stroke);
            p.line_segment([pt(3.0, 17.0), pt(17.0, 17.0)], stroke);
            p.line_segment([pt(17.0, 17.0), pt(17.0, 13.0)], stroke);
        }
        // .pnest proje kutusu
        AboutIcon::Cube => {
            p.line_segment([pt(4.0, 7.0), pt(4.0, 15.5)], stroke);
            p.line_segment([pt(4.0, 15.5), pt(12.0, 15.5)], stroke);
            p.line_segment([pt(12.0, 15.5), pt(12.0, 7.0)], stroke);
            p.line_segment([pt(12.0, 7.0), pt(4.0, 7.0)], stroke);
            p.line_segment([pt(4.0, 7.0), pt(8.0, 3.5)], stroke);
            p.line_segment([pt(8.0, 3.5), pt(16.0, 3.5)], stroke);
            p.line_segment([pt(16.0, 3.5), pt(16.0, 12.0)], stroke);
            p.line_segment([pt(16.0, 12.0), pt(12.0, 15.5)], stroke);
            p.line_segment([pt(12.0, 7.0), pt(16.0, 3.5)], stroke);
        }
        // çift dil: küre
        AboutIcon::Globe => {
            p.circle_stroke(pt(10.0, 10.0), 7.5 * s, stroke);
            p.line_segment([pt(2.5, 10.0), pt(17.5, 10.0)], stroke);
            p.line_segment([pt(10.0, 2.5), pt(10.0, 17.5)], stroke);
            p.line_segment([pt(4.9, 6.4), pt(15.1, 6.4)], stroke);
            p.line_segment([pt(4.9, 13.6), pt(15.1, 13.6)], stroke);
        }
    }
}

/// Hakkında sayfası karosu: yumuşak zeminli, ince çerçeveli küçük kutu.
/// `min_h` sıfırdan büyükse satırdaki karoların alt kenarları hizalanır.
fn about_tile<R>(ui: &mut egui::Ui, min_h: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    Frame::new()
        .fill(theme::ROW_ALT)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            if min_h > 0.0 {
                ui.set_min_height(min_h);
            }
            add(ui)
        })
        .inner
}

/// Metnin sarıldıktan sonraki yüksekliğini ölçer (eşit yükseklikli karolar için).
fn about_text_height(ui: &egui::Ui, text: &str, font_size: f32, wrap_w: f32) -> f32 {
    ui.painter()
        .layout(
            text.to_string(),
            FontId::proportional(font_size),
            Color32::WHITE,
            wrap_w,
        )
        .rect
        .height()
}

/// Bir ızgara satırındaki iki karo için eşit minimum yükseklik hesaplar.
/// 64 = karo iç kenar boşluğu (24) + simge/rozet alanı (30+10).
fn about_tile_row_h(ui: &egui::Ui, descs: [&str; 2]) -> f32 {
    let text_w = (ui.available_width() - 8.0) / 2.0 - 64.0;
    let mut h = 0.0_f32;
    for d in descs {
        h = h.max(about_text_height(ui, d, 12.0, text_w));
    }
    h + 49.0 // başlık satırı (17) + aralık (8) + karo iç kenar boşlukları (24)
}

/// Yumuşak mavi simge karesi + çizilen simge.
fn about_icon_square(ui: &mut egui::Ui, g: AboutIcon) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(7), theme::ACCENT_SOFT);
    draw_about_icon(&p, g, rect.center(), 18.0, theme::ACCENT_DARK);
}

/// Adım numarası: mavi daire içinde beyaz sayı.
fn about_num_badge(ui: &mut egui::Ui, n: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.circle_filled(rect.center(), 12.0, theme::ACCENT);
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        n,
        FontId::proportional(12.0),
        Color32::WHITE,
    );
}

/// Ayar satırı: sabit genişlikte etiket sütunu + sağdaki içerik.
fn about_setting_row<R>(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.add_sized(
            [104.0, 22.0],
            Label::new(RichText::new(label).strong().size(13.0).color(theme::TEXT_2)),
        );
        add(ui)
    })
    .inner
}

/// Adım karosu: numara rozeti + başlık + açıklama.
fn about_step_tile(ui: &mut egui::Ui, n: &str, title: &str, desc: &str, min_h: f32) {
    about_tile(ui, min_h, |ui| {
        ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
            about_num_badge(ui, n);
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(title).strong().size(13.5).color(theme::TEXT));
                ui.label(RichText::new(desc).size(12.0).color(theme::TEXT_2));
            });
        });
    });
}

/// Özellik karosu: simge karesi + başlık + açıklama.
fn about_feature_tile(ui: &mut egui::Ui, icon: AboutIcon, title: &str, desc: &str, min_h: f32) {
    about_tile(ui, min_h, |ui| {
        ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
            about_icon_square(ui, icon);
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(title).strong().size(13.5).color(theme::TEXT));
                ui.label(RichText::new(desc).size(12.0).color(theme::TEXT_2));
            });
        });
    });
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
}

/// Hakkında sayfası: programın ne yaptığı, nasıl kullanıldığı, dil ve güncelleme.
#[allow(deprecated)] // Id::new: doku önbelleği anahtarı olarak bilinçli kullanım
fn about_page(ui: &mut egui::Ui, app: &mut App) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .id_salt("about_scroll")
        .show(ui, |ui| {
            ui.set_max_width(860.0);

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
            // ---- başlık kartı: simge + ad + sürüm + kısa tanıtım
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    let (w, h, rgba) = crate::render::app_icon_rgba(28);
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
            // ---- üst kart: simge + ad + sürüm rozeti + yetenek çipleri + tanıtım
            card(ui, |ui| {
                // NOT: Align::Min kullanılıyor — Align::Center, ScrollArea içinde
                // tüm kullanılabilir yüksekliğe göre ortalar (egui 0.38 davranışı).
                ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                    let (w, h, rgba) = crate::render::app_icon_rgba(52);
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    if let Some(tex) = ui
                        .ctx()
                        .data_mut(|d| d.get_temp::<egui::TextureHandle>(Id::new("about_icon")))
                        .or_else(|| {
                            let tex = ui.ctx().load_texture(
                                "about_icon",
                                egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba),
                                Default::default(),
                            );
                            ui.ctx().data_mut(|d| d.insert_temp(Id::new("about_icon"), tex.clone()));
                            Some(tex)
                        })
                    {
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
                        ui.add(egui::Image::new(egui::load::SizedTexture::new(&tex, Vec2::splat(44.0))));
                    }
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Profil Nesting").strong().size(20.0).color(theme::TEXT()));
                            ui.label(
                                RichText::new(crate::tfmt!("Sürüm {}", "Version {}", crate::update::CURRENT_VERSION))
                                    .size(13.0)
                                    .color(theme::ACCENT_DARK()),
                            );
                        });
                        ui.label(
                            RichText::new(crate::i18n::t(
                                "C# ProfilNesting-CL'nin Rust (egui) portası — bir boy profil kesim planlama ve teklif",
                            ))
                            .size(12.5)
                            .color(theme::MUTED()),
                        );
                    });
                });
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
                        ui.add(egui::Image::new(egui::load::SizedTexture::new(&tex, Vec2::splat(52.0))));
                    }
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Profil Nesting").strong().size(21.0).color(theme::TEXT));
                            ui.add_space(8.0);
                            chip(
                                ui,
                                format!("v{}", crate::update::CURRENT_VERSION),
                                theme::ACCENT,
                                Color32::WHITE,
                                true,
                            );
                        });
                        ui.label(
                            RichText::new(crate::i18n::t("Bir boy profil kesim planlama ve teklif"))
                                .size(13.0)
                                .color(theme::MUTED),
                        );
                    });
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    chip(ui, "Rust · egui", theme::NEUTRAL, theme::TEXT_2, false);
                    chip(
                        ui,
                        crate::i18n::t("C# ProfilNesting-CL portu"),
                        theme::ACCENT_SOFT,
                        theme::ACCENT_DARK,
                        false,
                    );
                    chip(ui, crate::i18n::t(".pnest uyumlu"), theme::AMBER_SOFT, theme::AMBER, false);
                    chip(ui, crate::i18n::t("MIT Lisansı"), theme::GREEN_SOFT, theme::GREEN, false);
                });
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                ui.add_space(8.0);
                hairline(ui);
                ui.add_space(6.0);
                ui.label(
                    RichText::new(crate::i18n::t(
                        "Profil Nesting; bir boy kutu / tablalı profillerin kesim planını hazırlayan, fireyi en aza \
                         indiren ve müşteriye sunulacak teklifi oluşturan bir masaüstü programıdır. Parçalarınızı \
                         girmeniz yeterlidir; program parçaları stok boylarına en verimli biçimde yerleştirir, çubuk \
                         çubuk kesim planını çizer ve malzeme + kesim ücretinden oluşan teklifi hesaplar.",
                    ))
                    .size(13.0)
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
                    .color(theme::TEXT_2()),
                );
            });
            ui.add_space(10.0);

            // ---- nasıl kullanılır
            card(ui, |ui| {
                ui.label(
                    RichText::new(crate::i18n::t("Nasıl kullanılır?"))
                        .strong()
                        .size(14.5)
                        .color(theme::TEXT()),
                );
                ui.add_space(6.0);
                about_row(
                    ui,
                    "1",
                    &crate::i18n::t(
                        "Parçalar sayfasına kesilecek parçaları girin. Tek satırda \"Ad Boy Adet\" (ör. Kapak 850 6) \
                         ya da \"Boy x Adet\" (ör. 1200x4) yazıp Enter'a basabilirsiniz; Toplu giriş ile çok satırı \
                         tek seferde yapıştırabilirsiniz.",
                    ),
                );
                about_row(
                    ui,
                    "2",
                    &crate::i18n::t(
                        "Sağdaki Kesim ayarları bölmesinden kerf (testere payı), baş/son kırpma, stok boyu ve üretim \
                         adedini (set) belirleyin. Bu değerler tüm hesaplamayı etkiler.",
                    ),
                );
                about_row(
                    ui,
                    "3",
                    &crate::i18n::t(
                        "HESAPLA düğmesiyle (F5) yerleşimi hesaplayın. Yerleşim Planı sayfasında çubuk çubuk kesim \
                         planını (renkli parçalar, kırmızı kerf payları, kalan parçalar), Özet sayfasında grup bazında \
                         adet / fire / ağırlık tablolarını görürsünüz.",
                    ),
                );
                about_row(
                    ui,
                    "4",
                    &crate::i18n::t(
                        "Teklif sayfasında malzeme fiyatlarını (fiyat/m) ve kesim birim fiyatını girin; iskonto, KDV, \
                         tevkifat ve yuvarlamayla teklifi tamamlayıp PDF olarak kaydedin. Toplam ücreti elle yazarsanız \
                         birim fiyatlar yazdığınız tutara göre otomatik ayarlanır.",
                    ),
                );
            });
            ui.add_space(10.0);

            // ---- öne çıkanlar
            card(ui, |ui| {
                ui.label(
                    RichText::new(crate::i18n::t("Öne çıkanlar"))
                        .strong()
                        .size(14.5)
                        .color(theme::TEXT()),
                );
                ui.add_space(6.0);
                for s in [
                    crate::i18n::t("Gelişmiş optimizasyon: parçaları çubuklar arasında karıştırarak fireyi azaltır; aynı kesim planları tek satırda birleştirilir."),
                    crate::i18n::t("Kerf payı, baş/son kırpma, üretim adedi (set) ve parça bazlı kontroller; yerleşemeyen parçalar ayrıca bildirilir."),
                    crate::i18n::t("Teklif PDF'i, kesim föyü, parça etiketleri, Excel raporu ve CSV listesi; yerleşim planı PNG olarak kaydedilir ya da panoya kopyalanır."),
                    crate::i18n::t("CSV ve Excel (.xlsx) içe aktarma; geri al / yinele (Ctrl+Z / Ctrl+Y); çalışma sırasında otomatik kayıt ve çökme kurtarma."),
                    crate::i18n::t(".pnest proje dosyaları — C# ProfilNesting-CL ile kaydedilen eski dosyalar aynen açılır."),
                    crate::i18n::t("Türkçe / İngilizce arayüz; GitHub üzerinden güncelleme kontrolü (yeni sürüm otomatik bildirilir)."),
                ] {
                    about_bullet(ui, &s);
                }
            });
            ui.add_space(10.0);

            // ---- ayarlar: dil + güncelleme + GitHub
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(crate::i18n::t("Dil")).size(13.0).color(theme::TEXT()));
                    if ui.selectable_label(!crate::i18n::is_en(), "Türkçe").clicked() {
                        crate::i18n::set_lang(crate::i18n::Lang::Tr);
                    }
                    if ui.selectable_label(crate::i18n::is_en(), "English").clicked() {
                        crate::i18n::set_lang(crate::i18n::Lang::En);
                    }
                });
                ui.add_space(4.0);
                hairline(ui);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(crate::i18n::t("Tema")).size(13.0).color(theme::TEXT()));
                    if ui.selectable_label(!crate::i18n::dark_mode(), crate::i18n::t("Açık")).clicked() {
                        crate::i18n::set_dark_mode(false);
                    }
                    if ui.selectable_label(crate::i18n::dark_mode(), crate::i18n::t("Koyu")).clicked() {
                        crate::i18n::set_dark_mode(true);
                    }
                });
                ui.add_space(4.0);
                hairline(ui);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(crate::i18n::t("Arayüz boyutu")).size(13.0).color(theme::TEXT()));
                    if btn(ui, "–").clicked() {
                        crate::i18n::set_zoom(crate::i18n::zoom() - 0.1);
                    }
                    ui.label(
                        RichText::new(format!("{:.0}%", crate::i18n::zoom() * 100.0))
                            .size(13.0)
                            .strong()
                            .color(theme::TEXT_2()),
                    );
                    if btn(ui, "+").clicked() {
                        crate::i18n::set_zoom(crate::i18n::zoom() + 0.1);
                    }
                    if btn(ui, &crate::i18n::t("Sıfırla")).clicked() {
                        crate::i18n::set_zoom(1.0);
                    }
                });
                ui.add_space(4.0);
                hairline(ui);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(crate::i18n::t("Güncelleme")).size(13.0).color(theme::TEXT()));
                    if btn(ui, &crate::i18n::t("Kontrol et")).clicked() && !app.update_checking {
                        app.update_rx = Some(crate::update::spawn_check());
                        app.update_checking = true;
                    }
                    if app.update_checking {
                        ui.spinner();
                    }
                    match &app.update_result {
                        None => {
                            ui.label(RichText::new(crate::i18n::t("Henüz kontrol edilmedi")).size(12.0).color(theme::MUTED()));
                        }
                        Some(Err(e)) => {
                            ui.label(
                                RichText::new(crate::tfmt!("Kontrol edilemedi: {}", "Check failed: {}", e))
                                    .size(12.0)
                                    .color(theme::MUTED()),
                            );
                        }
                        Some(Ok(info)) => {
                            if crate::update::is_newer(&info.tag, crate::update::CURRENT_VERSION) {
                                ui.label(
                                    RichText::new(crate::tfmt!(
                                        "Yeni sürüm var: {} (kurulu: {})",
                                        "New version available: {} (installed: {})",
                                        info.tag,
                                        crate::update::CURRENT_VERSION
                                    ))
                                    .size(12.5)
                                    .strong()
                                    .color(theme::ACCENT()),
                                );
                            } else {
                                ui.label(RichText::new(crate::i18n::t("Uygulama güncel")).size(12.0).color(theme::MUTED()));
                            }
                        }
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
                });
                // İndir/kur akışı: yalnız daha yeni bir sürüm varsa VE o sürümün
                // indirilebilir bir Windows paketi (asset) varsa gösterilir.
                // Taslak/el ile açılmış bir sürümde asset olmayabilir; o zaman
                // yalnız "Sürümler sayfası" (aşağıda) ile elle indirme kalır.
                let show_install_row = matches!(
                    &app.update_result,
                    Some(Ok(info)) if crate::update::is_newer(&info.tag, crate::update::CURRENT_VERSION) && info.asset_url.is_some()
                );
                if show_install_row {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if app.update_ready_exe.is_some() {
                            if btn_success(ui, crate::i18n::t("Kur ve yeniden başlat")).clicked() {
                                app.request_apply_update();
                            }
                            ui.label(
                                RichText::new(crate::i18n::t("İndirildi. Devam ederseniz program kapanıp yeni sürümle yeniden açılacak."))
                                    .size(11.5)
                                    .color(theme::MUTED()),
                            );
                        } else if app.update_downloading {
                            ui.spinner();
                            ui.label(RichText::new(crate::i18n::t("İndiriliyor...")).size(12.0).color(theme::MUTED()));
                        } else if btn(ui, &crate::i18n::t("İndir ve kur")).clicked() {
                            app.execute(Action::DownloadUpdate);
                        }
                    });
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new(crate::i18n::t(
                        "Güncelleme kontrolü GitHub Releases üzerinden otomatik yapılır ve hiçbir şey indirmez; \
                         yalnızca yeni bir sürüm olup olmadığını bildirir. \"İndir ve kur\"a tıklarsanız yeni \
                         sürüm GitHub'dan indirilir, program kapanıp kendini onunla değiştirir ve yeniden açılır.",
                    ))
                    .size(11.5)
                    .color(theme::FAINT()),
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
                    .color(theme::TEXT_2),
                );
            });
            ui.add_space(12.0);

            // ---- nasıl kullanılır: dört adım, iki sütunlu ızgara
            card(ui, |ui| {
                card_head(
                    ui,
                    crate::i18n::t("Nasıl kullanılır?"),
                    crate::i18n::t("Parça girişinden teklif PDF'ine dört adım"),
                    |_ui| {},
                );
                let steps: [(String, String, String); 4] = [
                    (
                        "1".into(),
                        crate::i18n::t("Parçaları girin"),
                        crate::i18n::t(
                            "Parçalar sayfasına kesilecek parçaları girin. Tek satırda \"Ad Boy Adet\" (ör. Kapak 850 6) \
                             ya da \"Boy x Adet\" (ör. 1200x4) yazıp Enter'a basabilirsiniz; Toplu giriş ile çok satırı \
                             tek seferde yapıştırabilirsiniz.",
                        ),
                    ),
                    (
                        "2".into(),
                        crate::i18n::t("Kesim ayarlarını yapın"),
                        crate::i18n::t(
                            "Sağdaki Kesim ayarları bölmesinden kerf (testere payı), baş/son kırpma, stok boyu ve üretim \
                             adedini (set) belirleyin. Bu değerler tüm hesaplamayı etkiler.",
                        ),
                    ),
                    (
                        "3".into(),
                        crate::i18n::t("Hesaplamayı çalıştırın"),
                        crate::i18n::t(
                            "HESAPLA düğmesiyle (F5) yerleşimi hesaplayın. Yerleşim Planı sayfasında çubuk çubuk kesim \
                             planını (renkli parçalar, kırmızı kerf payları, kalan parçalar), Özet sayfasında grup bazında \
                             adet / fire / ağırlık tablolarını görürsünüz.",
                        ),
                    ),
                    (
                        "4".into(),
                        crate::i18n::t("Teklifi tamamlayın"),
                        crate::i18n::t(
                            "Teklif sayfasında malzeme fiyatlarını (fiyat/m) ve kesim birim fiyatını girin; iskonto, KDV, \
                             tevkifat ve yuvarlamayla teklifi tamamlayıp PDF olarak kaydedin. Toplam ücreti elle yazarsanız \
                             birim fiyatlar yazdığınız tutara göre otomatik ayarlanır.",
                        ),
                    ),
                ];
                for pair in steps.chunks(2) {
                    let min_h = about_tile_row_h(
                        ui,
                        [&pair[0].2, &pair[1].2],
                    );
                    ui.columns(2, |cols| {
                        for (i, (n, title, desc)) in pair.iter().enumerate() {
                            about_step_tile(&mut cols[i], n, title, desc, min_h);
                        }
                    });
                    ui.add_space(2.0);
                }
            });
            ui.add_space(12.0);

            // ---- öne çıkanlar: altı özellik karosu, iki sütunlu ızgara
            card(ui, |ui| {
                card_head(
                    ui,
                    crate::i18n::t("Öne çıkanlar"),
                    crate::i18n::t("Programın öne çıkan yetenekleri"),
                    |_ui| {},
                );
                let feats: [(AboutIcon, String, String); 6] = [
                    (
                        AboutIcon::Shuffle,
                        crate::i18n::t("Gelişmiş optimizasyon"),
                        crate::i18n::t("Parçaları çubuklar arasında karıştırarak fireyi azaltır; aynı kesim planları tek satırda birleştirilir."),
                    ),
                    (
                        AboutIcon::Sliders,
                        crate::i18n::t("Hassas kesim ayarları"),
                        crate::i18n::t(
                            "Kerf payı, baş/son kırpma, üretim adedi (set) ve parça bazlı kontroller; yerleşemeyen parçalar ayrıca bildirilir.",
                        ),
                    ),
                    (
                        AboutIcon::Doc,
                        crate::i18n::t("Kapsamlı çıktılar"),
                        crate::i18n::t(
                            "Teklif PDF'i, kesim föyü, parça etiketleri, Excel raporu ve CSV listesi; yerleşim planı PNG olarak kaydedilir ya da panoya kopyalanır.",
                        ),
                    ),
                    (
                        AboutIcon::Tray,
                        crate::i18n::t("İçe aktarma ve güvenlik"),
                        crate::i18n::t(
                            "CSV ve Excel (.xlsx) içe aktarma; geri al / yinele (Ctrl+Z / Ctrl+Y); çalışma sırasında otomatik kayıt ve çökme kurtarma.",
                        ),
                    ),
                    (
                        AboutIcon::Cube,
                        crate::i18n::t(".pnest uyumluluğu"),
                        crate::i18n::t(
                            ".pnest proje dosyaları — C# ProfilNesting-CL ile kaydedilen eski dosyalar aynen açılır.",
                        ),
                    ),
                    (
                        AboutIcon::Globe,
                        crate::i18n::t("Çift dil ve güncelleme"),
                        crate::i18n::t(
                            "Türkçe / İngilizce arayüz; GitHub üzerinden güncelleme kontrolü (yeni sürüm otomatik bildirilir).",
                        ),
                    ),
                ];
                for pair in feats.chunks(2) {
                    let min_h = about_tile_row_h(ui, [&pair[0].2, &pair[1].2]);
                    ui.columns(2, |cols| {
                        for (i, (icon, title, desc)) in pair.iter().enumerate() {
                            about_feature_tile(&mut cols[i], *icon, title, desc, min_h);
                        }
                    });
                    ui.add_space(2.0);
                }
            });
            ui.add_space(12.0);

            // ---- ayarlar ve bağlantılar: form düzeni (etiket + içerik)
            card(ui, |ui| {
                card_head(
                    ui,
                    crate::i18n::t("Ayarlar ve bağlantılar"),
                    crate::i18n::t("Dil, güncelleme ve lisans"),
                    |_ui| {},
                );
                about_setting_row(ui, &crate::i18n::t("Dil"), |ui| {
                    if btn_toggle(ui, "Türkçe", !crate::i18n::is_en()).clicked() {
                        crate::i18n::set_lang(crate::i18n::Lang::Tr);
                    }
                    if btn_toggle(ui, "English", crate::i18n::is_en()).clicked() {
                        crate::i18n::set_lang(crate::i18n::Lang::En);
                    }
                });
                ui.add_space(6.0);
                hairline(ui);
                ui.add_space(6.0);
                about_setting_row(ui, &crate::i18n::t("Güncelleme"), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if btn(ui, &crate::i18n::t("Kontrol et")).clicked() && !app.update_checking {
                            app.update_rx = Some(crate::update::spawn_check());
                            app.update_checking = true;
                        }
                        if app.update_checking {
                            ui.spinner();
                        }
                        match &app.update_result {
                            None => {
                                ui.label(
                                    RichText::new(crate::i18n::t("Henüz kontrol edilmedi"))
                                        .size(12.0)
                                        .color(theme::MUTED),
                                );
                            }
                            Some(Err(e)) => {
                                ui.label(
                                    RichText::new(crate::tfmt!("Kontrol edilemedi: {}", "Check failed: {}", e))
                                        .size(12.0)
                                        .color(theme::MUTED),
                                );
                            }
                            Some(Ok(info)) => {
                                if crate::update::is_newer(&info.tag, crate::update::CURRENT_VERSION) {
                                    ui.label(
                                        RichText::new(crate::tfmt!(
                                            "Yeni sürüm var: {} (kurulu: {})",
                                            "New version available: {} (installed: {})",
                                            info.tag,
                                            crate::update::CURRENT_VERSION
                                        ))
                                        .size(12.5)
                                        .strong()
                                        .color(theme::ACCENT),
                                    );
                                } else {
                                    ui.label(
                                        RichText::new(crate::i18n::t("Uygulama güncel"))
                                            .size(12.0)
                                            .color(theme::MUTED),
                                    );
                                }
                            }
                        }
                    });
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(crate::i18n::t(
                        "Güncelleme kontrolü GitHub Releases üzerinden yapılır; program sizin adınıza hiçbir şey \
                         yüklemez, yalnızca yeni sürümü bildirir.",
                    ))
                    .size(11.5)
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
<<<<<<< HEAD
                    .color(theme::FAINT()),
=======
                    .color(theme::FAINT),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                );
                ui.add_space(6.0);
                hairline(ui);
                ui.add_space(6.0);
<<<<<<< HEAD
                ui.horizontal(|ui| {
=======
<<<<<<< HEAD
                ui.horizontal(|ui| {
=======
<<<<<<< HEAD
                ui.horizontal(|ui| {
=======
<<<<<<< HEAD
                ui.horizontal(|ui| {
=======
<<<<<<< HEAD
                ui.horizontal(|ui| {
=======
<<<<<<< HEAD
                ui.horizontal(|ui| {
=======
<<<<<<< HEAD
                ui.horizontal(|ui| {
=======
<<<<<<< HEAD
                ui.horizontal(|ui| {
=======
                about_setting_row(ui, &crate::i18n::t("Bağlantılar"), |ui| {
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    if btn(ui, &crate::i18n::t("GitHub deposunu aç")).clicked() {
                        crate::update::open_url(crate::i18n::REPO_URL);
                    }
                    if btn(ui, &crate::i18n::t("Sürümler sayfası")).clicked() {
                        crate::update::open_url(crate::i18n::RELEASES_URL);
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
                    if btn(ui, &crate::i18n::t("Hata bildir")).clicked() {
                        crate::update::open_url(crate::i18n::ISSUES_URL);
                    }
                });
                ui.label(RichText::new(crate::i18n::REPO_URL).size(11.5).color(theme::MUTED()));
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
                });
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                ui.add_space(4.0);
                ui.label(
                    RichText::new(crate::tfmt!(
                        "Bu program MIT lisansıyla dağıtılan özgür yazılımdır. Verileriniz %APPDATA%\\ProfilNesting \
                         klasöründe (C# sürümüyle aynı yer) saklanır.",
                        "This program is free software distributed under the MIT license. Your data is stored in \
                         %APPDATA%\\ProfilNesting (the same folder as the C# version)."
                    ))
                    .size(11.5)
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
                    .color(theme::FAINT()),
                );
            });
            ui.add_space(10.0);

            // ---- geliştirici / iletişim
            card(ui, |ui| {
                ui.label(
                    RichText::new(crate::i18n::t("Geliştirici"))
                        .strong()
                        .size(14.5)
                        .color(theme::TEXT()),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(crate::i18n::AUTHOR_NAME)
                            .strong()
                            .size(13.0)
                            .color(theme::TEXT_2()),
                    );
                    if btn(ui, &crate::i18n::t("GitHub profili")).clicked() {
                        crate::update::open_url(crate::i18n::AUTHOR_URL);
                    }
                });
                ui.label(RichText::new(crate::i18n::AUTHOR_URL).size(11.5).color(theme::MUTED()));
                ui.add_space(6.0);
                ui.label(
                    RichText::new(crate::i18n::t(
                        "Öneri, hata bildirimi ya da katkı isterseniz yukarıdaki \"Hata bildir\" düğmesiyle \
                         GitHub üzerinden ulaşabilirsiniz.",
                    ))
                    .size(12.0)
                    .color(theme::FAINT()),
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
                    .color(theme::FAINT),
                );
            });

            // ---- alt bilgi
            ui.add_space(16.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(crate::tfmt!(
                        "Profil Nesting v{} · {}",
                        "Profil Nesting v{} · {}",
                        crate::update::CURRENT_VERSION,
                        crate::i18n::REPO_URL
                    ))
                    .size(11.0)
                    .color(theme::FAINT),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                );
            });
        });
}

// ============================================================================
// pencereler / diyaloglar
// ============================================================================

#[allow(deprecated)]
fn render_modal(app: &mut App, ctx: &Context) {
    let modal = app.modal.clone();
    match modal {
        Modal::None => {}
        Modal::Info { title, msg } => {
            let mut closed = false;
            let resp = egui::Modal::new(Id::new("modal_info")).show(ctx, |ui| {
                ui.set_min_width(420.0);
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
                ui.label(RichText::new(&title).strong().size(16.0).color(theme::TEXT()));
                ui.add_space(8.0);
                ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    ui.label(RichText::new(&msg).size(13.0).color(theme::TEXT_2()));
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
                ui.label(RichText::new(&title).strong().size(16.0).color(theme::TEXT));
                ui.add_space(8.0);
                ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    ui.label(RichText::new(&msg).size(13.0).color(theme::TEXT_2));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                });
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if btn_primary(ui, crate::i18n::t("Tamam")).clicked() {
                        closed = true;
                    }
                });
            });
            // arka plana tıkla veya Escape → kapat (önceden yalnız Tamam kapatıyordu)
            if resp.backdrop_response.clicked() || ctx.input(|i| i.key_pressed(Key::Escape)) {
                closed = true;
            }
            if closed {
                app.modal = Modal::None;
            }
        }
        Modal::Confirm { title, msg, yes, no } => {
            #[derive(PartialEq, Clone, Copy)]
            enum Ch {
                Yes,
                No,
                Cancel,
            }
            let mut done: Option<Ch> = None;
            let resp = egui::Modal::new(Id::new("modal_confirm")).show(ctx, |ui| {
                ui.set_min_width(440.0);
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
                ui.label(RichText::new(&title).strong().size(16.0).color(theme::TEXT()));
                ui.add_space(8.0);
                ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    ui.label(RichText::new(&msg).size(13.0).color(theme::TEXT_2()));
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
                ui.label(RichText::new(&title).strong().size(16.0).color(theme::TEXT));
                ui.add_space(8.0);
                ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    ui.label(RichText::new(&msg).size(13.0).color(theme::TEXT_2));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                });
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if btn_primary(ui, crate::i18n::t("Evet")).clicked() {
                        done = Some(Ch::Yes);
                    }
                    if no.is_some() && btn(ui, crate::i18n::t("Hayır")).clicked() {
                        done = Some(Ch::No);
                    }
                    if btn(ui, crate::i18n::t("İptal")).clicked() {
                        done = Some(Ch::Cancel);
                    }
                });
            });
            if done.is_none() && resp.backdrop_response.clicked() {
                done = Some(Ch::Cancel);
            }
            if done.is_none() && ctx.input(|i| i.key_pressed(Key::Escape)) {
                done = Some(Ch::Cancel);
            }
            if let Some(ch) = done {
                app.modal = Modal::None;
                match ch {
                    Ch::Yes => app.execute(yes),
                    Ch::No => {
                        if let Some(n) = no {
                            app.execute(n);
                        } else {
                            app.set_pending_action(None);
                        }
                    }
                    Ch::Cancel => app.set_pending_action(None),
                }
            }
        }
        Modal::Recover { data } => {
            let mut choice: Option<bool> = None;
            let resp = egui::Modal::new(Id::new("modal_recover")).show(ctx, |ui| {
                ui.set_min_width(440.0);
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Çalışmayı kurtar")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Çalışmayı kurtar")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Çalışmayı kurtar")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Çalışmayı kurtar")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Çalışmayı kurtar")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Çalışmayı kurtar")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Çalışmayı kurtar")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Çalışmayı kurtar")).strong().size(16.0).color(theme::TEXT()));
=======
                ui.label(RichText::new(crate::i18n::t("Çalışmayı kurtar")).strong().size(16.0).color(theme::TEXT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                ui.add_space(8.0);
                ui.label(
                    RichText::new(crate::i18n::t("Önceki oturumdan kaydedilmemiş bir çalışma bulundu. Kurtarılsın mı?"))
                        .size(13.0)
<<<<<<< HEAD
                        .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                        .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                        .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                        .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                        .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                        .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                        .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                        .color(theme::TEXT_2()),
=======
                        .color(theme::TEXT_2),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                );
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if btn_primary(ui, crate::i18n::t("Evet, kurtar")).clicked() {
                        choice = Some(true);
                    }
                    if btn(ui, crate::i18n::t("Hayır")).clicked() {
                        choice = Some(false);
                    }
                });
            });
            if choice.is_none() && resp.backdrop_response.clicked() {
                app.modal = Modal::None;
            }
            if let Some(c) = choice {
                app.modal = Modal::None;
                if c {
                    app.load_project_data(data, None);
                    app.mark_dirty();
                    app.set_status(crate::i18n::t("Önceki oturumdan kurtarıldı."));
                } else {
                    app.delete_autosave();
                }
            }
        }
        Modal::BulkEdit { state } => {
            let mut st = state.clone();
            let mut apply = false;
            let mut cancel = false;
            let resp = egui::Modal::new(Id::new("modal_bulk")).show(ctx, |ui| {
                ui.set_min_width(440.0);
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Seçilenleri toplu düzenle")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Seçilenleri toplu düzenle")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Seçilenleri toplu düzenle")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Seçilenleri toplu düzenle")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Seçilenleri toplu düzenle")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Seçilenleri toplu düzenle")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Seçilenleri toplu düzenle")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Seçilenleri toplu düzenle")).strong().size(16.0).color(theme::TEXT()));
=======
                ui.label(RichText::new(crate::i18n::t("Seçilenleri toplu düzenle")).strong().size(16.0).color(theme::TEXT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                ui.add_space(4.0);
                ui.label(
                    RichText::new(                        crate::tfmt!("{} satır seçili. İşaretlediğiniz alanlar bu satırlara uygulanır.", "{} rows selected. The checked fields will be applied to them.",
                        app.selected.len()
                    ))
                    .size(12.0)
<<<<<<< HEAD
                    .color(theme::MUTED()),
=======
<<<<<<< HEAD
                    .color(theme::MUTED()),
=======
<<<<<<< HEAD
                    .color(theme::MUTED()),
=======
<<<<<<< HEAD
                    .color(theme::MUTED()),
=======
<<<<<<< HEAD
                    .color(theme::MUTED()),
=======
<<<<<<< HEAD
                    .color(theme::MUTED()),
=======
<<<<<<< HEAD
                    .color(theme::MUTED()),
=======
<<<<<<< HEAD
                    .color(theme::MUTED()),
=======
                    .color(theme::MUTED),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                );
                ui.add_space(8.0);
                egui::Grid::new("bulk_grid")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.checkbox(&mut st.change_type, crate::i18n::t("Profil cinsini değiştir"));
                        ui.add_sized([200.0, 26.0], TextEdit::singleline(&mut st.type_text));
                        ui.end_row();
                        ui.checkbox(&mut st.change_thick, crate::i18n::t("Kalınlığı değiştir (mm)"));
                        drag(ui, &mut st.thick, 0.1, 100.0, 0.5, 200.0);
                        ui.end_row();
                        ui.checkbox(&mut st.change_len, crate::i18n::t("Boya ekle / çıkar (mm)"));
                        drag(ui, &mut st.len_delta, -10000.0, 10000.0, 1.0, 200.0);
                        ui.end_row();
                        ui.checkbox(&mut st.change_qty, crate::i18n::t("Adetleri çarp"));
                        drag_int(ui, &mut st.qty_mult, 1, 1000, 200.0);
                        ui.end_row();
                    });
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if btn_primary(ui, crate::i18n::t("Uygula")).clicked() {
                        apply = true;
                    }
                    if btn(ui, crate::i18n::t("İptal")).clicked() {
                        cancel = true;
                    }
                });
            });
            if apply || cancel || resp.backdrop_response.clicked() {
                app.modal = Modal::None;
                if apply {
                    app.apply_bulk_edit(&st);
                }
            } else {
                app.modal = Modal::BulkEdit { state: st };
            }
        }
        Modal::ReportInfo { state } => {
            let mut st = state.clone();
            let mut ok: Option<bool> = None;
            let resp = egui::Modal::new(Id::new("modal_reportinfo")).show(ctx, |ui| {
                ui.set_width(560.0);
                ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Firma ve müşteri bilgileri")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Firma ve müşteri bilgileri")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Firma ve müşteri bilgileri")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Firma ve müşteri bilgileri")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Firma ve müşteri bilgileri")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Firma ve müşteri bilgileri")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Firma ve müşteri bilgileri")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                    ui.label(RichText::new(crate::i18n::t("Firma ve müşteri bilgileri")).strong().size(16.0).color(theme::TEXT()));
=======
                    ui.label(RichText::new(crate::i18n::t("Firma ve müşteri bilgileri")).strong().size(16.0).color(theme::TEXT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    ui.add_space(6.0);
                    q_section(ui, crate::i18n::t("FİRMAM"), |ui| {
                        form_field(ui, crate::i18n::t("Firma adı"), &mut st.company, 490.0, 24.0);
                        form_field(ui, crate::i18n::t("Adres"), &mut st.company_address, 490.0, 52.0);
                        ui.horizontal(|ui| {
                            form_field(ui, "Telefon", &mut st.company_phone, 225.0, 24.0);
                            form_field(ui, "E-posta", &mut st.company_email, 225.0, 24.0);
                        });
                        form_field(ui, crate::i18n::t("Hazırlayan (ad soyad)"), &mut st.prepared_by, 490.0, 24.0);
                        ui.horizontal(|ui| {
                            form_field(ui, crate::i18n::t("Logo dosyası (PNG / JPG)"), &mut st.logo_path, 380.0, 24.0);
                            if btn(ui, crate::i18n::t("Seç…")).clicked() {
                                if let Some(p) = rfd::FileDialog::new()
                                    .add_filter(crate::i18n::t("Görsel (*.png;*.jpg;*.jpeg;*.bmp)"), &["png", "jpg", "jpeg", "bmp"])
                                    .set_title(crate::i18n::t("Logo seç"))
                                    .pick_file()
                                {
                                    st.logo_path = p.to_string_lossy().into_owned();
                                }
                            }
                        });
                    });
                    ui.add_space(8.0);
                    q_section(ui, crate::i18n::t("MÜŞTERİ VE İŞ"), |ui| {
                        form_field(ui, crate::i18n::t("Müşteri adı"), &mut st.customer, 490.0, 24.0);
                        ui.horizontal(|ui| {
                            form_field(ui, "Telefon", &mut st.customer_phone, 225.0, 24.0);
                            form_field(ui, "E-posta", &mut st.customer_email, 225.0, 24.0);
                        });
                        form_field(ui, crate::i18n::t("İş emri / sipariş no"), &mut st.job_no, 490.0, 24.0);
                        form_field(ui, crate::i18n::t("Not (raporlarda görünür)"), &mut st.note, 490.0, 56.0);
                    });
                });
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if btn_primary(ui, crate::i18n::t("Tamam")).clicked() {
                        ok = Some(true);
                    }
                    if btn(ui, crate::i18n::t("İptal")).clicked() {
                        ok = Some(false);
                    }
                });
            });
            if ok.is_none() && resp.backdrop_response.clicked() {
                app.modal = Modal::None;
            }
            if let Some(o) = ok {
                app.modal = Modal::None;
                if o {
                    app.apply_report_info(st);
                }
            } else {
                app.modal = Modal::ReportInfo { state: st };
            }
        }
        Modal::AskDup {
            name,
            add_qty,
            index,
            existing_qty,
            new_part,
        } => {
            let mut choice: Option<bool> = None;
            let mut cancel = false;
            let resp = egui::Modal::new(Id::new("modal_askdup")).show(ctx, |ui| {
                ui.set_min_width(440.0);
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Aynı parça")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Aynı parça")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Aynı parça")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Aynı parça")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Aynı parça")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Aynı parça")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Aynı parça")).strong().size(16.0).color(theme::TEXT()));
=======
<<<<<<< HEAD
                ui.label(RichText::new(crate::i18n::t("Aynı parça")).strong().size(16.0).color(theme::TEXT()));
=======
                ui.label(RichText::new(crate::i18n::t("Aynı parça")).strong().size(16.0).color(theme::TEXT));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                ui.add_space(8.0);
                ui.label(
                    RichText::new(                        crate::tfmt!("\"{name}\" aynı ölçüyle listede zaten var ({existing_qty} adet).\n\nEvet: adedi {add_qty} artır\nHayır: ayrı satır olarak ekle\nİptal: vazgeç", "\"{name}\" is already in the list with the same size ({existing_qty} pcs).\n\nYes: increase quantity by {add_qty}\nNo: add as a separate row\nCancel: discard"
                    ))
                    .size(13.0)
<<<<<<< HEAD
                    .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                    .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                    .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                    .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                    .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                    .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                    .color(theme::TEXT_2()),
=======
<<<<<<< HEAD
                    .color(theme::TEXT_2()),
=======
                    .color(theme::TEXT_2),
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                );
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if btn_primary(ui, crate::i18n::t("Evet: adedi artır")).clicked() {
                        choice = Some(true);
                    }
                    if btn(ui, crate::i18n::t("Hayır: ayrı satır")).clicked() {
                        choice = Some(false);
                    }
                    if btn(ui, crate::i18n::t("İptal")).clicked() {
                        cancel = true;
                    }
                });
            });
            if choice.is_none() && !cancel && resp.backdrop_response.clicked() {
                app.modal = Modal::None;
            }
            if choice.is_none() && !cancel && ctx.input(|i| i.key_pressed(Key::Escape)) {
                app.modal = Modal::None;
            }
            if cancel {
                app.modal = Modal::None;
            } else if let Some(c) = choice {
                app.modal = Modal::None;
                if c {
                    app.confirm_dup_yes(index, add_qty, name);
                } else {
                    app.confirm_dup_no(new_part, name);
                }
            }
        }
    }
}

fn form_field(ui: &mut egui::Ui, cap: impl Into<String>, val: &mut String, w: f32, h: f32) {
    ui.vertical(|ui| {
<<<<<<< HEAD
        ui.label(RichText::new(cap).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
        ui.label(RichText::new(cap).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
        ui.label(RichText::new(cap).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
        ui.label(RichText::new(cap).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
        ui.label(RichText::new(cap).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
        ui.label(RichText::new(cap).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
        ui.label(RichText::new(cap).size(11.5).color(theme::MUTED()));
=======
<<<<<<< HEAD
        ui.label(RichText::new(cap).size(11.5).color(theme::MUTED()));
=======
        ui.label(RichText::new(cap).size(11.5).color(theme::MUTED));
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        if h > 30.0 {
            text_field_ml(ui, val, w, h);
        } else {
            text_field(ui, val, w);
        }
    });
}
