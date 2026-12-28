# Profil Nesting – Kesim Planı (Rust / egui)

[![CI](https://github.com/ufuqum/profil-nesting-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/ufuqum/profil-nesting-rs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Diller / Languages:** [Türkçe](#türkçe) · [English](#english)

---

## Türkçe

C# / WinForms ile yazılmış **ProfilNesting** uygulamasının **Rust** sürümüdür.
Tek boyutlu (1D) profil kesim optimizasyonu yapar; yerleşim planı, kesim föyü,
parça etiketleri, teklif ve Excel çıktıları üretir.

<<<<<<< HEAD
**Sürüm 1.12.4** — ayrıntılar için [CHANGELOG.md](CHANGELOG.md).
=======
<<<<<<< HEAD
**Sürüm 1.12.4** — ayrıntılar için [CHANGELOG.md](CHANGELOG.md).
=======
**Sürüm 1.12.3** — ayrıntılar için [CHANGELOG.md](CHANGELOG.md).
>>>>>>> b5f143dcaa7b1014cf83a3b59f9573df8b9f72db
>>>>>>> c440ad791cd7577bf64611c8d91bf5672faf4d2d
Depo: <https://github.com/ufuqum/profil-nesting-rs>

### İçindekiler

- [İndirme](#i̇ndirme)
- [Derleme (Windows)](#derleme-windows)
- [Hızlı başlangıç](#hızlı-başlangıç)
- [Özellikler](#özellikler)
- [Proje dosyası uyumluluğu](#proje-dosyası-uyumluluğu)
- [Katkıda bulunma](#katkıda-bulunma)
- [Lisans](#lisans)

### İndirme

En hızlı yol: [Releases](https://github.com/ufuqum/profil-nesting-rs/releases/latest)
sayfasından `ProfilNesting-vX.Y.Z-windows-x64.zip` dosyasını indirip içindeki
`ProfilNesting.exe`'yi çalıştırmak (kurulum gerekmez). Uygulama zaten kurulu
bir sürümü kullanıyorsanız, Hakkında sayfasındaki **"İndir ve kur"** düğmesiyle
tek tıkla güncelleyebilirsiniz.

> **Not — Windows SmartScreen uyarısı:** .exe imzasız olduğundan (ücretli bir
> kod imzalama sertifikası alınmadı) ilk çalıştırmada Windows
> "Windows bilgisayarınızı korudu" uyarısı gösterebilir. Bu, dosyanın henüz
> yeterince kişi tarafından indirilmemiş olmasından kaynaklanır, kötü amaçlı
> yazılım anlamına gelmez. Devam etmek için **"Daha fazla bilgi"** → **"Yine de
> çalıştır"** seçeneklerine tıklayın. Bu uyarıyı hiç görmek istemiyorsanız
> aşağıdaki "Derleme" adımlarıyla kendi makinenizde derleyebilirsiniz.

### Derleme (Windows)

Gereksinim: Windows 10/11. Rust kurulu değilse **derlemeyi otomatik kurar**.

1. `build.bat` dosyasını çift tıklayın (veya komut satırından çalıştırın).
2. cargo yoksa betik `rustup-init.exe`'i indirip `stable` aracını kurar
   (kullanıcı klasörüne kurulur, sistem değişikliği yapmaz).
3. `cargo build --release` çalışır; ilk derlemede bağımlılıklar crates.io'dan
   indirilir (internet gerekir, sonraki derlemeler çevrimdışı çalışır).
4. Sonuç: `dist\ProfilNesting.exe` (kurulum gerektirmez, tek dosya).

Derleme çıktısı ayrıca `target\release\ProfilNesting.exe` altında bulunur.
Rust elle kurmak isterseniz: <https://rustup.rs>

Kaynak kodun yapısı, bağımlılıklar ve C# sürümünden farklar için
[CONTRIBUTING.md](CONTRIBUTING.md)'ye bakın.

### Hızlı başlangıç

1. **Parçalar** sayfasındaki giriş satırında **Parça Adı – Boy – Adet – Profil Cinsi –
   Profil Kalınlığı yan yana** durur; **Boy** yazıp Enter'a basmak yeterli.
   Ad verilmezse otomatik verilir (P1, P2, …); profil cinsi ve kalınlık için en son
   kullanılan değerler uygulanır. BOY alanı şu yazımları anlar:
   `1200`  •  `1.200`  •  `1200x4` (= 4 adet)  •  `A1 1200 4` (= ad + boy + adet).
   (CSV içe aktarma da var: `Ad;Profil;Kalinlik;Boy;Adet` — Araçlar menüsü.)
2. Kesim ayarları (kerf, baş/son kırpma, stok boyu, üretim adedi) giriş
   tablosunun **sağındaki sekmeli bölmede** durur ("Kesim ayarları" / "Gruplar" sekmeleri).
   Gruba özel stok boyu **Stok Boyları** sayfasından değiştirilir ("Ek Boylar": `6500;12000`).
3. **HESAPLA** (F5) → "Yerleşim Planı" sayfasında profil profil plan görünür.
4. **PDF Kaydet** → A4 yatay rapor (genel özet, her grup için plan, parça adı/boy/adet).

### Özellikler

#### Parça girişi ve liste yönetimi
- **Tek satırda tüm alanlar**: Parça Adı, Boy, Adet, Profil Cinsi ve Profil
  Kalınlığı yan yana tek satırdadır; Boy yazıp Enter'a basmak yeterli,
  "1200x4" = 4 adet, "A1 1200 4" = ad + boy + adet.
- **Canlı önizleme**: yazdıkça altında "Eklenecek: P10 • 20x10 / 2 mm •
  1300 mm × 5 adet" satırı güncellenir; geçersiz yazımda kırmızı uyarı verir.
- **Otomatik ad**: Parça adı boş bırakılırsa P1, P2, … olarak kendiliğinden verilir.
- **Çift tık ile forma al**: tablodaki bir satıra çift tıklayınca satır hızlı
  giriş formuna yüklenir; boy değiştirip Enter'la yeni ölçü ekleyebilirsiniz.
- **Arama/süzme**: parça listesinin üstündeki kutuyla ad veya profil cinsine
  göre arayıp listeyi süzebilirsiniz (toplamlar her zaman tüm listeyi gösterir).
- **Toplu giriş** (`Ad Boy Adet` / `Boy x Adet` / sekmeyle tam satır), yapıştır,
  birleştir, sırala, toplu düzenle, çoğalt (Ctrl+D), üretim adedi (set çarpanı).
- **Delete tuşu** ile seçili satırları silme (bir metin kutusu odakta değilken).
- **Son eklenen satır vurgusu**: eklenen satır yeşil zemin + işaretle belirtilir
  ve tabloda otomatik görünüre kaydırılır.
- Tablo sütunlarının sınırları **sürüklenerek yeniden boyutlandırılabilir**.
- Geçersiz satırlar (boy/adet eksik gibi) tabloda kırmızı vurgulanır.

#### Hesaplama ve yerleşim planı
- Her "profil cinsi + kalınlık" ayrı grup; kerf parça arası, kırpma baş/son.
- Algoritma: FFD + BFD + rastgele karıştırmalı yerel arama (deterministik tohum).
- Birden fazla stok boyu; her Boy Profil içeriğine yetecek en kısa boya indirilir.
- **Renk açıklaması hep görünür**: Yerleşim Planı sayfasında parça renkleri,
  kerf payı ve kırpma lejantı planın üstünde durur (kaydırılsa bile kaybolmaz).
  Parçalar koyu kenarlıklı çizilir (bitişik aynı renk parçalar net ayrışır).
<<<<<<< HEAD
- HESAPLA/F5 hesaplamayı arka planda yapar; arayüz donmaz, "Hesaplanıyor..."
  göstergesi çıkar ve bitince plan sayfasına geçilir (büyük projelerde —
  binlerce parça — birkaç saniye sürebilir).
=======
<<<<<<< HEAD
- HESAPLA/F5 hesaplamayı arka planda yapar; arayüz donmaz, "Hesaplanıyor..."
  göstergesi çıkar ve bitince plan sayfasına geçilir (büyük projelerde —
  binlerce parça — birkaç saniye sürebilir).
=======
- HESAPLA/F5 tıklandığında kısa bir hesaplama göstergesi (spinner) görünür.
>>>>>>> b5f143dcaa7b1014cf83a3b59f9573df8b9f72db
>>>>>>> c440ad791cd7577bf64611c8d91bf5672faf4d2d

#### Teklif ve raporlama
- kg/m ve Fiyat/m → ağırlık ve maliyet raporu; kg/m otomatik hesap (çelik/paslanmaz/alüminyum).
- Teklif sayfası: malzeme tedariki (firma/müşteri), testere/lazer fiyatları,
  ek kalemler (nakliye, kaynak…), iskonto, KDV, KDV tevkifatı (2/10 … 9/10),
  para birimi, varsayılan olarak kaydetme.
- **Toplam ücret + yuvarlama (ters hesap)**: "Elle girilen tutar" (KDV hariç/dahil)
  seçildiğinde yazdığınız tutar teklifin toplamı olur; genel toplam seçtiğiniz adıma
  yuvarlanır ve malzeme/kesim **birim fiyatları bu nihai tutara göre otomatik ayarlanır**
  (ek kalemler sabit kalır). Kalemlerin toplamı her zaman yazdığınız tutara eşittir.
- **Dışa aktarımlar** (Dışa Aktar menüsü): Teklif (PDF, A4 dikey — şartlar ve
  imza blokları dahil) · Kesim föyü (PDF, "Yapıldı" kutularıyla) · Parça
  etiketleri (PDF, A4 3×9, renk şeritli) · Excel (.xlsx: Özet/Plan/Parça Listesi
  sayfaları) · Plan görseli (PNG, panoya kopyalama) · Parça listesi (CSV).
- **Kesim ayarları profili**: kerf/kırpma/stok boyu ayarlarını ayrı bir .json
  dosyasına kaydedip başka bir makinede/kullanıcıda geri yükleme (Araçlar menüsü).

#### Arayüz
- **Açık/koyu tema** (Hakkında sayfasından değiştirilir, kalıcı).
- **Yakınlaştırma** (%80–%160, Hakkında sayfasından +/− düğmeleriyle, kalıcı).
- Geri al / yinele (Ctrl+Z / Ctrl+Y), otomatik kayıt + çökme kurtarma, son
  projeler, Ctrl+N/O/S.
- Pencereler Escape / arka plan tıklamasıyla kapanır (bilgi, onay, "aynı
  parça" soruları).
- Sağ sekme bölmesi: kesim ayarları ve grup dağılımı giriş tablosunun yanında;
  parça girerken alan kaybolmaz, tüm değerler tek yerden yönetilir.

#### Dil, Hakkında ve güncelleme
- **Dil seçimi:** Hakkında sekmesinden Türkçe / English seçilir; tercih kalıcıdır.
  Arayüz, PDF/Excel/PNG çıktı etiketleri ve teklif metni seçilen dile göre üretilir.
- **Hakkında sayfası:** sürüm bilgisi, geliştirici ve depo bağlantıları, dil/tema/
  yakınlaştırma ayarları, güncelleme kontrolü.
- **Uygulama içinden güncelleme:** açılışta ve "Kontrol et" düğmesiyle GitHub
  Releases'e bakar; yeni sürüm varsa **"İndir ve kur"** düğmesiyle yeni sürüm
  indirilip program kapanıp kendini onunla değiştirip yeniden açılır (kaydedilmemiş
  değişiklik varsa önce sorar). İsterseniz Releases sayfasından elle de indirebilirsiniz.

### Proje dosyası uyumluluğu

Depoda örnek bir proje dosyası vardır: `ornek-proje.pnest` (C# biçiminde;
"Dosya > Aç..." ile açıp deneyebilirsiniz).

`.pnest` (JSON) dosyaları **C# sürümüyle birebir uyumludur** — bir projeyi C#
WinForms sürümünde kaydedip Rust sürümünde (ve tersini) açabilirsiniz. Uygulama
ayarları Windows'ta `%APPDATA%\ProfilNesting` klasöründe tutulur
(`quote-defaults.json`, `company.json`, `autosave.pnest`, `recent.txt`,
`settings.json`). Ayrıntılar için [CONTRIBUTING.md](CONTRIBUTING.md).

### Katkıda bulunma

Hata bildirimi, öneri ve kod katkısı için [CONTRIBUTING.md](CONTRIBUTING.md)'ye
bakın (geliştirme ortamı, kaynak yapısı, test kuralları, sürüm yayınlama).

### Lisans

MIT — [LICENSE](LICENSE).

---

## English

This is the **Rust** version of the **ProfilNesting** application originally written
in C# / WinForms. It performs one-dimensional (1D) profile cutting optimization and
produces layout plans, cutting sheets, part labels, quotes and Excel outputs.

<<<<<<< HEAD
**Version 1.12.4** — see [CHANGELOG.md](CHANGELOG.md) for details.
=======
<<<<<<< HEAD
**Version 1.12.4** — see [CHANGELOG.md](CHANGELOG.md) for details.
=======
**Version 1.12.3** — see [CHANGELOG.md](CHANGELOG.md) for details.
>>>>>>> b5f143dcaa7b1014cf83a3b59f9573df8b9f72db
>>>>>>> c440ad791cd7577bf64611c8d91bf5672faf4d2d
Repository: <https://github.com/ufuqum/profil-nesting-rs>

### Table of contents

- [Download](#download)
- [Build (Windows)](#build-windows)
- [Quick start](#quick-start)
- [Features](#features)
- [Project file compatibility](#project-file-compatibility)
- [Contributing](#contributing)
- [License](#license)

### Download

The fastest way: download `ProfilNesting-vX.Y.Z-windows-x64.zip` from the
[Releases](https://github.com/ufuqum/profil-nesting-rs/releases/latest) page
and run the `ProfilNesting.exe` inside it (no installation needed). Already
have it installed? Use the **"Download and install"** button on the About
page to update in one click.

> **Note — Windows SmartScreen warning:** the .exe is unsigned (no paid code
> signing certificate), so on first run Windows may show a
> "Windows protected your PC" warning. This is because the file hasn't yet
> been downloaded by enough people to build reputation, not because it's
> malicious. Click **"More info"** → **"Run anyway"** to proceed. If you'd
> rather not see this warning at all, build it yourself on your own machine
> using the steps below.

### Build (Windows)

Requirement: Windows 10/11. If Rust is not installed, the build script
**installs it automatically**.

1. Double-click `build.bat` (or run it from the command line).
2. If cargo is missing, the script downloads `rustup-init.exe` and installs the
   `stable` toolchain (into your user folder; no system-wide changes).
3. `cargo build --release` runs; on the first build, dependencies are downloaded
   from crates.io (internet required; later builds work offline).
4. Result: `dist\ProfilNesting.exe` (single file, no installation required).

The build output is also found under `target\release\ProfilNesting.exe`.
To install Rust manually: <https://rustup.rs>

For the source layout, dependencies and differences from the C# version, see
[CONTRIBUTING.md](CONTRIBUTING.md) (Turkish).

### Quick start

1. On the **Parts** page, the input row shows **Part Name – Length – Qty – Profile
   Type – Profile Thickness side by side**; just type the **Length** and press Enter.
   If no name is given, one is assigned automatically (P1, P2, …); the most recently
   used profile type and thickness values are applied. The LENGTH field understands:
   `1200`  •  `1.200`  •  `1200x4` (= 4 pcs)  •  `A1 1200 4` (= name + length + qty).
   (CSV import is also available: `Ad;Profil;Kalinlik;Boy;Adet` — Tools menu.)
2. Cutting settings (kerf, head/tail trim, stock length, production count) are in the
   **tabbed pane to the right of the input table** ("Cut settings" / "Groups" tabs).
   Group-specific stock lengths are edited on the **Stock Bars** page
   ("Extra lengths": `6500;12000`).
3. **CALCULATE** (F5) → the plan appears profile by profile on the "Layout Plan" page.
4. **Save PDF** → A4 landscape report (general summary, plan per group, part
   name/length/qty).

### Features

#### Part entry and list management
- **All fields on one line**: Part Name, Length, Qty, Profile Type and Profile
  Thickness sit side by side; just type the length and press Enter;
  "1200x4" = 4 pcs, "A1 1200 4" = name + length + qty.
- **Live preview**: as you type, the line below ("To add: P10 • 20x10 / 2 mm •
  1300 mm × 5 pcs") updates; invalid input shows a red warning.
- **Automatic naming**: if the part name is left empty, P1, P2, … are assigned
  automatically.
- **Double-click to load into the form**: double-clicking a table row loads it
  into the quick entry form; change the length and press Enter to add a new
  measurement.
- **Search/filter**: a box above the part list filters by name or profile type
  (totals always reflect the full list).
- **Bulk entry** (`Name Length Qty` / `Length x Qty` / tab-separated full row),
  paste, merge, sort, bulk edit, duplicate (Ctrl+D), production count (set multiplier).
- **Delete key** removes the selected rows (when no text field is focused).
- **Last added row highlight**: the added row gets a green background + marker
  and is automatically scrolled into view.
- Table column borders can be **dragged to resize**.
- Invalid rows (e.g. missing length/qty) are highlighted in red.

#### Calculation and layout plan
- Every "profile type + thickness" is a separate group; kerf between parts,
  head/tail trim.
- Algorithm: FFD + BFD + local search with random shuffling (deterministic seed).
- Multiple stock lengths; each stock bar is shortened to the shortest length that
  still fits its content.
- **Color legend always visible**: on the Layout Plan page, part colors, kerf
  allowance and trim legend stay above the plan (they do not disappear when
  scrolling). Parts are drawn with dark borders (adjacent same-colored parts
  are clearly separated).
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> c440ad791cd7577bf64611c8d91bf5672faf4d2d
- CALCULATE/F5 runs the calculation in the background; the interface stays
  responsive, a "Calculating..." indicator appears, and it switches to the
  plan page when done (large projects — thousands of parts — can take a
  few seconds).
<<<<<<< HEAD
=======
=======
- A short calculation indicator (spinner) appears when you click CALCULATE/F5.
>>>>>>> b5f143dcaa7b1014cf83a3b59f9573df8b9f72db
>>>>>>> c440ad791cd7577bf64611c8d91bf5672faf4d2d

#### Quotes and reporting
- kg/m and Price/m → weight and cost report; automatic kg/m calculation
  (steel / stainless steel / aluminium).
- Quote page: material supply (company/customer), saw/laser prices,
  extra items (shipping, welding…), discount, VAT, VAT withholding (2/10 … 9/10),
  currency, save as default.
- **Total charge + rounding (reverse calculation)**: when "Manually entered amount"
  (VAT excluded/included) is selected, the amount you type becomes the quote total;
  the grand total is rounded to the step you choose and material/cutting
  **unit prices are automatically adjusted to this final amount**
  (extra items remain fixed). The sum of the items always equals the amount you typed.
- **Exports** (Export menu): Quote (PDF, A4 portrait, with terms and signature
  blocks) · Cutting sheet (PDF, with "Done" checkboxes) · Part labels (PDF,
  A4 3×9, with color strips) · Excel (.xlsx: Summary/Plan/Part List sheets) ·
  Plan image (PNG, clipboard copy) · Part list (CSV).
- **Cutting-settings profile**: save kerf/trim/stock-length settings to a
  separate .json file and restore them on another machine/user (Tools menu).

#### Interface
- **Light/dark theme** (switched on the About page, persisted).
- **Zoom** (80%–160%, +/− buttons on the About page, persisted).
- Undo/redo (Ctrl+Z/Ctrl+Y), autosave + crash recovery, recent projects, Ctrl+N/O/S.
- Dialogs close with Escape / background click (info, confirmation,
  "duplicate part" questions).
- Right tab pane: cutting settings and group distribution sit next to the
  input table; the input area never disappears and all values are managed
  from one place.

#### Language, About and updates
- **Language selection:** Turkish / English is chosen on the About page; the
  preference is persisted. The UI, PDF/Excel/PNG output labels and the quote
  text are produced in the selected language.
- **About page:** version info, developer and repository links, language/theme/
  zoom settings, update check.
- **In-app updating:** checks GitHub Releases at startup and via "Check"; if a
  newer version exists, **"Download and install"** downloads it, closes the
  program, replaces itself with it, and reopens (asks first if you have unsaved
  changes). You can still download manually from the Releases page if you prefer.

### Project file compatibility

The repository contains a sample project file: `ornek-proje.pnest` (in the C#
format; open it with "File > Open..." to try it out).

`.pnest` (JSON) files are **fully compatible with the C# version** — a project
saved with the C# WinForms version can be opened in the Rust version (and vice
versa). Application settings are kept in the `%APPDATA%\ProfilNesting` folder
on Windows (`quote-defaults.json`, `company.json`, `autosave.pnest`,
`recent.txt`, `settings.json`). See [CONTRIBUTING.md](CONTRIBUTING.md) for details.

### Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) (Turkish) for bug reports, suggestions,
code contributions, the development environment, source layout, test
conventions and the release process.

### License

MIT — [LICENSE](LICENSE).
