# Katkı Rehberi

Profil Nesting'e katkı için teşekkürler. Bu kısa rehber, değişikliklerin
hızlı ve sorunsuz birleştirilmesine yardımcı olur.

## Geliştirme ortamı

- Rust (stable) ve Cargo kurulu olmalı — en kolay yol
  [rustup.rs](https://rustup.rs) (`build.bat` da ilk çalıştırmada bunu
  otomatik yapar).
- Bu bir Windows masaüstü uygulamasıdır (bkz. README); geliştirme ve test
  Windows üzerinde yapılır.

```bat
cargo build          REM derleme
cargo test           REM testler
cargo clippy         REM statik analiz
cargo fmt            REM biçimlendirme
```

<<<<<<< HEAD
## Kaynak yapısı

```
src/
  main.rs     eframe giriş noktası, pencere simgesi
  app.rs      uygulama durumu + tüm eylemler (C# MainForm iş mantığı)
  ui.rs       egui arayüzü (C# MainForm/Ui.cs/PlanPanel karşılığı)
  models.rs   veri modelleri (C# Models.cs), renk paleti (tema)
  engine.rs   kesim optimizasyonu (C# NestingEngine.cs)
  parser.rs   serbest satır çözümleyici (C# PartParser.cs)
  project.rs  proje kaydet/aç + CSV (C# ProjectIO.cs)
  quote.rs    teklif hesaplayıcı + varsayılanlar + firma profili (C# Quote.cs)
  pdf.rs      PDF üretimi: plan, kesim föyü, etiket, teklif (printpdf + fontdue)
  excel.rs    .xlsx yazma (rust_xlsxwriter) ve okuma (calamine)
  render.rs   plan görseli PNG (tiny-skia) + pencere simgesi üretimi
  fonts.rs    font yükleme: gömülü Liberation Sans, yoksa sistem fontu (Arial)
  fmt.rs      Türkçe sayı biçimlendirme (1.234,56)
  i18n.rs     TR/EN sözlük, dil/tema/yakınlaştırma tercihi (settings.json)
  update.rs   GitHub Releases kontrolü + uygulama içi indir/kur
  util.rs     tarih/saat yardımcıları
```

Bağımlılıklar: `eframe/egui` (arayüz), `printpdf` (PDF), `fontdue` (metin ölçümü),
`tiny-skia` (PNG), `rust_xlsxwriter` + `calamine` (Excel), `rfd` (dosya pencereleri),
`arboard` (pano), `serde`/`serde_json` (proje dosyası), `chrono` (tarih), `ureq`
(güncelleme indirme), `zip` (güncelleme paketi açma).

PDF ve PNG çıktılarında **Liberation Sans** gömülür (Arial metrik uyumlu; SIL
Open Font License 1.1 ile dağıtılabilir). Fontlar `assets/fonts/` altında,
`app.ico` depo kökünde durur; `build.rs` fontları derlemeye gömer ve Windows'ta
simgeyi .exe'ye işler. Ağaçta font yoksa (ör. yalnızca kaynak kopyalandıysa)
`src/fonts.rs` çalışma anında sistem fontuna düşer: Windows'ta Arial, Linux'ta
Liberation Sans — tümü metrik uyumludur, çıktı düzeni değişmez.

## .pnest / C# uyumluluğu

Veri modelleri (`models.rs`, `project.rs`) C# ProfilNesting-CL'nin
`System.Text.Json` çıktısıyla alan alan uyumlu tutulur (PascalCase, 0
varsayılan değerler vb.). Bu alanların anlamını (ör. `StockSetting.Kerf`
alanında 0 = "genel ayarı kullan") değiştiren bir düzenleme, eski `.pnest`
dosyalarının yanlış açılmasına yol açabileceğinden önce bir issue'da
tartışılmalı.

## C# sürümünden farklar

- Arayüz egui ile baştan tasarlandı: rozetli koyu kenar menüsü, kart tabanlı
  sayfalar, zebra desenli ve hover vurgulu tablolar, açık/koyu tema, her
  satırda hızlı silme (×), istatistik kartları, boş durum yer tutucuları.
- Stok tablosuna "+ Satır ekle" düğmesi eklendi (C#'ta boş satır eklemek
  DataGridView'in son satırı üzerinden yapılıyordu).
- C# sürümündeki "Artık Stoğu" sayfası kaldırıldı; hesaplama yalnızca tanımlı
  stok boylarıyla yapılır. `.pnest` dosyalarındaki eski artık verileri sorun
  çıkarmaz (yoksayılır).
- KDV oranı serbest metin alanı + hazır 0/1/10/20 seçeneği; tevkifat
  "Yok/2/10/…/9/10" + elle giriş.
- Plan PNG çıktısı C# ile aynı düzeni kullanır (çözünürlük 1800 px), metinler
  4 kat süperörneklenerek çizilir (fontdue glifleri küçük puntolarda
  çamurlaşıyordu; artık kenarlar pürüzsüz).
- Veri dosyaları, ayar klasörü ve rapor içerikleri C# sürümüyle aynıdır (bkz.
  yukarıdaki ".pnest / C# uyumluluğu").

=======
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
## Değişiklik göndermeden önce

1. `cargo test` tüm testleri geçmeli.
2. `cargo clippy` yeni uyarı eklememeli.
3. `cargo fmt` çalıştırılmış olmalı.
4. Davranışı değiştiren her düzeltme/özellik için mümkünse bir test eklenmeli
   (bkz. `engine.rs`, `quote.rs`, `parser.rs`, `project.rs` içindeki
   `#[cfg(test)] mod tests` blokları — örnek alınabilir).
5. Kullanıcıya görünür bir değişiklikse `CHANGELOG.md`'nin "Yayınlanmamış"
   bölümüne bir satır eklenmeli.

<<<<<<< HEAD
=======
## .pnest / C# uyumluluğu

Veri modelleri (`models.rs`, `project.rs`) C# ProfilNesting-CL'nin
`System.Text.Json` çıktısıyla alan alan uyumlu tutulur (PascalCase, 0
varsayılan değerler vb.). Bu alanların anlamını (ör. `StockSetting.Kerf`
alanında 0 = "genel ayarı kullan") değiştiren bir düzenleme, eski `.pnest`
dosyalarının yanlış açılmasına yol açabileceğinden önce bir issue'da
tartışılmalı.

>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
## Hata bildirme / öneri

[Issues](https://github.com/ufuqum/profil-nesting-rs/issues) sayfasından
yeni bir kayıt açabilirsiniz. Mümkünse şunları ekleyin:

- Ne yapmayı denediğiniz ve ne olmasını beklediğiniz.
- Varsa hata mesajı / ekran görüntüsü.
- `%APPDATA%\ProfilNesting` altındaki `settings.json` veya ilgili `.pnest`
  dosyası (kişisel/ticari veri içeriyorsa paylaşmayın, yalnızca sorunu
  tarif etmeniz yeterli).

## Sürüm yayınlama (bakım yapanlar için)

`Cargo.toml`'daki `version` güncellenip commit edildikten sonra:

```bash
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
git tag v1.12.4
git push origin v1.12.4
```

Bu, `.github/workflows/release.yml` workflow'unu tetikler: Windows
derlemesi otomatik yapılır ve `ProfilNesting-v1.12.4-windows-x64.zip`
<<<<<<< HEAD
=======
=======
<<<<<<< HEAD
git tag v1.12.3
git push origin v1.12.3
```

Bu, `.github/workflows/release.yml` workflow'unu tetikler: Windows
derlemesi otomatik yapılır ve `ProfilNesting-v1.12.3-windows-x64.zip`
=======
git tag v1.12.0
git push origin v1.12.0
```

Bu, `.github/workflows/release.yml` workflow'unu tetikler: Windows
derlemesi otomatik yapılır ve `ProfilNesting-v1.12.0-windows-x64.zip`
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
olarak GitHub Releases'e yüklenir.
