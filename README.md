# Profil Nesting – Kesim Planı (Rust / egui)

[![CI](https://github.com/ufuqum/profil-nesting-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/ufuqum/profil-nesting-rs/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ufuqum/profil-nesting-rs?display_name=tag)](https://github.com/ufuqum/profil-nesting-rs/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64-informational)](#derleme-windows)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Diller / Languages:** [Türkçe](#türkçe) · [English](#english)

---

## Türkçe

C# / WinForms ile yazılmış **ProfilNesting** uygulamasının **Rust** sürümüdür. Tek boyutlu (1D) profil kesim optimizasyonu yapar; yerleşim planı, kesim föyü, parça etiketleri, teklif ve Excel çıktıları üretir.

- **Sürüm:** `1.12.4` — ayrıntılar için [CHANGELOG.md](CHANGELOG.md)
- **Depo:** <https://github.com/ufuqum/profil-nesting-rs>

### İçindekiler

- [İndirme](#i̇ndirme)
- [Derleme (Windows)](#derleme-windows)
- [Hızlı Başlangıç](#hızlı-başlangıç)
- [Özellikler](#özellikler)
- [Proje Dosyası Uyumluluğu](#proje-dosyası-uyumluluğu)
- [Katkıda Bulunma](#katkıda-bulunma)
- [Lisans](#lisans)

### İndirme

En hızlı yol, [Releases](https://github.com/ufuqum/profil-nesting-rs/releases/latest) sayfasından `ProfilNesting-vX.Y.Z-windows-x64.zip` arşivini indirip içindeki `ProfilNesting.exe` dosyasını çalıştırmaktır (kurulum gerekmez). Kurulu bir sürümünüz varsa **Hakkında** sayfasındaki **İndir ve kur** düğmesiyle tek tıkla güncelleyebilirsiniz.

> [!NOTE]
> **Windows SmartScreen uyarısı:** `.exe` dosyası imzasız olduğu için ilk çalıştırmada *"Windows bilgisayarınızı korudu"* uyarısı görünebilir. Devam etmek için **Daha fazla bilgi** → **Yine de çalıştır** yolunu izleyin veya aşağıdaki adımlarla kendi makinenizde derleyin.

### Derleme (Windows)

**Gereksinim:** Windows 10/11. Rust kurulu değilse derleme betiği `stable` araç zincirini otomatik kurar.

1. `build.bat` dosyasını çift tıklayın veya komut satırından çalıştırın.
2. `cargo` bulunamazsa betik `rustup-init.exe` indirip kullanıcı klasörüne kurar (sistem geneli değişiklik yapmaz).
3. `cargo build --release` çalışır; ilk derlemede bağımlılıklar `crates.io` üzerinden indirilir (sonraki derlemeler çevrimdışı çalışabilir).
4. Çıktı: `dist\ProfilNesting.exe` (tek dosya; ayrıca `target\release\ProfilNesting.exe` altında da bulunur).

Rust'ı elle kurmak için: <https://rustup.rs>. Kaynak yapısı, bağımlılıklar ve C# sürümüyle farklar için [CONTRIBUTING.md](CONTRIBUTING.md) dosyasına bakın.

### Hızlı Başlangıç

1. **Parçalar** sayfasındaki giriş satırında **Parça Adı – Boy – Adet – Profil Cinsi – Profil Kalınlığı** yan yana durur; **Boy** yazıp `Enter` tuşuna basmanız yeterlidir. Ad boşsa otomatik (`P1`, `P2`, …) atanır; son profil cinsi ve kalınlık uygulanır. `BOY` alanı şu biçimleri destekler: `1200`, `1.200`, `1200x4` (4 adet), `A1 1200 4` (ad + boy + adet). CSV içe aktarma için **Araçlar** menüsündeki `Ad;Profil;Kalinlik;Boy;Adet` seçeneğini kullanabilirsiniz.
2. Kesim ayarları (kerf, baş/son kırpma, stok boyu, üretim adedi) giriş tablosunun sağındaki **Kesim ayarları** / **Gruplar** sekmelerindedir. Gruba özel stok boyları **Stok Boyları** sayfasındaki **Ek Boylar** (`6500;12000`) alanından düzenlenir.
3. **HESAPLA** (`F5`) ile **Yerleşim Planı** sayfasında profil bazlı planı görüntüleyin.
4. **PDF Kaydet** ile A4 yatay rapor (genel özet, grup planları, parça adı/boy/adet) oluşturun.

### Özellikler

#### Parça Girişi ve Liste Yönetimi
- **Tek satır giriş & canlı önizleme:** Yazdıkça alt satırda (`Eklenecek: P10 • 20x10 / 2 mm • 1300 mm × 5 adet`) önizleme güncellenir; geçersiz giriş kırmızı uyarılır.
- **Otomatik adlandırma ve çift tıklamayla yükleme:** Boş adlar `P1`, `P2`, … olarak adlandırılır; satıra çift tıklanınca forma yüklenir.
- **Arama, süzme ve toplu işlemler:** Ad veya profil cinsine göre süzme (toplamlar tüm listeyi gösterir), toplu giriş (`Ad Boy Adet` / `Boy x Adet` / sekmeli satır), yapıştırma, birleştirme, sıralama, toplu düzenleme, çoğaltma (`Ctrl+D`) ve set çarpanı.
- **Klavye ve tablo ergonomisi:** Odak metin kutusunda değilken `Delete` ile silme, `Ctrl+Z` / `Ctrl+Y` geri al/yinele, son eklenen satır vurgusu ve otomatik kaydırma, sürüklenebilir sütun genişlikleri, hatalı satır vurgusu.

#### Hesaplama ve Yerleşim Planı
- Her **profil cinsi + kalınlık** ayrı grup olarak işlenir; parça arası kerf ve baş/son kırpma uygulanır.
- **Algoritma:** FFD + BFD + deterministik tohumlu rastgele karıştırmalı yerel arama.
- **Çoklu stok boyu ve kısaltma:** Her çubuk, içeriğini karşılayan en kısa uygun boya indirgenir.
- **Sabit lejant ve net ayrım:** Renk, kerf ve kırpma açıklaması kaydırmada kaybolmaz; parçalar koyu kenarlıkla çizilir.
- **Arka plan hesaplama:** `HESAPLA` / `F5` arayüzü kilitlemez; büyük projelerde tamamlanınca plan sayfasına geçer.

#### Teklif ve Raporlama
- Çelik, paslanmaz ve alüminyum için otomatik `kg/m` hesabı; ağırlık ve maliyet raporu.
- **Teklif sayfası:** Malzeme tedariki, testere/lazer fiyatları, ek kalemler (nakliye, kaynak vb.), iskonto, KDV, KDV tevkifatı (`2/10` – `9/10`), para birimi ve varsayılan kaydetme.
- **Ters hesap ve yuvarlama:** *"Elle girilen tutar"* (KDV hariç/dahil) seçildiğinde genel toplam seçilen adıma yuvarlanır ve ek kalemler sabit kalacak şekilde birim fiyatlar otomatik ayarlanır.
- **Dışa aktarımlar (Dışa Aktar menüsü):** Teklif (PDF, A4 dikey), Kesim föyü (PDF), Parça etiketleri (PDF, A4 `3×9`), Excel (`.xlsx`: Özet, Plan, Parça Listesi), Plan görseli (`PNG` / pano), Parça listesi (`CSV`).
- **Kesim ayarları profili:** Kerf, kırpma ve stok boyu ayarlarını `.json` olarak dışa/içe aktarma (**Araçlar** menüsü).

#### Arayüz, Dil, Hakkında ve Güncelleme
- **Tema ve yakınlaştırma:** Kalıcı açık/koyu tema ve `%80–%160` yakınlaştırma (**Hakkında** sayfası).
- **Güvenlik ve süreklilik:** Otomatik kayıt, çökme kurtarma, son projeler, `Ctrl+N` / `Ctrl+O` / `Ctrl+S`, `Escape` veya arka plan tıklamasıyla kapanan pencereler.
- **Çoklu dil:** Türkçe / English seçimi arayüzü, PDF/Excel/PNG etiketlerini ve teklif metinlerini etkiler.
- **Uygulama içi güncelleme:** Açılışta ve **Kontrol et** ile GitHub Releases kontrol edilir; yeni sürüm **İndir ve kur** ile uygulanır (kaydedilmemiş değişiklik varsa onay istenir).

### Proje Dosyası Uyumluluğu

Depodaki `ornek-proje.pnest` dosyası **Dosya > Aç...** ile açılabilir. `.pnest` (JSON) dosyaları C# WinForms sürümüyle karşılıklı uyumludur. Uygulama verileri Windows'ta `%APPDATA%\ProfilNesting` altında tutulur (`quote-defaults.json`, `company.json`, `autosave.pnest`, `recent.txt`, `settings.json`).

### Katkıda Bulunma

Hata bildirimleri, öneriler ve pull request'ler için [CONTRIBUTING.md](CONTRIBUTING.md) dosyasını inceleyin.

### Lisans

[MIT](LICENSE)

---

## English

Rust port of the C# / WinForms **ProfilNesting** application for one-dimensional (1D) profile cutting optimization, generating layout plans, cutting sheets, part labels, quotes, and Excel exports.

- **Version:** `1.12.4` — see [CHANGELOG.md](CHANGELOG.md)
- **Repository:** <https://github.com/ufuqum/profil-nesting-rs>

### Table of Contents

- [Download](#download)
- [Build (Windows)](#build-windows)
- [Quick Start](#quick-start)
- [Features](#features)
- [Project File Compatibility](#project-file-compatibility)
- [Contributing](#contributing)
- [License](#license)

### Download

Download `ProfilNesting-vX.Y.Z-windows-x64.zip` from [Releases](https://github.com/ufuqum/profil-nesting-rs/releases/latest) and run `ProfilNesting.exe` (no installation required). If already installed, use **Download and install** on the **About** page for one-click updates.

> [!NOTE]
> **Windows SmartScreen warning:** Because the `.exe` is unsigned, Windows may display *"Windows protected your PC"* on first launch. Select **More info** → **Run anyway**, or build from source below.

### Build (Windows)

**Requirement:** Windows 10/11. If Rust is missing, the build script installs the `stable` toolchain automatically.

1. Double-click `build.bat` or run it from a terminal.
2. If `cargo` is not found, the script downloads `rustup-init.exe` into your user directory (no system-wide changes).
3. `cargo build --release` runs; dependencies are fetched from `crates.io` on the first build (subsequent builds can run offline).
4. Output: `dist\ProfilNesting.exe` (single file; also available at `target\release\ProfilNesting.exe`).

Manual Rust installation: <https://rustup.rs>. See [CONTRIBUTING.md](CONTRIBUTING.md) (Turkish) for architecture, dependencies, and differences from the C# version.

### Quick Start

1. On the **Parts** page, **Part Name – Length – Qty – Profile Type – Profile Thickness** sit on one row; enter **Length** and press `Enter`. Blank names auto-assign (`P1`, `P2`, …) and reuse the last type/thickness. Supported `LENGTH` formats: `1200`, `1.200`, `1200x4` (4 pcs), `A1 1200 4` (name + length + qty). CSV import (`Ad;Profil;Kalinlik;Boy;Adet`) is under **Tools**.
2. Cutting parameters (kerf, head/tail trim, stock length, production count) live in the **Cut settings** / **Groups** tabs beside the table. Group-specific stock bars are configured via **Extra lengths** (`6500;12000`) on **Stock Bars**.
3. Click **CALCULATE** (`F5`) to view per-profile plans on **Layout Plan**.
4. Click **Save PDF** for an A4 landscape report (summary, per-group plans, part name/length/qty).

### Features

#### Part Entry and List Management
- **Single-row input & live preview:** Updates below (`To add: P10 • 20x10 / 2 mm • 1300 mm × 5 pcs`) as you type and flags invalid entries in red.
- **Auto-naming & double-click loading:** Empty names get `P1`, `P2`, …; double-clicking a row loads it into the form.
- **Search, filter & bulk ops:** Filter by name or profile type (totals always reflect the full list), bulk entry (`Name Length Qty` / `Length x Qty` / tab-delimited), paste, merge, sort, bulk edit, duplicate (`Ctrl+D`), and set multiplier.
- **Keyboard & table UX:** `Delete` removal when no input is focused, `Ctrl+Z` / `Ctrl+Y` undo/redo, last-added highlight and auto-scroll, resizable columns, and invalid-row highlighting.

#### Calculation and Layout Plan
- Separate group per **profile type + thickness**, with inter-part kerf and head/tail trim.
- **Algorithm:** FFD + BFD + local search with deterministic-seed shuffling.
- **Multi-stock & trimming:** Bars are shortened to the shortest stock length that fits their parts.
- **Pinned legend & clear borders:** Color, kerf, and trim legends stay visible while scrolling; adjacent parts use dark borders.
- **Background execution:** `CALCULATE` / `F5` keeps the UI responsive and switches to the plan on completion.

#### Quotes and Reporting
- Automatic `kg/m` calculation for steel, stainless steel, and aluminium, with weight and cost reporting.
- **Quote tab:** Material supply, saw/laser pricing, extras (shipping, welding, etc.), discount, VAT, VAT withholding (`2/10` – `9/10`), currency, and defaults.
- **Reverse total & rounding:** With *"Manually entered amount"* (VAT excl./incl.), the grand total rounds to your step and unit prices adjust automatically while extras remain fixed.
- **Exports (Export menu):** Quote (PDF, A4 portrait), Cutting sheet (PDF), Part labels (PDF, A4 `3×9`), Excel (`.xlsx`: Summary, Plan, Part List), Plan snapshot (`PNG` / clipboard), Part list (`CSV`).
- **Cutting-settings profile:** Export/import kerf, trim, and stock-length presets as `.json` (**Tools** menu).

#### UI, Language, About and Updates
- **Theme & zoom:** Persistent light/dark theme and `80%–160%` zoom (**About** page).
- **Reliability:** Autosave, crash recovery, recent projects, `Ctrl+N` / `Ctrl+O` / `Ctrl+S`, and `Escape`/backdrop-dismissible dialogs.
- **Localization:** Turkish / English controls UI, PDF/Excel/PNG labels, and quote text.
- **In-app updates:** Checks GitHub Releases at startup and via **Check**, then applies updates with **Download and install** (prompting if there are unsaved changes).

### Project File Compatibility

Open `ornek-proje.pnest` via **File > Open...** to test. `.pnest` (JSON) files are interoperable with the C# WinForms version. Settings are stored under `%APPDATA%\ProfilNesting` on Windows (`quote-defaults.json`, `company.json`, `autosave.pnest`, `recent.txt`, `settings.json`).

### Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) (Turkish) for bug reports, suggestions, development setup, tests, and releases.

### License

[MIT](LICENSE)
