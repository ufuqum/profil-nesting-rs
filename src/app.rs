//! Uygulama durumu ve eylemler — C# MainForm'ın iş mantığı karşılığı (arayüz egui'de).

use crate::engine;
use crate::excel;
use crate::fmt::{fmt_n, norm, parse_num};
use crate::models::{NestSettings, PartItem, ReportInfo, StockSetting};
use crate::pdf;
use crate::project::{self, ProjectData};
use crate::quote::{self, QuoteInfo, QuoteResult};
use crate::render;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Parts,
    Plan,
    Summary,
    Quote,
    About,
}

/// Onay/pencere sonrasında yürütülecek eylem.
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub enum Action {
    #[default]
    None,
    /// Bekleyen eylemi kaydetmeden yürüt (onay diyaloğunda "Hayır")
    Proceed,
    Exit,
    /// Kaydet, olursa bekleyen eylemi yürüt
    SaveThenExit,
    NewProject,
    Open(PathBuf),
    Save,
    ClearParts,
    ImportParts { replace: bool },
    ExportQuotePdf,
    ExportCutSheet,
    ExportLabels,
    ExportExcel,
    ExportCsv,
    LoadSample,
    AutoKg(f64),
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
    /// Yeni sürümü (varsa) indirmeyi arka planda başlatır; bkz. `update_result`.
    DownloadUpdate,
    /// İndirilmiş güncellemeyi uygula ve yeniden başlat (bkz. `update_ready_exe`).
    ApplyUpdate,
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

#[derive(Debug, Clone, Default)]
pub struct BulkEditState {
    pub change_type: bool,
    pub change_thick: bool,
    pub change_len: bool,
    pub change_qty: bool,
    pub type_text: String,
    pub thick: f64,
    pub len_delta: f64,
    pub qty_mult: i32,
}

#[derive(Debug, Clone, Default)]
pub struct ReportInfoState {
    pub company: String,
    pub company_address: String,
    pub company_phone: String,
    pub company_email: String,
    pub prepared_by: String,
    pub logo_path: String,
    pub customer: String,
    pub customer_phone: String,
    pub customer_email: String,
    pub job_no: String,
    pub note: String,
}

impl ReportInfoState {
    pub fn from_info(r: &ReportInfo) -> Self {
        Self {
            company: r.company.clone(),
            company_address: r.company_address.clone(),
            company_phone: r.company_phone.clone(),
            company_email: r.company_email.clone(),
            prepared_by: r.prepared_by.clone(),
            logo_path: r.logo_path.clone(),
            customer: r.customer.clone(),
            customer_phone: r.customer_phone.clone(),
            customer_email: r.customer_email.clone(),
            job_no: r.job_no.clone(),
            note: r.note.clone(),
        }
    }
    pub fn to_info(&self) -> ReportInfo {
        ReportInfo {
            company: self.company.trim().to_string(),
            company_address: self.company_address.trim().to_string(),
            company_phone: self.company_phone.trim().to_string(),
            company_email: self.company_email.trim().to_string(),
            prepared_by: self.prepared_by.trim().to_string(),
            logo_path: self.logo_path.trim().to_string(),
            customer: self.customer.trim().to_string(),
            customer_phone: self.customer_phone.trim().to_string(),
            customer_email: self.customer_email.trim().to_string(),
            job_no: self.job_no.trim().to_string(),
            note: self.note.trim().to_string(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub enum Modal {
    #[default]
    None,
    /// Bilgi / hata mesajı (MessageBox karşılığı)
    Info { title: String, msg: String },
    /// Evet = eylemi çalıştır, Hayır (varsa) = ikinci eylem, İptal = kapat
    Confirm { title: String, msg: String, yes: Action, no: Option<Action> },
    /// Çökme kurtarma
    Recover { data: ProjectData },
    /// Seçili satırları toplu düzenle
    BulkEdit { state: BulkEditState },
    /// Firma / müşteri bilgileri
    ReportInfo { state: ReportInfoState },
    /// Aynı parça ekleme sorusu (Evet: adedi artır, Hayır: ayrı satır, İptal)
    AskDup { name: String, add_qty: i32, index: usize, existing_qty: i32, new_part: PartItem },
}

pub const TYPE_PRESETS: [&str; 11] = [
    "20x10", "20x20", "30x20", "30x30", "40x20", "40x40", "50x30", "50x50", "60x40", "80x80", "100x100",
];

pub struct App {
    // ---- veri
    pub parts: Vec<PartItem>,
    pub stocks: Vec<StockSetting>,
    pub report: ReportInfo,
    pub quote: QuoteInfo,
    pub settings: NestSettings,
    pub results: Vec<GroupResultRaw>,

    // ---- arayüz durumu
    pub page: Page,
    pub status: String,
<<<<<<< HEAD
    /// `status` en son ne zaman değiştirildi (durum çubuğu metnini bir süre
    /// sonra donuklaştırmak için; metin asla silinmez, yalnız rengi solar).
    pub status_set_at: Instant,
=======
<<<<<<< HEAD
    /// `status` en son ne zaman değiştirildi (durum çubuğu metnini bir süre
    /// sonra donuklaştırmak için; metin asla silinmez, yalnız rengi solar).
    pub status_set_at: Instant,
=======
<<<<<<< HEAD
    /// `status` en son ne zaman değiştirildi (durum çubuğu metnini bir süre
    /// sonra donuklaştırmak için; metin asla silinmez, yalnız rengi solar).
    pub status_set_at: Instant,
=======
<<<<<<< HEAD
    /// `status` en son ne zaman değiştirildi (durum çubuğu metnini bir süre
    /// sonra donuklaştırmak için; metin asla silinmez, yalnız rengi solar).
    pub status_set_at: Instant,
=======
<<<<<<< HEAD
    /// `status` en son ne zaman değiştirildi (durum çubuğu metnini bir süre
    /// sonra donuklaştırmak için; metin asla silinmez, yalnız rengi solar).
    pub status_set_at: Instant,
=======
<<<<<<< HEAD
    /// `status` en son ne zaman değiştirildi (durum çubuğu metnini bir süre
    /// sonra donuklaştırmak için; metin asla silinmez, yalnız rengi solar).
    pub status_set_at: Instant,
=======
<<<<<<< HEAD
    /// `status` en son ne zaman değiştirildi (durum çubuğu metnini bir süre
    /// sonra donuklaştırmak için; metin asla silinmez, yalnız rengi solar).
    pub status_set_at: Instant,
=======
<<<<<<< HEAD
    /// `status` en son ne zaman değiştirildi (durum çubuğu metnini bir süre
    /// sonra donuklaştırmak için; metin asla silinmez, yalnız rengi solar).
    pub status_set_at: Instant,
=======
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
    pub dirty: bool,
    pub current_file: Option<PathBuf>,
    pub selected: std::collections::BTreeSet<usize>,
    pub plan_filter: usize,
    pub exit_requested: bool,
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
    /// Parça listesi arama kutusu (yalnız görünümü süzer; `parts`'ı değiştirmez).
    pub parts_filter: String,
    /// true ise bir sonraki karede `tick()` gerçek hesaplamayı yapar; bu
    /// karede arayüz bir dönen gösterge çizebilir (bkz. `tick()`).
    pub calc_pending: bool,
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

    // ---- parça girişi
    pub entry_name: String,
    pub entry_type: String,
    pub entry_thick: f64,
    /// BOY alanı (serbest metin): "1200", "1.200", "1200x4", "A1 1200 4" kabul edilir.
    pub entry_len_text: String,
    pub entry_qty: i32,
    pub bulk_open: bool,
    pub bulk_text: String,
    /// En son eklenen / değiştirilen satır (tablo vurgusu + otomatik kaydırma)
    pub last_added: Option<usize>,
    /// Bir kez true: son eklenen satra kaydır, sonra kapatılır.
    pub scroll_to_last: bool,
    /// Bir kez true: hızlı girişteki ad alanına odak ver (çift tıklama akışı).
    pub focus_entry: bool,

    // ---- geri al / yinele
    undo: Vec<String>,
    redo: Vec<String>,
    snap_current: String,
    pending_snap: Option<Instant>,
    restoring: bool,

    // ---- teklif
    pub quote_result: QuoteResult,
    pub vat_text: String,
    pub withholding_text: String,
    pub manual_total_text: String,
    pub round_to_text: String,

    // ---- içe aktarım bekleyenleri
    import_pending: Option<Vec<PartItem>>,

    // ---- zamanlayıcılar / kalıcılık
    last_autosave: Instant,
    pub recent: Vec<PathBuf>,
    pub modal: Modal,
    pending_action: Option<Action>,
    recovery_prompted: bool,

    // ---- güncelleme kontrolü (GitHub releases)
    pub update_rx: Option<std::sync::mpsc::Receiver<Result<crate::update::ReleaseInfo, String>>>,
    pub update_result: Option<Result<crate::update::ReleaseInfo, String>>,
    pub update_checking: bool,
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
    // ---- güncelleme indirme (uygulama içinden "indir ve kur")
    pub update_download_rx: Option<std::sync::mpsc::Receiver<Result<std::path::PathBuf, String>>>,
    pub update_downloading: bool,
    /// İndirilmiş, henüz uygulanmamış (eskinin üzerine yazılmamış) yeni exe.
    pub update_ready_exe: Option<std::path::PathBuf>,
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

// GroupResult'a UI içinde doğrudan erişilir; takma ad yalnız okunabilirlik içindir.
type GroupResultRaw = crate::models::GroupResult;

fn autosave_path() -> PathBuf {
    let mut p = quote::data_dir();
    p.push("autosave.pnest");
    p
}

fn recent_path() -> PathBuf {
    let mut p = quote::data_dir();
    p.push("recent.txt");
    p
}

/// Dışa açılan dosyayı sistemle ilişkili programla açar (C# OpenFile karşılığı).
pub fn open_file_external(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}

fn safe_file_name(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(*c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect()
}

impl App {
    pub fn new() -> Self {
        crate::i18n::load_prefs();
        let report = quote::company_profile::load();
        let quote_info = quote::quote_defaults::load();
        let vat_text = crate::fmt::fmt_n(quote_info.vat_pct);
        let withholding_text = if quote_info.withholding.is_empty() {
            crate::i18n::t("Yok").to_string()
        } else {
            quote_info.withholding.clone()
        };
        let manual_total_text = if quote_info.manual_total != 0.0 {
            crate::fmt::fmt_n(quote_info.manual_total)
        } else {
            String::new()
        };
        let round_to_text = crate::fmt::fmt_n(quote_info.round_to);
        let mut app = Self {
            parts: Vec::new(),
            stocks: Vec::new(),
            report,
            quote: quote_info,
            settings: NestSettings::default(),
            results: Vec::new(),
            page: Page::Parts,
            status: crate::i18n::t("Hazır").into(),
<<<<<<< HEAD
            status_set_at: Instant::now(),
=======
<<<<<<< HEAD
            status_set_at: Instant::now(),
=======
<<<<<<< HEAD
            status_set_at: Instant::now(),
=======
<<<<<<< HEAD
            status_set_at: Instant::now(),
=======
<<<<<<< HEAD
            status_set_at: Instant::now(),
=======
<<<<<<< HEAD
            status_set_at: Instant::now(),
=======
<<<<<<< HEAD
            status_set_at: Instant::now(),
=======
<<<<<<< HEAD
            status_set_at: Instant::now(),
=======
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            dirty: false,
            current_file: None,
            selected: Default::default(),
            plan_filter: 0,
            exit_requested: false,
<<<<<<< HEAD
            parts_filter: String::new(),
            calc_pending: false,
=======
<<<<<<< HEAD
            parts_filter: String::new(),
            calc_pending: false,
=======
<<<<<<< HEAD
            parts_filter: String::new(),
            calc_pending: false,
=======
<<<<<<< HEAD
            parts_filter: String::new(),
            calc_pending: false,
=======
<<<<<<< HEAD
            parts_filter: String::new(),
            calc_pending: false,
=======
<<<<<<< HEAD
            parts_filter: String::new(),
            calc_pending: false,
=======
<<<<<<< HEAD
            parts_filter: String::new(),
            calc_pending: false,
=======
<<<<<<< HEAD
            parts_filter: String::new(),
            calc_pending: false,
=======
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            entry_name: String::new(),
            entry_type: TYPE_PRESETS[0].to_string(),
            entry_thick: 2.0,
            entry_len_text: String::new(),
            entry_qty: 1,
            bulk_open: false,
            bulk_text: String::new(),
            last_added: None,
            scroll_to_last: false,
            focus_entry: false,
            undo: Vec::new(),
            redo: Vec::new(),
            snap_current: String::new(),
            pending_snap: None,
            restoring: false,
            quote_result: QuoteResult::default(),
            vat_text,
            withholding_text,
            manual_total_text,
            round_to_text,
            import_pending: None,
            last_autosave: Instant::now(),
            recent: Self::load_recent(),
            modal: Modal::None,
            pending_action: None,
            recovery_prompted: false,
            update_rx: Some(crate::update::spawn_check()),
            update_result: None,
            update_checking: true,
<<<<<<< HEAD
            update_download_rx: None,
            update_downloading: false,
            update_ready_exe: None,
=======
<<<<<<< HEAD
            update_download_rx: None,
            update_downloading: false,
            update_ready_exe: None,
=======
<<<<<<< HEAD
            update_download_rx: None,
            update_downloading: false,
            update_ready_exe: None,
=======
<<<<<<< HEAD
            update_download_rx: None,
            update_downloading: false,
            update_ready_exe: None,
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        };
        app.snap_current = app.snapshot();
        app.load_sample();
        app.dirty = false;
        app
    }

    // ------------------------------------------------------------ durum
    pub fn set_status(&mut self, s: impl Into<String>) {
        self.status = s.into();
<<<<<<< HEAD
        self.status_set_at = Instant::now();
=======
<<<<<<< HEAD
        self.status_set_at = Instant::now();
=======
<<<<<<< HEAD
        self.status_set_at = Instant::now();
=======
<<<<<<< HEAD
        self.status_set_at = Instant::now();
=======
<<<<<<< HEAD
        self.status_set_at = Instant::now();
=======
<<<<<<< HEAD
        self.status_set_at = Instant::now();
=======
<<<<<<< HEAD
        self.status_set_at = Instant::now();
=======
<<<<<<< HEAD
        self.status_set_at = Instant::now();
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

    pub fn mark_dirty(&mut self) {
        if self.restoring {
            return;
        }
        self.pending_snap = Some(Instant::now());
        if !self.dirty {
            self.dirty = true;
        }
    }

    pub fn title(&self) -> String {
        let name = self
            .current_file
            .as_ref()
            .map(|f| f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
            .unwrap_or_else(|| crate::i18n::t("Adsız proje").into());
        format!("{}{} – Profil Nesting", name, if self.dirty { " *" } else { "" })
    }

    // ------------------------------------------------------------ anlık görüntü (geri al)
    fn snapshot(&self) -> String {
        project::to_json(&ProjectData {
            parts: self.parts.clone(),
            stocks: self.stocks.clone(),
            ..Default::default()
        })
    }

    fn commit_snapshot(&mut self) {
        let now = self.snapshot();
        if now == self.snap_current {
            return;
        }
        self.undo.push(self.snap_current.clone());
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.snap_current = now;
    }

    fn restore_snapshot(&mut self, json: &str) {
        self.restoring = true;
        let d = project::from_json(json);
        self.parts = d.parts;
        self.stocks = d.stocks;
        self.restoring = false;
        self.results.clear();
        self.selected.clear();
        self.mark_dirty();
    }

    pub fn undo(&mut self) {
        self.pending_snap = None;
        self.commit_snapshot();
        if self.undo.is_empty() {
            self.set_status(crate::i18n::t("Geri alınacak işlem yok."));
            return;
        }
        let snap = self.undo.pop().unwrap();
        self.redo.push(self.snap_current.clone());
        self.snap_current = snap.clone();
        self.restore_snapshot(&snap);
        self.set_status(crate::i18n::t("Geri alındı."));
    }

    pub fn redo(&mut self) {
        self.pending_snap = None;
        self.commit_snapshot();
        if self.redo.is_empty() {
            self.set_status(crate::i18n::t("Yinelenecek işlem yok."));
            return;
        }
        let snap = self.redo.pop().unwrap();
        self.undo.push(self.snap_current.clone());
        self.snap_current = snap.clone();
        self.restore_snapshot(&snap);
        self.set_status(crate::tfmt!("Yinelendi.", "Redone."));
    }

    pub fn reset_undo(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.snap_current = self.snapshot();
        self.pending_snap = None;
    }

    // ------------------------------------------------------------ yardımcılar
    pub fn known_types(&self) -> Vec<String> {
        let mut list: Vec<String> = TYPE_PRESETS.iter().map(|s| s.to_string()).collect();
        for t in self.parts.iter().map(|p| p.profile_type.trim().to_string()).filter(|t| !t.is_empty()) {
            if !list.iter().any(|x| norm(x) == norm(&t)) {
                list.push(t);
            }
        }
        list
    }

    /// Otomatik parça adı (P1, P2, …). Canlı önizlemede de kullanılır.
    pub fn auto_name(&self) -> String {
        let mut i = self.parts.len() + 1;
        while self.parts.iter().any(|p| p.name.eq_ignore_ascii_case(&format!("P{i}"))) {
            i += 1;
        }
        format!("P{i}")
    }

    fn next_name(name: &str) -> String {
        let chars: Vec<char> = name.chars().collect();
        let mut digits_start = chars.len();
        for (i, c) in chars.iter().enumerate().rev() {
            if c.is_ascii_digit() {
                digits_start = i;
            } else {
                break;
            }
        }
        if digits_start == chars.len() {
            return name.to_string();
        }
        let num_str: String = chars[digits_start..].iter().collect();
        let prefix: String = chars[..digits_start].iter().collect();
        match num_str.parse::<u64>() {
            Ok(n) => format!("{prefix}{:0width$}", n + 1, width = num_str.len()),
            Err(_) => name.to_string(),
        }
    }

    // ------------------------------------------------------------ parça ekleme

    /// Türkçe binlik ayracı noktalarını metinden temizler: "1.200" → "1200",
    /// "1.234.500" → "1234500", "1.200x4" → "1200x4". Ondalık yazımlar korunur
    /// (noktadan sonra tam 3 rakam gelmiyorsa nokta ondalıktır: "850.5" olduğu gibi kalır).
    fn strip_thousands_in_text(t: &str) -> String {
        crate::fmt::strip_thousands(t)
    }

    /// BOY alanının akıllı çözümlemesi. Kabul edilen yazımlar:
    ///   "1200"  •  "1.200"  •  "1200,5"  •  "1200x4"  •  "1.200x4"  •  "850*6"  •  "A1 1200 4"  •  "Kapak;850;6"
    /// Döndürür: (boy, ad_override, adet_override).
    pub fn parse_len_text(raw: &str) -> Option<(f64, Option<String>, Option<i32>)> {
        let t = raw.trim();
        if t.is_empty() {
            return None;
        }
        // Türkçe binlik ayraçları temizle, sonra düz sayı dene — adet alanına dokunma
        let cleaned = Self::strip_thousands_in_text(t);
        if let Some(v) = parse_num(&cleaned) {
            return Some((v, None, None));
        }
        // serbest satır: "1200x4", "A1 1200 4", "Kapak;850;6" …
        let (name, len, qty) = crate::parser::try_parse_line(&cleaned)?;
        if len <= 0.0 {
            return None;
        }
        let name_ovr = if name.is_empty() { None } else { Some(name) };
        let qty_ovr = if qty == 1 && name_ovr.is_none() { None } else { Some(qty) };
        Some((len, name_ovr, qty_ovr))
    }

    pub fn add_entry(&mut self) {
        let type_str = self.entry_type.trim().to_string();
        if type_str.is_empty() {
            self.modal = Modal::Info {
                title: crate::i18n::t("Eksik bilgi").into(),
                msg: crate::i18n::t("Profil cinsini yazın (ör. 20x10). Boş bırakırsanız en son kullanılan cins kullanılır.").into(),
            };
            return;
        }
        let raw = self.entry_len_text.clone();
        let Some((len, name_ovr, qty_ovr)) = Self::parse_len_text(&raw) else {
            self.modal = Modal::Info {
                title: crate::i18n::t("Eksik bilgi").into(),
                msg: crate::i18n::t("Boy girin. Örnekler:  1200  •  1.200  •  1200x4  •  A1 1200 4").into(),
            };
            return;
        };
        if len <= 0.0 {
            self.modal = Modal::Info {
                title: crate::i18n::t("Eksik bilgi").into(),
                msg: crate::i18n::t("Boy 0'dan büyük olmalı.").into(),
            };
            return;
        }
        if let Some(q) = qty_ovr {
            // "1200x4" yazıldıysa adet alanı da güncellensin (görünür geri bildirim)
            self.entry_qty = q.clamp(1, 100000);
        }
        let qty = self.entry_qty;

        let mut name = match &name_ovr {
            Some(n) => n.clone(),
            None => self.entry_name.trim().to_string(),
        };
        let name_was_auto = name.is_empty();
        if name_was_auto {
            name = self.auto_name();
        }
        let th = self.entry_thick;

        let dup_idx = self.parts.iter().position(|p| {
            p.name.trim().eq_ignore_ascii_case(&name)
                && norm(&p.profile_type) == norm(&type_str)
                && (p.thickness - th).abs() < 1e-9
                && (p.length - len).abs() < 1e-9
        });
        if let Some(idx) = dup_idx {
            let existing_qty = self.parts[idx].qty;
            let new_part = PartItem {
                name: name.clone(),
                profile_type: type_str,
                thickness: th,
                length: len,
                qty,
            };
            self.modal = Modal::AskDup {
                name: name.clone(),
                add_qty: qty,
                index: idx,
                existing_qty,
                new_part,
            };
            return;
        }

        self.parts.push(PartItem {
            name: name.clone(),
            profile_type: type_str.clone(),
            thickness: th,
            length: len,
            qty,
        });
        self.mark_dirty();
        // hızlı akış için: boy temizle, ad boşsa boş kalsın (sonraki parça da otomatik adlansın)
        self.entry_len_text.clear();
        if name_was_auto && name_ovr.is_none() {
            self.entry_name.clear();
        } else {
            self.entry_name = Self::next_name(&name);
        }
        self.last_added = Some(self.parts.len() - 1);
        self.scroll_to_last = true;
        self.set_status(crate::tfmt!(
            "Eklendi: {}  {}  {} mm  {} mm × {}",
            "Added: {}  {}  {} mm  {} mm × {}",
            name,
            type_str,
            fmt_n(th),
            fmt_n(len),
            qty
        ));
    }

    pub fn confirm_dup_yes(&mut self, index: usize, add_qty: i32, name: String) {
        if let Some(p) = self.parts.get_mut(index) {
<<<<<<< HEAD
            p.qty += add_qty;
=======
<<<<<<< HEAD
            p.qty += add_qty;
=======
<<<<<<< HEAD
            p.qty += add_qty;
=======
<<<<<<< HEAD
            p.qty += add_qty;
=======
<<<<<<< HEAD
            // H3: birleştirme sonrası adet üst sınırda kalır (200.000'i aşmasın).
            p.qty = (p.qty + add_qty).min(crate::models::QTY_MAX);
=======
<<<<<<< HEAD
            // H3: birleştirme sonrası adet üst sınırda kalır (200.000'i aşmasın).
            p.qty = (p.qty + add_qty).min(crate::models::QTY_MAX);
=======
            p.qty += add_qty;
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            self.entry_name = Self::next_name(&name);
            let q = p.qty;
            self.set_status(crate::tfmt!("{name}: adet {q} oldu.", "{name}: quantity set to {q}."));
        }
        self.entry_len_text.clear();
        self.last_added = Some(index);
        self.scroll_to_last = true;
        self.mark_dirty();
    }

    pub fn confirm_dup_no(&mut self, new_part: PartItem, name: String) {
        self.parts.push(new_part);
        self.last_added = Some(self.parts.len() - 1);
        self.scroll_to_last = true;
        self.entry_name = Self::next_name(&name);
        self.entry_len_text.clear();
        self.mark_dirty();
        self.set_status(crate::i18n::t("Parça ayrı satır olarak eklendi."));
    }

    /// Satırı hızlı giriş formuna yükler (çift tıklama ile “tekrar ekle” akışı).
    pub fn load_row_to_entry(&mut self, i: usize) {
        if let Some(p) = self.parts.get(i) {
            self.entry_name = p.name.clone();
            self.entry_type = p.profile_type.clone();
            self.entry_thick = p.thickness;
            self.entry_len_text = fmt_n(p.length);
            self.entry_qty = p.qty;
            // odak, boy alanına geçsin — kullanıcı boyu düzeltip Enter'la ekler
            self.focus_entry = true;
            self.set_status(                crate::tfmt!("\"{}\" hızlı giriş formuna yüklendi. Değiştirip Enter ile ekleyebilirsiniz.", "\"{}\" loaded into the quick entry form. Edit it and press Enter to add.",
                p.name
            ));
        }
    }

    /// Toplu giriş metninden parça ekler (C# AddFromText karşılığı).
    pub fn add_from_text(&mut self, text: &str) {
        let type_str = self.entry_type.trim().to_string();
        let thick = self.entry_thick;
        let mut added = 0;
        let mut skipped = 0;
        for raw in text.split(['\r', '\n']) {
            if raw.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = raw.split('\t').collect();
            // Tam satır: Ad, Profil, Kalınlık, Boy, Adet
            if cols.len() >= 5 {
                if let (Some(th), Some(len), Some(q)) = (parse_num(cols[2]), parse_num(cols[3]), parse_num(cols[4])) {
                    if len > 0.0 && q >= 1.0 {
                        let name = if cols[0].trim().is_empty() { self.auto_name() } else { cols[0].trim().to_string() };
                        self.parts.push(PartItem {
                            name,
                            profile_type: cols[1].trim().to_string(),
                            thickness: th,
                            length: len,
<<<<<<< HEAD
                            qty: q.round() as i32,
=======
<<<<<<< HEAD
                            qty: q.round() as i32,
=======
<<<<<<< HEAD
                            qty: q.round() as i32,
=======
<<<<<<< HEAD
                            qty: q.round() as i32,
=======
<<<<<<< HEAD
                            // H3: sekmeyle yapıştırılan tam satırlarda da adet sınırlı.
                            qty: (q.round().min(crate::models::QTY_MAX as f64)) as i32,
=======
<<<<<<< HEAD
                            // H3: sekmeyle yapıştırılan tam satırlarda da adet sınırlı.
                            qty: (q.round().min(crate::models::QTY_MAX as f64)) as i32,
=======
                            qty: q.round() as i32,
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                        });
                        added += 1;
                        continue;
                    }
                }
            }
            if let Some((name, len, qty)) = crate::parser::try_parse_line(raw) {
                if type_str.is_empty() {
                    skipped += 1;
                    continue;
                }
                let name = if name.is_empty() { self.auto_name() } else { name };
                self.parts.push(PartItem {
                    name,
                    profile_type: type_str.clone(),
                    thickness: thick,
                    length: len,
                    qty,
                });
                added += 1;
            } else {
                skipped += 1;
            }
        }
        if added > 0 {
            self.mark_dirty();
            self.last_added = Some(self.parts.len() - 1);
            self.scroll_to_last = true;
        }
        self.set_status(            crate::tfmt!("{added} satır eklendi{}", "{added} rows added{}",
            if skipped > 0 { crate::tfmt!(", {skipped} satır anlaşılamadı/atlandı.", ", {skipped} rows skipped/unparsed.") } else { ".".to_string() }
        ));
    }

    pub fn paste_from_clipboard(&mut self) {
        match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
            Ok(text) => {
                if text.trim().is_empty() {
                    self.set_status(crate::i18n::t("Panoda metin yok."));
                    return;
                }
                self.add_from_text(&text);
            }
            Err(_) => self.set_status(crate::i18n::t("Panoya erişilemedi.")),
        }
    }

    // ------------------------------------------------------------ seçili satır eylemleri
    pub fn selected_rows(&self) -> Vec<usize> {
        self.selected.iter().cloned().collect()
    }

    pub fn duplicate_selected(&mut self) {
        let rows = self.selected_rows();
        let n = rows.len();
        let mut last: Option<usize> = None;
        for i in rows {
            let p = self.parts[i].clone();
            self.parts.push(PartItem {
                name: Self::next_name(&p.name),
                profile_type: p.profile_type,
                thickness: p.thickness,
                length: p.length,
                qty: p.qty,
            });
            last = Some(self.parts.len() - 1);
        }
        if n > 0 {
            self.mark_dirty();
            self.last_added = last;
            self.scroll_to_last = true;
        }
        self.set_status(crate::tfmt!("{n} satır çoğaltıldı.", "{n} rows duplicated."));
    }

    pub fn delete_selected(&mut self) {
        let rows = self.selected_rows();
        if rows.is_empty() {
            return;
        }
        let n = rows.len();
        for i in rows.into_iter().rev() {
            self.parts.remove(i);
        }
        self.selected.clear();
        self.mark_dirty();
        self.set_status(crate::tfmt!("{n} satır silindi.", "{n} rows deleted."));
    }

    /// Tek bir parça satırını siler (tablodaki × düğmesi).
    pub fn delete_row(&mut self, i: usize) {
        if i < self.parts.len() {
            let name = self.parts[i].name.clone();
            self.parts.remove(i);
            self.selected.clear();
            self.mark_dirty();
            self.set_status(crate::tfmt!("\"{name}\" satırı silindi.", "Row \"{name}\" deleted."));
        }
    }

    pub fn select_all(&mut self) {
        for i in 0..self.parts.len() {
            self.selected.insert(i);
        }
    }

    pub fn sort_parts(&mut self) {
        self.parts.sort_by(|a, b| {
            crate::fmt::cmp_ignore_case(&norm(&a.profile_type), &norm(&b.profile_type))
                .then(a.thickness.partial_cmp(&b.thickness).unwrap_or(std::cmp::Ordering::Equal))
                .then(b.length.partial_cmp(&a.length).unwrap_or(std::cmp::Ordering::Equal))
        });
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        self.mark_dirty();
        self.set_status(crate::i18n::t("Liste profil cinsi, kalınlık ve boya göre sıralandı."));
    }

    pub fn request_clear_parts(&mut self) {
        if self.parts.is_empty() {
            return;
        }
        self.modal = Modal::Confirm {
            title: crate::i18n::t("Temizle").into(),
            msg: crate::i18n::t("Tüm parçalar silinsin mi?").into(),
            yes: Action::ClearParts,
            no: None,
        };
    }

    pub fn clear_parts_confirmed(&mut self) {
        self.parts.clear();
        self.selected.clear();
        self.mark_dirty();
        self.set_status(crate::i18n::t("Tüm parçalar silindi."));
    }

    pub fn merge_duplicates(&mut self) {
        let mut seen: std::collections::HashMap<(String, String, u64, u64), usize> = Default::default();
        let mut result: Vec<PartItem> = Vec::new();
        let mut merged = 0;
        for p in self.parts.iter() {
            if !p.is_valid() {
                result.push(p.clone());
                continue;
            }
            let key = (
                p.name.trim().to_lowercase(),
                norm(&p.profile_type),
                (p.thickness * 1e6).round() as u64,
                (p.length * 1e6).round() as u64,
            );
            if let Some(first) = seen.get(&key) {
                result[*first].qty += p.qty;
                merged += 1;
            } else {
                seen.insert(key, result.len());
                result.push(p.clone());
            }
        }
        if merged == 0 {
            self.set_status(crate::i18n::t("Birleştirilecek aynı parça yok."));
            return;
        }
        self.parts = result;
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
<<<<<<< HEAD
        self.selected.clear();
=======
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        self.mark_dirty();
        self.set_status(crate::tfmt!("{merged} satır birleştirildi (adetler toplandı).", "{merged} rows merged (quantities summed)."));
    }

    pub fn apply_bulk_edit(&mut self, st: &BulkEditState) {
        let rows = self.selected_rows();
        if rows.is_empty() {
            self.set_status(crate::i18n::t("Önce tablodan düzenlenecek satırları seçin."));
            return;
        }
        if !st.change_type && !st.change_thick && !st.change_len && !st.change_qty {
            self.set_status(crate::i18n::t("Değiştirilecek bir alan işaretlenmedi."));
            return;
        }
        let mut changed = 0;
        for i in rows {
            let p = self.parts.get_mut(i).unwrap();
            if st.change_type && !st.type_text.trim().is_empty() {
                p.profile_type = st.type_text.trim().to_string();
            }
            if st.change_thick {
                p.thickness = st.thick;
            }
            if st.change_len {
                p.length = (p.length + st.len_delta).max(0.0);
            }
            if st.change_qty {
                p.qty = (p.qty * st.qty_mult).max(1);
            }
            changed += 1;
        }
        self.mark_dirty();
        self.set_status(crate::tfmt!("{changed} satır düzenlendi.", "{changed} rows edited."));
    }

    // ------------------------------------------------------------ ayarlar
    pub fn sync_stocks(&mut self) {
        let def = self.settings.default_stock_length;
        for p in self.parts.iter().filter(|p| p.is_valid()) {
            let key = norm(&p.profile_type);
            let exists = self
                .stocks
                .iter()
                .any(|s| norm(&s.profile_type) == key && (s.thickness - p.thickness).abs() < 1e-9);
            if !exists {
                self.stocks.push(StockSetting {
                    profile_type: p.profile_type.trim().to_string(),
                    thickness: p.thickness,
                    stock_length: def,
                    ..Default::default()
                });
            }
        }
    }

    pub fn auto_kg_per_meter(&mut self, density: f64) {
        self.sync_stocks();
        let mut filled = 0;
        let mut skipped = 0;
        for st in self.stocks.iter_mut() {
            if st.kg_per_meter > 0.0 {
                skipped += 1;
                continue;
            }
            let normed = norm(&st.profile_type);
            let dims: Vec<&str> = normed.split('x').collect();
            if dims.len() == 2 {
                if let (Some(w), Some(h)) = (parse_num(dims[0]), parse_num(dims[1])) {
                    if st.thickness > 0.0 && st.thickness * 2.0 < w.min(h) {
                        let area = 2.0 * st.thickness * (w + h - 2.0 * st.thickness); // mm² (kutu profil)
                        st.kg_per_meter = (area * density / 1000.0 * 1000.0).round() / 1000.0;
                        filled += 1;
                    }
                }
            }
        }
        self.mark_dirty();
        self.set_status(            crate::tfmt!("kg/m: {filled} satır hesaplandı{}, (Kutu profil varsayımı, köşe yarıçapı ihmal edilir.)", "kg/m: {filled} rows calculated{}, (Box-section assumption, corner radius ignored.)",
            if skipped > 0 { crate::tfmt!(", {skipped} satır dolu olduğu için atlandı", ", {skipped} rows skipped because kg/m was already filled") } else { String::new() }
        ));
    }

    // ------------------------------------------------------------ hesap
    pub fn calculate(&mut self, show_plan: bool, quiet: bool) -> bool {
        let valid: Vec<PartItem> = self.parts.iter().filter(|p| p.is_valid()).cloned().collect();
        let bad = self.parts.len() - valid.len();
        if valid.is_empty() {
            self.modal = Modal::Info {
                title: crate::i18n::t("Uyarı").into(),
                msg: crate::i18n::t("Hesaplanacak parça yok. Profil cinsi, kalınlık, boy ve adet değerlerini kontrol edin.").into(),
            };
            return false;
        }
        self.sync_stocks();
        let mut s = self.settings.clone();
        let mult = s.multiplier.max(1);
        s.multiplier = mult;
        let calc_parts: Vec<PartItem> = valid
            .iter()
            .map(|p| {
                let mut q = p.clone();
                if mult > 1 {
                    q.qty = p.qty * mult;
                }
                q
            })
            .collect();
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
        // H3: donma koruması — toplam parça adedi (üretim çarpanı dahil) üst
        // sınırın üstündeyse hesaplama hiç başlatılmaz ve kullanıcıya neden
        // gösterilir. Sınırın üstünde hesaplama arayüz iş parçacığını uzun süre kilitler.
        let total_pieces: i64 = calc_parts.iter().map(|p| p.qty as i64).sum();
        if total_pieces > crate::models::TOTAL_PIECES_MAX {
            self.modal = Modal::Info {
                title: crate::i18n::t("Uyarı").into(),
                msg: crate::tfmt!(
                    "Toplam parça adedi çok yüksek: {toplam} (üretim adedi çarpanı dahil). Hesaplama en fazla {sinir} adede kadar yapılabilir; bu sınırı aşan hesaplama arayüzü uzun süre kilitlenir. Adetleri veya üretim adedini düşürün.",
                    "Total part quantity is too high: {toplam} (including the production multiplier). Calculation supports at most {sinir} pieces; beyond that the UI would freeze for a long time. Reduce the quantities or the production multiplier.",
                    toplam = total_pieces,
                    sinir = crate::models::TOTAL_PIECES_MAX
                ),
            };
            return false;
        }
<<<<<<< HEAD
=======
=======
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        self.results = engine::run(&calc_parts, &self.stocks, &s);
        self.plan_filter = 0;

        let bars: usize = self.results.iter().map(|r| r.bar_count()).sum();
        let rej: usize = self.results.iter().map(|r| r.rejected.len()).sum();

        let mut notes: Vec<String> = Vec::new();
        if bad > 0 {
            notes.push(crate::tfmt!("{bad} hatalı satır hesaba katılmadı", "{bad} invalid rows ignored"));
        }
        if rej > 0 {
            notes.push(crate::tfmt!("UYARI: {rej} parça stok boyuna sığmadı!", "WARNING: {rej} parts do not fit any stock length!"));
        }
        self.set_status(            crate::tfmt!("{} grup, toplam {} Boy Profil.{}", "{} groups, {} stock bars in total.{}",
            self.results.len(),
            bars,
            if notes.is_empty() { String::new() } else { format!("  {}", notes.join("  •  ")) }
        ));

        if show_plan {
            self.page = Page::Plan;
        }
        if rej > 0 && !quiet {
            let mut names: Vec<String> = Vec::new();
            for r in &self.results {
                for x in &r.rejected {
                    let nm = format!("{} ({} mm)", x.name, fmt_n(x.length));
                    if !names.contains(&nm) {
                        names.push(nm);
                    }
                }
            }
            names.truncate(8);
            self.modal = Modal::Info {
                title: crate::i18n::t("Uyarı").into(),
                msg:                     crate::tfmt!("{rej} parça en uzun stok boyundan uzun olduğu için yerleştirilemedi:\n\n{}\n\nStok boyunu (veya Ek Boylar'ı) artırın ya da parça boyunu düzeltin.", "{rej} parts could not be placed because they exceed the longest stock length:\n\n{}\n\nIncrease the stock length (or Extra lengths) or fix the part lengths.",
                    names.join("\n")
                ),
            };
        }
        true
    }

    // ------------------------------------------------------------ proje dosyası
    fn collect_project(&self) -> ProjectData {
        ProjectData {
            parts: self.parts.clone(),
            stocks: self.stocks.clone(),
            settings: self.settings.clone(),
            report: self.report.clone(),
            quote: self.read_quote(),
        }
    }

    pub fn load_project_data(&mut self, d: ProjectData, path: Option<PathBuf>) {
        self.parts = d.parts;
        self.stocks = d.stocks;
        self.settings = d.settings;
        self.report = d.report;
        quote::company_profile::apply_to(&mut self.report);
        self.apply_quote(d.quote);
        self.results.clear();
        self.selected.clear();
        self.plan_filter = 0;
        self.reset_undo();
        self.current_file = path;
        self.dirty = false;
    }

    pub fn request_new_project(&mut self) {
<<<<<<< HEAD
        if self.dirty && !self.parts.is_empty() {
=======
<<<<<<< HEAD
        if self.dirty && !self.parts.is_empty() {
=======
<<<<<<< HEAD
        if self.dirty && !self.parts.is_empty() {
=======
<<<<<<< HEAD
        if self.dirty && !self.parts.is_empty() {
=======
<<<<<<< HEAD
        // O6: yalnız ayar/teklif değişikliği varsa ya da tüm parçalar silinmişse
        // de (liste boş ama proje kirli) kaydetme onayı sorulmalı.
        if self.dirty {
=======
<<<<<<< HEAD
        // O6: yalnız ayar/teklif değişikliği varsa ya da tüm parçalar silinmişse
        // de (liste boş ama proje kirli) kaydetme onayı sorulmalı.
        if self.dirty {
=======
        if self.dirty && !self.parts.is_empty() {
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            self.pending_action = Some(Action::NewProject);
            self.modal = Modal::Confirm {
                title: "Profil Nesting".into(),
                msg: crate::i18n::t("Kaydedilmemiş değişiklikler var. Kaydedilsin mi?").into(),
                yes: Action::SaveThenExit,
                no: Some(Action::Proceed),
            };
        } else {
            self.new_project_confirmed();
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
    /// Güncellemeyi uygulamadan (program kapanıp kendini yeni sürümle
    /// değiştirmeden) önce kaydedilmemiş değişiklik var mı diye sorar —
    /// aksi halde `apply_update_and_restart`'ın çağırdığı `std::process::exit`
    /// mevcut çalışmayı sessizce kaybettirirdi (bkz. `request_new_project`
    /// ile aynı desen).
    pub fn request_apply_update(&mut self) {
        if self.dirty && !self.parts.is_empty() {
            self.pending_action = Some(Action::ApplyUpdate);
            self.modal = Modal::Confirm {
                title: "Profil Nesting".into(),
                msg: crate::i18n::t("Kaydedilmemiş değişiklikler var. Güncellemeden önce kaydedilsin mi?").into(),
                yes: Action::SaveThenExit,
                no: Some(Action::Proceed),
            };
        } else {
            self.execute(Action::ApplyUpdate);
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
    pub fn new_project_confirmed(&mut self) {
        self.parts.clear();
        self.stocks.clear();
        self.report = quote::company_profile::load();
        self.apply_quote(quote::quote_defaults::load());
        self.results.clear();
        self.selected.clear();
        self.reset_undo();
        self.current_file = None;
        self.dirty = false;
        let _ = std::fs::remove_file(autosave_path());
        self.set_status(crate::i18n::t("Yeni proje."));
    }

    pub fn request_open(&mut self, path: Option<PathBuf>) {
        let path = match path {
            Some(p) => Some(p),
            None => rfd::FileDialog::new()
                .add_filter(crate::i18n::t("Nesting projesi (*.pnest)"), &["pnest"])
                .add_filter("JSON (*.json)", &["json"])
                .set_title(crate::i18n::t("Proje aç"))
                .pick_file(),
        };
        if let Some(p) = path {
<<<<<<< HEAD
            if self.dirty && !self.parts.is_empty() {
=======
<<<<<<< HEAD
            if self.dirty && !self.parts.is_empty() {
=======
<<<<<<< HEAD
            if self.dirty && !self.parts.is_empty() {
=======
<<<<<<< HEAD
            if self.dirty && !self.parts.is_empty() {
=======
<<<<<<< HEAD
            if self.dirty {
=======
<<<<<<< HEAD
            if self.dirty {
=======
            if self.dirty && !self.parts.is_empty() {
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                self.pending_action = Some(Action::Open(p));
                self.modal = Modal::Confirm {
                    title: "Profil Nesting".into(),
                    msg: crate::i18n::t("Kaydedilmemiş değişiklikler var. Kaydedilsin mi?").into(),
                    yes: Action::SaveThenExit,
                    no: Some(Action::Proceed),
                };
            } else {
                self.open_confirmed(&p);
            }
        }
    }

    pub fn open_confirmed(&mut self, path: &Path) {
        match project::load(path) {
            Ok(d) => {
                self.load_project_data(d, Some(path.to_path_buf()));
                self.add_recent(path);
                self.set_status(crate::tfmt!("Açıldı: {}", "Opened: {}", path.display()));
            }
            Err(e) => {
                self.modal = Modal::Info {
                    title: crate::i18n::t("Hata").into(),
                    msg: crate::tfmt!("Dosya açılamadı: {e}", "Could not open the file: {e}"),
                };
            }
        }
    }

    pub fn save_project(&mut self) -> bool {
        match self.current_file.clone() {
            Some(path) => self.write_project(&path),
            None => self.save_project_as(),
        }
    }

    pub fn save_project_as(&mut self) -> bool {
        let initial = self
            .current_file
            .as_ref()
            .and_then(|f| f.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "proje.pnest".into());
        let path = rfd::FileDialog::new()
            .add_filter(crate::i18n::t("Nesting projesi (*.pnest)"), &["pnest"])
            .set_file_name(&initial)
            .set_title(crate::i18n::t("Projeyi kaydet"))
            .save_file();
        match path {
            Some(p) => self.write_project(&p),
            None => false,
        }
    }

    fn write_project(&mut self, path: &Path) -> bool {
        match project::save(path, &self.collect_project()) {
            Ok(()) => {
                self.current_file = Some(path.to_path_buf());
                self.dirty = false;
                let _ = std::fs::remove_file(autosave_path());
                self.add_recent(path);
                self.set_status(crate::tfmt!("Kaydedildi: {}", "Saved: {}", path.display()));
                true
            }
            Err(e) => {
                self.modal = Modal::Info {
                    title: crate::i18n::t("Hata").into(),
                    msg: crate::tfmt!("Kaydedilemedi: {e}", "Could not save: {e}"),
                };
                false
            }
        }
    }

    // ------------------------------------------------------------ CSV / Excel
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
    /// "Kesim ayarları" bölmesindeki değerleri taşınabilir bir .json dosyasına
    /// kaydeder (birden fazla makinede/kullanıcıda aynı ayarları paylaşmak için;
    /// `.pnest` proje dosyasını ya da C# uyumluluğunu etkilemez).
    pub fn export_settings_profile_dialog(&mut self) {
        let path = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .set_file_name("kesim-ayarlari.json")
            .set_title(crate::i18n::t("Kesim ayarlarını dışa aktar"))
            .save_file();
        let Some(path) = path else { return };
        match project::export_settings_profile(&path, &self.settings) {
            Ok(()) => self.set_status(crate::i18n::t("Kesim ayarları dosyaya kaydedildi.")),
            Err(e) => {
                self.modal = Modal::Info {
                    title: crate::i18n::t("Hata").into(),
                    msg: crate::tfmt!("Kaydedilemedi: {}", "Could not save: {}", e).into(),
                };
            }
        }
    }

    /// `export_settings_profile_dialog` ile kaydedilmiş bir dosyayı okuyup
    /// geçerli "Kesim ayarları" değerlerinin yerine yazar.
    pub fn import_settings_profile_dialog(&mut self) {
        let path = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .set_title(crate::i18n::t("Kesim ayarlarını içe aktar"))
            .pick_file();
        let Some(path) = path else { return };
        match project::import_settings_profile(&path) {
            Ok(s) => {
                self.settings = s;
                self.mark_dirty();
                self.set_status(crate::i18n::t("Kesim ayarları dosyadan yüklendi."));
            }
            Err(e) => {
                self.modal = Modal::Info {
                    title: crate::i18n::t("Hata").into(),
                    msg: crate::tfmt!("Okunamadı: {}", "Could not read: {}", e).into(),
                };
            }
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
    pub fn import_csv_dialog(&mut self) {
        let path = rfd::FileDialog::new()
            .add_filter("CSV (*.csv;*.txt)", &["csv", "txt"])
            .set_title(crate::i18n::t("CSV içe aktar"))
            .pick_file();
        let Some(path) = path else { return };
        match project::import_csv(&path) {
            Ok(list) => {
                if list.is_empty() {
                    self.modal = Modal::Info {
                        title: crate::i18n::t("Uyarı").into(),
                        msg: crate::i18n::t("Geçerli satır bulunamadı. Beklenen sütunlar: Ad;Profil;Kalinlik;Boy;Adet").into(),
                    };
                    return;
                }
                self.import_pending = Some(list);
                self.modal = Modal::Confirm {
                    title: "CSV".into(),
                    msg: crate::i18n::t("Mevcut liste silinip yerine yazılsın mı?\n(Evet = sil, Hayır = listenin sonuna ekle)").into(),
                    yes: Action::ImportParts { replace: true },
                    no: Some(Action::ImportParts { replace: false }),
                };
            }
            Err(e) => {
                self.modal = Modal::Info {
                    title: crate::i18n::t("Hata").into(),
                    msg: crate::tfmt!("İçe aktarılamadı: {e}", "Could not import: {e}"),
                };
            }
        }
    }

    pub fn import_excel_dialog(&mut self) {
        let path = rfd::FileDialog::new()
            .add_filter("Excel (*.xlsx)", &["xlsx"])
            .set_title(crate::i18n::t("Excel'den parça içe aktar"))
            .pick_file();
        let Some(path) = path else { return };
        match excel::import_parts(&path) {
            Ok(list) => {
                if list.is_empty() {
                    self.modal = Modal::Info {
                        title: crate::i18n::t("Uyarı").into(),
                        msg: crate::i18n::t("Geçerli satır bulunamadı. İlk sayfada sütunlar sırayla Ad, Profil, Kalınlık, Boy, Adet olmalı.").into(),
                    };
                    return;
                }
                self.import_pending = Some(list);
                self.modal = Modal::Confirm {
                    title: "Excel".into(),
                    msg: crate::i18n::t("Mevcut liste silinip yerine yazılsın mı?\n(Evet = sil, Hayır = listenin sonuna ekle)").into(),
                    yes: Action::ImportParts { replace: true },
                    no: Some(Action::ImportParts { replace: false }),
                };
            }
            Err(e) => {
                self.modal = Modal::Info {
                    title: crate::i18n::t("Hata").into(),
                    msg: crate::tfmt!("Excel dosyası okunamadı: {e}\n\nDosya Excel'de açıksa kapatıp tekrar deneyin.", "Could not read the Excel file: {e}\n\nIf the file is open in Excel, close it and try again."),
                };
            }
        }
    }

    pub fn import_parts_confirmed(&mut self, replace: bool) {
        if let Some(list) = self.import_pending.take() {
            let n = list.len();
            if replace {
                self.parts.clear();
                self.selected.clear();
            }
            self.parts.extend(list);
            self.mark_dirty();
            self.set_status(crate::tfmt!("{n} satır içe aktarıldı.", "{n} rows imported."));
        }
        self.pending_action = None;
    }

    pub fn export_csv_dialog(&mut self) {
        let path = rfd::FileDialog::new()
            .add_filter("CSV (*.csv)", &["csv"])
            .set_file_name("parcalar.csv")
            .set_title(crate::i18n::t("Parça listesini kaydet"))
            .save_file();
        if let Some(p) = path {
            match project::export_csv(&p, &self.parts) {
                Ok(()) => self.set_status(crate::i18n::t("CSV yazıldı.")),
                Err(e) => self.modal = Modal::Info { title: crate::i18n::t("Hata").into(), msg: crate::tfmt!("Yazılamadı: {e}", "Could not write: {e}") },
            }
        }
    }

    // ------------------------------------------------------------ PDF / Excel / PNG dışa aktarım
    pub fn export_pdf_dialog(&mut self) {
        if !self.calculate(false, true) {
            return;
        }
        let path = rfd::FileDialog::new()
            .add_filter("PDF (*.pdf)", &["pdf"])
            .set_file_name("kesim-plani.pdf")
            .set_title(crate::i18n::t("Kesim planı PDF kaydet"))
            .save_file();
        if let Some(p) = path {
            match pdf::export_plan(&p, &self.results, &self.settings, &crate::i18n::t("Profil Kesim Planı"), &self.report) {
                Ok(()) => {
                    self.set_status(crate::tfmt!("PDF oluşturuldu: {}", "PDF created: {}", p.display()));
                    open_file_external(&p);
                }
                Err(e) => self.modal = Modal::Info { title: crate::i18n::t("Hata").into(), msg: crate::tfmt!("PDF oluşturulamadı: {e}", "Could not create PDF: {e}") },
            }
        }
    }

    pub fn export_cut_sheet_dialog(&mut self) {
        if !self.calculate(false, true) {
            return;
        }
        let path = rfd::FileDialog::new()
            .add_filter("PDF (*.pdf)", &["pdf"])
            .set_file_name("kesim-foyu.pdf")
            .set_title(crate::i18n::t("Kesim föyü kaydet"))
            .save_file();
        if let Some(p) = path {
            match pdf::export_cut_sheet(&p, &self.results, &self.settings, &self.report) {
                Ok(()) => {
                    self.set_status(crate::tfmt!("Kesim föyü oluşturuldu: {}", "Cutting sheet created: {}", p.display()));
                    open_file_external(&p);
                }
                Err(e) => self.modal = Modal::Info { title: crate::i18n::t("Hata").into(), msg: crate::tfmt!("Kesim föyü oluşturulamadı: {e}", "Could not create the cutting sheet: {e}") },
            }
        }
    }

    pub fn export_labels_dialog(&mut self) {
        if !self.calculate(false, true) {
            return;
        }
        let path = rfd::FileDialog::new()
            .add_filter("PDF (*.pdf)", &["pdf"])
            .set_file_name("etiketler.pdf")
            .set_title(crate::i18n::t("Parça etiketleri kaydet"))
            .save_file();
        if let Some(p) = path {
            match pdf::export_labels(&p, &self.results, &self.report) {
                Ok(()) => {
                    self.set_status(crate::tfmt!("Etiketler oluşturuldu: {}", "Labels created: {}", p.display()));
                    open_file_external(&p);
                }
                Err(e) => self.modal = Modal::Info { title: crate::i18n::t("Hata").into(), msg: crate::tfmt!("Etiketler oluşturulamadı: {e}", "Could not create labels: {e}") },
            }
        }
    }

    pub fn export_excel_dialog(&mut self) {
        if !self.calculate(false, true) {
            return;
        }
        let path = rfd::FileDialog::new()
            .add_filter("Excel (*.xlsx)", &["xlsx"])
            .set_file_name("kesim-plani.xlsx")
            .set_title(crate::i18n::t("Excel kaydet"))
            .save_file();
        if let Some(p) = path {
            let valid: Vec<PartItem> = self.parts.iter().filter(|p| p.is_valid()).cloned().collect();
            match excel::export(&p, &self.results, &valid, &self.settings, &self.report) {
                Ok(()) => {
                    self.set_status(crate::tfmt!("Excel dosyası oluşturuldu: {}", "Excel file created: {}", p.display()));
                    open_file_external(&p);
                }
                Err(e) => self.modal = Modal::Info { title: crate::i18n::t("Hata").into(), msg: crate::tfmt!("Excel dosyası oluşturulamadı: {e}", "Could not create the Excel file: {e}") },
            }
        }
    }

    pub fn export_plan_png_dialog(&mut self) {
        if !self.calculate(false, true) {
            return;
        }
        match render::render_plan_png(&self.results, 1800) {
            Ok(png) => {
                let path = rfd::FileDialog::new()
                    .add_filter("PNG (*.png)", &["png"])
                    .set_file_name("kesim-plani.png")
                    .set_title(crate::i18n::t("Plan görseli kaydet"))
                    .save_file();
                if let Some(p) = path {
                    match render::save_png(&png, &p) {
                        Ok(()) => {
                            self.set_status(crate::tfmt!("Plan görseli kaydedildi: {}", "Plan image saved: {}", p.display()));
                            open_file_external(&p);
                        }
                        Err(e) => self.modal = Modal::Info { title: crate::i18n::t("Hata").into(), msg: crate::tfmt!("Görsel kaydedilemedi: {e}", "Could not save the image: {e}") },
                    }
                }
            }
            Err(e) => self.modal = Modal::Info { title: crate::i18n::t("Hata").into(), msg: e },
        }
    }

    pub fn export_plan_clipboard(&mut self) {
        if !self.calculate(false, true) {
            return;
        }
        match render::render_plan_png(&self.results, 1800) {
            Ok(png) => {
                let img = image::load_from_memory(&png).ok();
                if let Some(img) = img {
                    let rgba = img.to_rgba8();
                    let (w, h) = (rgba.width() as usize, rgba.height() as usize);
                    let data = rgba.into_raw();
                    match arboard::Clipboard::new().and_then(|mut c| {
                        c.set_image(arboard::ImageData {
                            width: w,
                            height: h,
                            bytes: std::borrow::Cow::Owned(data),
                        })
                    }) {
                        Ok(()) => self.set_status(crate::i18n::t("Plan görseli panoya kopyalandı.")),
                        Err(_) => self.set_status(crate::i18n::t("Panoya kopyalanamadı.")),
                    }
                } else {
                    self.set_status(crate::i18n::t("Görsel oluşturulamadı."));
                }
            }
            Err(e) => self.modal = Modal::Info { title: crate::i18n::t("Hata").into(), msg: e },
        }
    }

    pub fn export_quote_pdf(&mut self) {
        if !self.calculate(false, true) {
            return;
        }
        self.refresh_quote();
        if !self.quote_result.warnings.is_empty() {
            let msg =                 crate::tfmt!("Teklifte eksikler var:\n\n• {}\n\nYine de PDF oluşturulsun mu?", "The quote has missing items:\n\n• {}\n\nCreate the PDF anyway?",
                self.quote_result.warnings.join("\n• ")
            );
            self.modal = Modal::Confirm {
                title: crate::i18n::t("Teklif").into(),
                msg,
                yes: Action::ExportQuotePdf,
                no: None,
            };
            return;
        }
        self.export_quote_pdf_confirmed();
    }

    pub fn export_quote_pdf_confirmed(&mut self) {
        let q = self.read_quote();
        let name = format!(
            "teklif{}.pdf",
            if q.quote_no.is_empty() { String::new() } else { format!("-{}", safe_file_name(&q.quote_no)) }
        );
        let path = rfd::FileDialog::new()
            .add_filter("PDF (*.pdf)", &["pdf"])
            .set_file_name(&name)
            .set_title(crate::i18n::t("Teklif PDF kaydet"))
            .save_file();
        if let Some(p) = path {
            match pdf::export_quote(&p, &self.results, &q, &self.quote_result, &self.report) {
                Ok(()) => {
                    self.set_status(crate::tfmt!("Teklif oluşturuldu: {}", "Quote created: {}", p.display()));
                    open_file_external(&p);
                }
                Err(e) => self.modal = Modal::Info { title: crate::i18n::t("Hata").into(), msg: crate::tfmt!("Teklif oluşturulamadı: {e}", "Could not create the quote: {e}") },
            }
        }
    }

    // ------------------------------------------------------------ teklif
    pub fn read_quote(&self) -> QuoteInfo {
        let mut q = self.quote.clone();
        // KDV metni alandan okunur
        if let Some(v) = parse_num(&self.vat_text) {
            q.vat_pct = v.clamp(0.0, 100.0);
        }
        let wh = self.withholding_text.trim().to_string();
        q.withholding = if wh.eq_ignore_ascii_case(&crate::i18n::t("Yok")) { String::new() } else { wh };
        // elle girilen toplam ücret alandan okunur
        if let Some(v) = parse_num(&self.manual_total_text) {
            q.manual_total = v.max(0.0);
        }
        // yuvarlama adımı alandan okunur (0 = yuvarlama yok)
        if let Some(v) = parse_num(&self.round_to_text) {
            q.round_to = v.max(0.0);
        }
        q
    }

    pub fn apply_quote(&mut self, q: QuoteInfo) {
        self.vat_text = crate::fmt::fmt_n(q.vat_pct);
        self.withholding_text = if q.withholding.is_empty() { crate::i18n::t("Yok").into() } else { q.withholding.clone() };
        self.manual_total_text = if q.manual_total != 0.0 { crate::fmt::fmt_n(q.manual_total) } else { String::new() };
        self.round_to_text = crate::fmt::fmt_n(q.round_to);
        self.quote = q;
    }

    pub fn refresh_quote(&mut self) {
        let q = self.read_quote();
        self.quote_result = quote::compute(&self.results, &q);
    }

    pub fn save_quote_defaults(&mut self) {
        match quote::quote_defaults::save(&self.read_quote()) {
            Ok(()) => {
                self.set_status(crate::i18n::t("Teklif ayarları varsayılan olarak kaydedildi."));
                self.modal = Modal::Info {
                    title: crate::i18n::t("Varsayılan kaydedildi").into(),
                    msg: crate::i18n::t("Teklif ayarları (ödeme şartları, notlar, fiyatlar, KDV ve diğerleri) kalıcı olarak kaydedildi.\nYeni projelerde ve program açılışında hazır gelecek.").into(),
                };
            }
            Err(e) => self.modal = Modal::Info { title: crate::i18n::t("Hata").into(), msg: crate::tfmt!("Varsayılan kaydedilemedi: {e}", "Could not save the default: {e}") },
        }
    }

    pub fn load_quote_defaults(&mut self) {
        self.apply_quote(quote::quote_defaults::load());
        self.mark_dirty();
        self.refresh_quote();
        self.set_status(crate::i18n::t("Varsayılan teklif ayarları yüklendi."));
    }

    // ------------------------------------------------------------ rapor bilgileri
    pub fn open_report_info(&mut self) {
        self.modal = Modal::ReportInfo {
            state: ReportInfoState::from_info(&self.report),
        };
    }

    pub fn apply_report_info(&mut self, st: ReportInfoState) {
        self.report = st.to_info();
        let _ = quote::company_profile::save(&self.report);
        self.mark_dirty();
        self.set_status(crate::i18n::t("Rapor bilgileri güncellendi."));
    }

    // ------------------------------------------------------------ örnek veri
    pub fn load_sample(&mut self) {
        self.parts.clear();
        self.stocks.clear();
        let add = |app: &mut App, n: &str, t: &str, th: f64, l: f64, q: i32| {
            app.parts.push(PartItem {
                name: n.into(),
                profile_type: t.into(),
                thickness: th,
                length: l,
                qty: q,
            });
        };
        add(self, "A1", "20x10", 1.5, 1200.0, 4);
        add(self, "A2", "20x10", 1.5, 850.0, 6);
        add(self, "A3", "20x10", 1.5, 2400.0, 2);
        add(self, "B1", "20x20", 2.0, 1500.0, 5);
        add(self, "B2", "20x20", 2.0, 700.0, 8);
        add(self, "B3", "20x20", 2.0, 1950.0, 3);
        add(self, "C1", "100x100", 3.0, 2200.0, 3);
        add(self, "C2", "100x100", 3.0, 1100.0, 4);
        add(self, "C3", "100x100", 3.0, 3100.0, 2);
        self.sync_stocks();
        self.results.clear();
        self.selected.clear();
        self.entry_name.clear();
        self.entry_len_text.clear();
        self.reset_undo();
    }

    // ------------------------------------------------------------ son projeler
    fn load_recent() -> Vec<PathBuf> {
        match std::fs::read_to_string(recent_path()) {
            Ok(txt) => txt
                .lines()
                .map(PathBuf::from)
                .filter(|p| p.exists())
                .take(8)
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    fn add_recent(&mut self, path: &Path) {
        self.recent.retain(|p| p.as_path() != path);
        self.recent.insert(0, path.to_path_buf());
        self.recent.truncate(8);
        let dir = quote::data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let lines: Vec<String> = self.recent.iter().map(|p| p.to_string_lossy().into_owned()).collect();
        let _ = std::fs::write(recent_path(), lines.join("\n"));
    }

    // ------------------------------------------------------------ eylem yürütme
    /// Bekleyen eylemi yürütür (onay sonrası).
    pub fn execute(&mut self, action: Action) {
        match action {
            Action::None => {}
            Action::Proceed => {
                if let Some(p) = self.pending_action.take() {
                    self.execute(p);
                }
            }
            Action::Exit => {
                self.exit_requested = true;
            }
            Action::SaveThenExit => {
                let saved = self.save_project();
                if saved {
                    if let Some(p) = self.pending_action.take() {
                        self.execute(p);
                    }
                } else {
                    self.pending_action = None;
                }
            }
            Action::NewProject => self.new_project_confirmed(),
            Action::Open(p) => self.open_confirmed(&p),
            Action::Save => {
                self.save_project();
            }
            Action::ClearParts => self.clear_parts_confirmed(),
            Action::ImportParts { replace } => self.import_parts_confirmed(replace),
            Action::ExportQuotePdf => self.export_quote_pdf_confirmed(),
            Action::ExportCutSheet => self.export_cut_sheet_dialog(),
            Action::ExportLabels => self.export_labels_dialog(),
            Action::ExportExcel => self.export_excel_dialog(),
            Action::ExportCsv => self.export_csv_dialog(),
            Action::LoadSample => {
                self.load_sample();
                self.mark_dirty();
                self.set_status(crate::i18n::t("Örnek veri yüklendi."));
            }
            Action::AutoKg(d) => self.auto_kg_per_meter(d),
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
            Action::DownloadUpdate => {
                if let Some(Ok(info)) = self.update_result.clone() {
                    if info.asset_url.is_some() && !self.update_downloading {
                        self.update_download_rx = Some(crate::update::spawn_download(info));
                        self.update_downloading = true;
                    }
                }
            }
            Action::ApplyUpdate => {
                if let Some(path) = self.update_ready_exe.take() {
                    if let Err(e) = crate::update::apply_update_and_restart(&path) {
                        // Başarılıysa buraya hiç gelinmez (süreç zaten kapanır);
                        // yalnız betik oluşturulamazsa/başlatılamazsa hata gösterilir.
                        self.modal = Modal::Info {
                            title: crate::i18n::t("Güncelleme uygulanamadı").into(),
                            msg: e,
                        };
                    }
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
    }

    // ------------------------------------------------------------ zamanlayıcılar
    /// GitHub güncelleme kontrolünü arka plandan toplar; yeni sürüm varsa
    /// Hakkında sayfasını açar.
    fn poll_update(&mut self) {
        if !self.update_checking {
            return;
        }
        let outcome = self.update_rx.as_ref().map(|rx| rx.try_recv());
        match outcome {
            Some(Ok(res)) => {
                self.update_checking = false;
                let has_new = matches!(&res, Ok(info) if crate::update::is_newer(&info.tag, crate::update::CURRENT_VERSION));
                if has_new {
                    self.page = Page::About;
                }
                self.update_result = Some(res);
            }
            Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
                self.update_checking = false;
            }
            _ => {}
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
    /// İndirme işini (bkz. `Action::DownloadUpdate`) arka plandan toplar;
    /// bittiğinde `update_ready_exe`'yi doldurur (başarılıysa) ya da bir
    /// hata penceresi gösterir (başarısızsa). Henüz hiçbir dosya DEĞİŞTİRİLMEZ
    /// — bu yalnız indirmedir; değiştirme `Action::ApplyUpdate` ile, kullanıcı
    /// ayrıca "Kur ve yeniden başlat"a tıklayınca olur.
    fn poll_download(&mut self) {
        if !self.update_downloading {
            return;
        }
        let outcome = self.update_download_rx.as_ref().map(|rx| rx.try_recv());
        match outcome {
            Some(Ok(Ok(path))) => {
                self.update_downloading = false;
                self.update_ready_exe = Some(path);
                self.set_status(crate::i18n::t("Güncelleme indirildi, kurulmaya hazır."));
            }
            Some(Ok(Err(e))) => {
                self.update_downloading = false;
                self.modal = Modal::Info { title: crate::i18n::t("İndirilemedi").into(), msg: e };
            }
            Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
                self.update_downloading = false;
            }
            _ => {}
        }
    }

    pub fn tick(&mut self, ctx: &egui::Context) {
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
=======
    pub fn tick(&mut self, ctx: &egui::Context) {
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
        // Bir kare önce "HESAPLA"/F5 tıklandıysa: gerçek hesaplamayı şimdi
        // yap. Böylece tıklamanın olduğu karede önce bir dönen gösterge
        // (spinner) çizilir, hesaplama bu karede donup sonucu getirir.
        // Gerçek arka-plan thread'ine taşımadık: PDF/Excel/PNG dışa aktarım
        // akışları hesaplamanın hemen ardından senkron olarak sonucu
        // kullanıyor (bkz. export_*_dialog) ve zaten engelleyici bir
        // dosya kaydetme penceresi açıyor; bu yüzden gerçek thread'leme
        // oradaki ~10 akışın da yeniden yazılmasını gerektirir.
        if self.calc_pending {
            self.calc_pending = false;
            self.calculate(true, false);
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
        // anlık görüntü zamanlayıcısı (600 ms)
        if let Some(t) = self.pending_snap {
            if t.elapsed().as_millis() >= 600 {
                self.pending_snap = None;
                self.commit_snapshot();
            }
        }
<<<<<<< HEAD
        // otomatik kayıt (45 sn)
        if self.dirty && !self.parts.is_empty() && self.last_autosave.elapsed().as_secs() >= 45 {
=======
<<<<<<< HEAD
        // otomatik kayıt (45 sn)
        if self.dirty && !self.parts.is_empty() && self.last_autosave.elapsed().as_secs() >= 45 {
=======
<<<<<<< HEAD
        // otomatik kayıt (45 sn)
        if self.dirty && !self.parts.is_empty() && self.last_autosave.elapsed().as_secs() >= 45 {
=======
<<<<<<< HEAD
        // otomatik kayıt (45 sn)
        if self.dirty && !self.parts.is_empty() && self.last_autosave.elapsed().as_secs() >= 45 {
=======
<<<<<<< HEAD
        // otomatik kayıt (45 sn) — O6: parça listesi boş olsa da kirliyse yaz
        if self.dirty && self.last_autosave.elapsed().as_secs() >= 45 {
=======
<<<<<<< HEAD
        // otomatik kayıt (45 sn) — O6: parça listesi boş olsa da kirliyse yaz
        if self.dirty && self.last_autosave.elapsed().as_secs() >= 45 {
=======
        // otomatik kayıt (45 sn)
        if self.dirty && !self.parts.is_empty() && self.last_autosave.elapsed().as_secs() >= 45 {
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            self.last_autosave = Instant::now();
            let _ = std::fs::create_dir_all(quote::data_dir());
            let _ = project::save(&autosave_path(), &self.collect_project());
        }
        // kurtarma önerisi (ilk kare)
        if !self.recovery_prompted {
            self.recovery_prompted = true;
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
            match project::load(&autosave_path()) {
                Ok(d) => {
                    if !d.parts.is_empty() {
                        self.modal = Modal::Recover { data: d };
                    } else {
                        let _ = std::fs::remove_file(autosave_path());
                    }
                }
                Err(_) => {
                    // O3: bozuk otomatik kayıt dosyası kurtarılamaz; eski
                    // davranış sessizce boş proje açıyordu. Dosyayı sil ki
                    // her açılışta yeniden denenmesin.
<<<<<<< HEAD
=======
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            if let Ok(d) = project::load(&autosave_path()) {
                if !d.parts.is_empty() {
                    self.modal = Modal::Recover { data: d };
                } else {
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
                    let _ = std::fs::remove_file(autosave_path());
                }
            }
        }
        // GitHub güncelleme kontrolü (arka plan işi)
        self.poll_update();
<<<<<<< HEAD
        self.poll_download();
=======
<<<<<<< HEAD
        self.poll_download();
=======
<<<<<<< HEAD
        self.poll_download();
=======
<<<<<<< HEAD
        self.poll_download();
=======
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
        // pencere başlığı
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(self.title()));
    }

    pub fn delete_autosave(&mut self) {
        let _ = std::fs::remove_file(autosave_path());
    }

    pub fn set_pending_action(&mut self, a: Option<Action>) {
        self.pending_action = a;
    }

    /// Kapatma düğmesine basıldığında: kirliyse onay penceresi aç.
    pub fn request_exit(&mut self) {
<<<<<<< HEAD
        if self.dirty && !self.parts.is_empty() {
=======
<<<<<<< HEAD
        if self.dirty && !self.parts.is_empty() {
=======
<<<<<<< HEAD
        if self.dirty && !self.parts.is_empty() {
=======
<<<<<<< HEAD
        if self.dirty && !self.parts.is_empty() {
=======
<<<<<<< HEAD
        // O6: parça listesi boş olsa da ayar/teklif değişikliği kaybolmasın.
        if self.dirty {
=======
<<<<<<< HEAD
        // O6: parça listesi boş olsa da ayar/teklif değişikliği kaybolmasın.
        if self.dirty {
=======
        if self.dirty && !self.parts.is_empty() {
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
            self.pending_action = Some(Action::Exit);
            self.modal = Modal::Confirm {
                title: "Profil Nesting".into(),
                msg: crate::i18n::t("Kaydedilmemiş değişiklikler var. Kaydedilsin mi?").into(),
                yes: Action::SaveThenExit,
                no: Some(Action::Proceed),
            };
        } else {
            self.exit_requested = true;
        }
    }
}

// eframe App trait'i burada uygulanır (ana ikili yalnızca pencereyi açar;
// arayüz çizimi ui::update'e devredilir).
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        crate::ui::update(self, ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_len_text_plain() {
        // yalnız sayı — adet/ad override yok
        assert_eq!(App::parse_len_text("1200"), Some((1200.0, None, None)));
        assert_eq!(App::parse_len_text(" 850 "), Some((850.0, None, None)));
        assert_eq!(App::parse_len_text("1200,5"), Some((1200.5, None, None)));
        assert_eq!(App::parse_len_text("1.200"), Some((1200.0, None, None)));
        assert_eq!(App::parse_len_text("1.234.500"), Some((1234500.0, None, None)));
        // ondalık nokta binlik sanılmamalı
        assert_eq!(App::parse_len_text("850.5"), Some((850.5, None, None)));
        assert_eq!(App::parse_len_text("850.55"), Some((850.55, None, None)));
        assert_eq!(App::parse_len_text("1234.567"), Some((1234.567, None, None)));
        // virgüllü ondalık + binlik karışımı
        assert_eq!(App::parse_len_text("1.234.567,89"), Some((1234567.89, None, None)));
    }

    #[test]
    fn test_parse_len_text_multiplication() {
        assert_eq!(App::parse_len_text("1200x4"), Some((1200.0, None, Some(4))));
        assert_eq!(App::parse_len_text("850*6"), Some((850.0, None, Some(6))));
        assert_eq!(App::parse_len_text("850×2"), Some((850.0, None, Some(2))));
        assert_eq!(App::parse_len_text("1.200x4"), Some((1200.0, None, Some(4))));
        assert_eq!(App::parse_len_text("850.5x3"), Some((850.5, None, Some(3))));
    }

    #[test]
    fn test_parse_len_text_named() {
        assert_eq!(
            App::parse_len_text("A1 1200 4"),
            Some((1200.0, Some("A1".into()), Some(4)))
        );
        assert_eq!(
            App::parse_len_text("Kapak;850;6"),
            Some((850.0, Some("Kapak".into()), Some(6)))
        );
        assert_eq!(
            App::parse_len_text("Kiriş 850"),
            Some((850.0, Some("Kiriş".into()), Some(1)))
        );
    }

    #[test]
    fn test_parse_len_text_invalid() {
        assert_eq!(App::parse_len_text(""), None);
        assert_eq!(App::parse_len_text("   "), None);
        assert_eq!(App::parse_len_text("abc"), None);
        assert_eq!(App::parse_len_text("sadece kelime"), None);
        assert_eq!(App::parse_len_text("0"), Some((0.0, None, None))); // 0 → add_entry reddeder
    }
}
