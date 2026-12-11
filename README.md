# Profil Nesting – Kesim Planı (Rust / egui)

C# / WinForms ile yazılmış **ProfilNesting** uygulamasının **Rust** sürümüdür.
Tek boyutlu (1D) profil kesim optimizasyonu yapar; yerleşim planı, kesim föyü,
parça etiketleri, teklif ve Excel çıktıları üretir. Modern, kart ve tablo
tabanlı bir tasarım kullanır (yan menü: Parçalar / Stok Boyları / Yerleşim
Planı / Özet / Teklif).

**Sürüm 1.10.0** — Çift dil desteği (Türkçe / İngilizce), Hakkında penceresi
ve GitHub üzerinden güncelleme kontrolü eklendi.

Depo: <https://github.com/ufuqum/profil-nesting-rs>

## Derleme (Windows)

Gereksinim: Windows 10/11. Rust kurulu değilse **derlemeyi otomatik kurar**.

1. `build.bat` dosyasını çift tıklayın (veya komut satırından çalıştırın).
2. cargo yoksa betik `rustup-init.exe`'i indirip `stable` aracını kurar
   (kullanıcı klasörüne kurulur, sistem değişikliği yapmaz).
3. `cargo build --release` çalışır; ilk derlemede bağımlılıklar crates.io'dan
   indirilir (internet gerekir, sonraki derlemeler çevrimdışı çalışır).
4. Sonuç: `dist\ProfilNesting.exe` (kurulum gerektirmez, tek dosya).

Derleme çıktısı ayrıca `target\release\ProfilNesting.exe` altında bulunur.
Testleri çalıştırmak için: `cargo test`.

Rust elle kurmak isterseniz: https://rustup.rs

## Kullanım

1. **Parçalar** sayfasındaki giriş satırında **Parça Adı – Boy – Adet – Profil Cinsi –
   Profil Kalınlığı yan yana** durur; **Boy** yazıp Enter'a basmak yeterli.
   Ad verilmezse otomatik verilir (P1, P2, …); profil cinsi ve kalınlık için en son
   kullanılan değerler uygulanır. BOY alanı şu yazımları anlar:
   `1200`  •  `1.200`  •  `1200x4` (= 4 adet)  •  `A1 1200 4` (= ad + boy + adet).
   (CSV içe aktarma da var: `Ad;Profil;Kalinlik;Boy;Adet` — Araçlar menüsü.)
2. Kesim ayarları (kerf, baş/son kırpma, stok boyu, üretim adedi) giriş
   tablosunun **sağındaki sekmeli bölmede** durur ("Kesim ayarları" / "Gruplar" sekmeleri).
   Gruba özel stok boyu **Stok Boyları** sayfasından değiştirilir ("Ek Boylar": `6500;12000`).
3. **HESAPLA** → "Yerleşim Planı" sayfasında profil profil plan görünür.
4. **PDF Kaydet** → A4 yatay rapor (genel özet, her grup için plan, parça adı/boy/adet).

### Dışa aktarımlar (Dışa Aktar menüsü)
- Teklif (PDF) – A4 dikey: malzeme/kesim ücreti, elle girilen toplam tutar, yuvarlama,
  iskonto, KDV, KDV tevkifatı, koşullar, imza blokları
- Kesim föyü (PDF) – atölye için adım adım kesim ölçüleri + "Yapıldı" kutuları
- Parça etiketleri (PDF) – A4, 3×9 etiket, renk şeritli
- Excel (.xlsx) – Özet / Kesim Planı / Parça Listesi sayfaları
- Plan görseli (PNG, 1800 px) ve panoya kopyalama
- Parça listesi (CSV)

### Öne çıkanlar (C# sürümüyle aynı)
- Her "profil cinsi + kalınlık" ayrı grup; kerf parça arası, kırpma baş/son.
- Algoritma: FFD + BFD + rastgele karıştırmalı yerel arama (deterministik tohum).
- Birden fazla stok boyu; her Boy Profil içeriğine yetecek en kısa boya indirilir.
- kg/m ve Fiyat/m → ağırlık ve maliyet raporu; kg/m otomatik hesap (çelik/paslanmaz/alüminyum).
- Teklif sayfası: malzeme tedariki (firma/müşteri), testere/lazer fiyatları,
  ek kalemler (nakliye, kaynak…), iskonto, KDV, KDV tevkifatı (2/10 … 9/10),
  para birimi, varsayılan olarak kaydetme.
- **Toplam ücret + yuvarlama (ters hesap)**: "Elle girilen tutar" (KDV hariç/dahil)
  seçildiğinde yazdığınız tutar teklifin toplamı olur; genel toplam seçtiğiniz adıma
  yuvarlanır ve malzeme/kesim **birim fiyatları bu nihai tutara göre otomatik ayarlanır**
  (ek kalemler sabit kalır). Kalemlerin toplamı her zaman yazdığınız tutara eşittir.
- Geri al / yinele (Ctrl+Z / Ctrl+Y), otomatik kayıt + çökme kurtarma,
  son projeler, Ctrl+N/O/S, Ctrl+D (çoğalt), F5 (hesapla).
- Toplu giriş (`Ad Boy Adet` / `Boy x Adet` / sekmeyle tam satır), yapıştır,
  birleştir, sırala, toplu düzenle, üretim adedi (set çarpanı).

### Kolay parça girişi
- **Tek satırda tüm alanlar**: Parça Adı, Boy, Adet, Profil Cinsi ve Profil Kalınlığı
  yan yana tek satırdadır; Boy yazıp Enter'a basmak yeterli, "1200x4" = 4 adet.
- **Canlı önizleme**: yazdıkça altında "Eklenecek: P10 • 20x10 / 2 mm •
  1300 mm × 5 adet" satırı güncellenir; geçersiz yazımda kırmızı uyarı verir.
- **Otomatik ad**: Parça adı boş bırakılırsa P1, P2, … olarak kendiliğinden verilir.
- **Çift tık ile forma al**: tablodaki bir satıra çift tıklayınca satır hızlı
  giriş formuna yüklenir; boy değiştirip Enter'la yeni ölçü ekleyebilirsiniz.
- **Son eklenen satır vurgusu**: eklenen satır yeşil zemin + işaretle belirtilir
  ve tabloda otomatik görünüre kaydırılır.
- **Ctrl+Enter ile toplu ekleme**: Toplu giriş metnini tek tuşla listeye ekler.
- **Pencereler Escape / arka plan tıklamasıyla kapanır** (bilgi, onay, "aynı
  parça" soruları).
- **Renk açıklaması hep görünür**: Yerleşim Planı sayfasında parça renkleri,
  kerf payı ve kırpma lejantı planın üstünde durur (kaydırılsa bile
  kaybolmaz).
- Plan görünümünde parçalar koyu kenarlıklı çizilir (bitişik aynı renk parçalar
  C# WinForms görünümündeki gibi net ayrışır).
- **Sağ sekme bölmesi**: kesim ayarları ve grup dağılımı giriş tablosunun yanında;
  parça girerken alan kaybolmaz, tüm değerler tek yerden yönetilir.

## Proje dosyası uyumluluğu

Depoda örnek bir proje dosyası vardır: `ornek-proje.pnest` (C# biçiminde;
"Dosya > Aç..." ile açıp deneyebilirsiniz).

`.pnest` (JSON) dosyaları **C# sürümüyle birebir uyumludur**:
- Alan adları PascalCase (`Parts`, `Stocks`, `Settings.Kerf`, `Quote.Withholding` …),
- `Supplier`, `Basis`, `Method`, `CutMode` enum'ları sayı (0/1/2) olarak yazılır,
- girintili UTF-8 JSON.

Yani C# WinForms sürümüyle kaydedilmiş bir projeyi Rust sürümünde (ve tersini) açabilirsiniz.
Uygulama ayarları Windows'ta `%APPDATA%\ProfilNesting` klasöründe tutulur
(`quote-defaults.json`, `company.json`, `autosave.pnest`, `recent.txt`).

## Çift dil (TR/EN), Hakkında ve güncelleme

- **Dil seçimi:** Hakkında penceresinden (sol menünün altındaki "Hakkında"
  düğmesi) Türkçe / English seçilir; tercih `settings.json` içinde kalıcıdır.
  Arayüz, PDF/Excel/PNG çıktı etiketleri ve teklif metni seçilen dile göre
  üretilir (`src/i18n.rs` sözlüğü TR anahtarlıdır; eksik dizgeler Türkçe kalır).
- **Hakkında:** Uygulama adı, sürüm, GitHub deposu bağlantıları ve dil seçimi.
- **Güncelleme modülü:** Açılışta ve "Kontrol et" düğmesiyle GitHub Releases
  API'sine bakar (`src/update.rs`); yeni sürüm varsa Hakkında penceresi açılır
  ve "Sürümler sayfası" düğmesi tarayıcıda
  <https://github.com/ufuqum/profil-nesting-rs/releases/latest> sayfasını açar.
  Güncelleme daima GitHub sayfası üzerinden yapılır; uygulama içinde dosya
  indirilmez.

## Kaynak yapısı

```
src/
  main.rs     eframe giriş noktası, pencere simgesi
  app.rs      uygulama durumu + tüm eylemler (C# MainForm iş mantığı)
  ui.rs       egui arayüzü (C# MainForm/Ui.cs/PlanPanel karşılığı)
  models.rs   veri modelleri (C# Models.cs), renk paleti
  engine.rs   kesim optimizasyonu (C# NestingEngine.cs)
  parser.rs   serbest satır çözümleyici (C# PartParser.cs)
  project.rs  proje kaydet/aç + CSV (C# ProjectIO.cs)
  quote.rs    teklif hesaplayıcı + varsayılanlar + firma profili (C# Quote.cs)
  pdf.rs      PDF üretimi: plan, kesim föyü, etiket, teklif (printpdf + fontdue)
  excel.rs    .xlsx yazma (rust_xlsxwriter) ve okuma (calamine)
  render.rs   plan görseli PNG (tiny-skia) + pencere simgesi üretimi
  fonts.rs    font yükleme: gömülü Liberation Sans, yoksa sistem fontu (Arial)
  fmt.rs      Türkçe sayı biçimlendirme (1.234,56)
  util.rs     tarih/saat yardımcıları
```

Bağımlılıklar: `eframe/egui` (arayüz), `printpdf` (PDF), `fontdue` (metin ölçümü),
`tiny-skia` (PNG), `rust_xlsxwriter` + `calamine` (Excel), `rfd` (dosya pencereleri),
`arboard` (pano), `serde`/`serde_json` (proje dosyası), `chrono` (tarih).

PDF ve PNG çıktılarında **Liberation Sans** gömülür (Arial metrik uyumlu;
SIL Open Font License 1.1 ile dağıtılabilir). Fontlar `assets/fonts/` altında,
`app.ico` depo kökünde durur; `build.rs` fontları derlemeye gömer ve Windows'ta
simgeyi .exe'ye işler. Ağaçta font yoksa (ör. yalnızca kaynak kopyalandıysa)
`src/fonts.rs` çalışma anında sistem fontuna düşer: Windows'ta Arial, Linux'ta
Liberation Sans — tümü metrik uyumludur, çıktı düzeni değişmez.

## C# sürümünden farklar

- Arayüz egui ile baştan tasarlandı (v2): rozetli koyu kenar menüsü, kart tabanlı
  sayfalar, başlık bandı zebra desenli ve hover vurgulu tablolar, her satırda sıra
  numarası ve hızlı silme (×), istatistik kartları, boş durum yer tutucuları.
- Stok tablosuna "+ Satır ekle" düğmesi eklendi (C#'ta boş satır eklemek
  DataGridView'in son satırı üzerinden yapılıyordu).
- C# sürümündeki "Artık Stoğu" sayfası kaldırıldı; hesaplama yalnızca tanımlı
  stok boylarıyla yapılır. `.pnest` dosyalarındaki eski artık verileri sorun
  çıkarmaz (yoksayılır).
- KDV oranı serbest metin alanı + hazır 0/1/10/20 seçeneği; tevkifat "Yok/2/10/…/9/10" + elle giriş.
- Plan PNG çıktısı C# ile aynı düzeni kullanır (çözünürlük 1800 px).
- Plan PNG metinleri 4 kat süperörneklenerek çizilir (fontdue glifleri küçük
  puntolarda çamurlaşıyordu; artık kenarlar pürüzsüz, harfler net okunur).
- Veri dosyaları, ayar klasörü ve rapor içerikleri C# sürümüyle aynıdır.

## Lisans

MIT — [LICENSE](LICENSE).
