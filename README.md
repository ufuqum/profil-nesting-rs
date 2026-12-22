# Profil Nesting – Kesim Planı (Rust / egui)

<<<<<<< HEAD
[![CI](https://github.com/ufuqum/profil-nesting-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/ufuqum/profil-nesting-rs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

=======
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
**Diller / Languages:** [Türkçe](#türkçe) · [English](#english)

---

## Türkçe

C# / WinForms ile yazılmış **ProfilNesting** uygulamasının **Rust** sürümüdür.
Tek boyutlu (1D) profil kesim optimizasyonu yapar; yerleşim planı, kesim föyü,
<<<<<<< HEAD
parça etiketleri, teklif ve Excel çıktıları üretir.

**Sürüm 1.12.3** — ayrıntılar için [CHANGELOG.md](CHANGELOG.md).
Depo: <https://github.com/ufuqum/profil-nesting-rs>

### İçindekiler

- [İndirme](#i̇ndirme)
- [Derleme (Windows)](#derleme-windows)
- [Hızlı başlangıç](#hızlı-başlangıç)
- [Özellikler](#özellikler)
- [Proje dosyası uyumluluğu](#proje-dosyası-uyumluluğu)
- [Katkıda bulunma](#katkıda-bulunma)
- [Lisans](#lisans)

=======
parça etiketleri, teklif ve Excel çıktıları üretir. Modern, kart ve tablo
<<<<<<< HEAD
tabanlı bir tasarım kullanır (yan menü: Parçalar / Stok Boyları / Yerleşim
Planı / Özet / Teklif / Hakkında).

**Sürüm 1.12.3** — Koyu tema, uygulama içinden tek tıkla güncelleme
("İndir ve kur"), parça listesinde arama ve sütun yeniden boyutlandırma,
kesim ayarları profili dışa/içe aktarma. Ayrıntılar için [CHANGELOG.md](CHANGELOG.md).
=======
<<<<<<< HEAD
tabanlı bir tasarım kullanır (yan menü: Parçalar / Stok Boyları / Yerleşim
Planı / Özet / Teklif / Hakkında).

**Sürüm 1.12.2** — Koyu tema, uygulama içinden tek tıkla güncelleme
("İndir ve kur"), parça listesinde arama ve sütun yeniden boyutlandırma,
kesim ayarları profili dışa/içe aktarma. Ayrıntılar için [CHANGELOG.md](CHANGELOG.md).
=======
<<<<<<< HEAD
tabanlı bir tasarım kullanır (yan menü: Parçalar / Stok Boyları / Yerleşim
Planı / Özet / Teklif / Hakkında).

**Sürüm 1.11.1** — Çift dil desteği (Türkçe / İngilizce, tam çeviri), Hakkında
sekmesi ve GitHub üzerinden güncelleme kontrolü eklendi.
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
tabanlı bir tasarım kullanır (yan menü: Parçalar / Yerleşim Planı / Özet /
Teklif / Hakkında).

**Sürüm 1.12.1** — Koyu tema, çift dil desteği (Türkçe / İngilizce, tam çeviri),
arayüz yakınlaştırma, tablo sütunlarını sürükleyerek boyutlandırma ve GitHub
üzerinden güncelleme kontrolü. Bu sürümde ayrıca v1.12.0'da bulunan hatalar
giderildi: Excel Özet sayfasının boş çıkan TOPLAM satırı, «1200 x 4» boşluklu
girişinin yanlış çözümlenmesi, adet sınırları ve donma koruması, CSV özel
karakter kaçışlaması ve bozuk .pnest dosyasında sessiz kalan hata.
<<<<<<< HEAD
=======
=======
tabanlı bir tasarım kullanır (yan menü: Parçalar / Stok Boyları / Yerleşim
Planı / Özet / Teklif / Hakkında).

<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
**Sürüm 1.11.1** — Çift dil desteği (Türkçe / İngilizce, tam çeviri), Hakkında
sekmesi ve GitHub üzerinden güncelleme kontrolü eklendi.
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7

Depo: <https://github.com/ufuqum/profil-nesting-rs>

[![CI](https://github.com/ufuqum/profil-nesting-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/ufuqum/profil-nesting-rs/actions/workflows/ci.yml)

<<<<<<< HEAD
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
### İndirme

En hızlı yol: [Releases](https://github.com/ufuqum/profil-nesting-rs/releases/latest)
sayfasından `ProfilNesting-vX.Y.Z-windows-x64.zip` dosyasını indirip içindeki
<<<<<<< HEAD
`ProfilNesting.exe`'yi çalıştırmak (kurulum gerekmez). Uygulama zaten kurulu
bir sürümü kullanıyorsanız, Hakkında sayfasındaki **"İndir ve kur"** düğmesiyle
tek tıkla güncelleyebilirsiniz.
=======
`ProfilNesting.exe`'yi çalıştırmak (kurulum gerekmez).
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da

> **Not — Windows SmartScreen uyarısı:** .exe imzasız olduğundan (ücretli bir
> kod imzalama sertifikası alınmadı) ilk çalıştırmada Windows
> "Windows bilgisayarınızı korudu" uyarısı gösterebilir. Bu, dosyanın henüz
> yeterince kişi tarafından indirilmemiş olmasından kaynaklanır, kötü amaçlı
> yazılım anlamına gelmez. Devam etmek için **"Daha fazla bilgi"** → **"Yine de
> çalıştır"** seçeneklerine tıklayın. Bu uyarıyı hiç görmek istemiyorsanız
> aşağıdaki "Derleme" adımlarıyla kendi makinenizde derleyebilirsiniz.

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
**Sürüm 1.11.2** — Hakkında sekmesi yenilendi (profesyonel düzen: özellik
karoları, adım ızgarası, ayar formu). Önceki sürümde çift dil desteği
(Türkçe / İngilizce, tam çeviri) ve GitHub üzerinden güncelleme kontrolü
eklenmişti.

Depo: <https://github.com/ufuqum/profil-nesting-rs>

>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
### Derleme (Windows)

Gereksinim: Windows 10/11. Rust kurulu değilse **derlemeyi otomatik kurar**.

1. `build.bat` dosyasını çift tıklayın (veya komut satırından çalıştırın).
2. cargo yoksa betik `rustup-init.exe`'i indirip `stable` aracını kurar
   (kullanıcı klasörüne kurulur, sistem değişikliği yapmaz).
3. `cargo build --release` çalışır; ilk derlemede bağımlılıklar crates.io'dan
   indirilir (internet gerekir, sonraki derlemeler çevrimdışı çalışır).
4. Sonuç: `dist\ProfilNesting.exe` (kurulum gerektirmez, tek dosya).

Derleme çıktısı ayrıca `target\release\ProfilNesting.exe` altında bulunur.
<<<<<<< HEAD
Rust elle kurmak isterseniz: <https://rustup.rs>

Kaynak kodun yapısı, bağımlılıklar ve C# sürümünden farklar için
[CONTRIBUTING.md](CONTRIBUTING.md)'ye bakın.

### Hızlı başlangıç
=======
Testleri çalıştırmak için: `cargo test`.

Rust elle kurmak isterseniz: https://rustup.rs

### Kullanım
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da

1. **Parçalar** sayfasındaki giriş satırında **Parça Adı – Boy – Adet – Profil Cinsi –
   Profil Kalınlığı yan yana** durur; **Boy** yazıp Enter'a basmak yeterli.
   Ad verilmezse otomatik verilir (P1, P2, …); profil cinsi ve kalınlık için en son
   kullanılan değerler uygulanır. BOY alanı şu yazımları anlar:
   `1200`  •  `1.200`  •  `1200x4` (= 4 adet)  •  `A1 1200 4` (= ad + boy + adet).
   (CSV içe aktarma da var: `Ad;Profil;Kalinlik;Boy;Adet` — Araçlar menüsü.)
2. Kesim ayarları (kerf, baş/son kırpma, stok boyu, üretim adedi) giriş
   tablosunun **sağındaki sekmeli bölmede** durur ("Kesim ayarları" / "Gruplar" sekmeleri).
<<<<<<< HEAD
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
- HESAPLA/F5 tıklandığında kısa bir hesaplama göstergesi (spinner) görünür.

#### Teklif ve raporlama
=======
<<<<<<< HEAD
   Gruba özel stok boyu **Stok Boyları** sayfasından değiştirilir ("Ek Boylar": `6500;12000`).
=======
<<<<<<< HEAD
   Gruba özel stok boyu **Stok Boyları** sayfasından değiştirilir ("Ek Boylar": `6500;12000`).
=======
<<<<<<< HEAD
   Gruba özel stok boyu **Stok Boyları** sayfasından değiştirilir ("Ek Boylar": `6500;12000`).
=======
<<<<<<< HEAD
   **Stok boyu tüm gruplar için tek alandan** değiştirilir. Gruba özel stok
   boyları ("Ek Boylar": `6500;12000`), kg/m ve Fiyat/m değerleri arayüzden
   girilemez; yalnızca C# sürümüyle kaydedilmiş eski .pnest dosyalarından okunur.
=======
<<<<<<< HEAD
   **Stok boyu tüm gruplar için tek alandan** değiştirilir. Gruba özel stok
   boyları ("Ek Boylar": `6500;12000`), kg/m ve Fiyat/m değerleri arayüzden
   girilemez; yalnızca C# sürümüyle kaydedilmiş eski .pnest dosyalarından okunur.
=======
   Gruba özel stok boyu **Stok Boyları** sayfasından değiştirilir ("Ek Boylar": `6500;12000`).
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
3. **HESAPLA** → "Yerleşim Planı" sayfasında profil profil plan görünür.
4. **PDF Kaydet** → A4 yatay rapor (genel özet, her grup için plan, parça adı/boy/adet).

#### Dışa aktarımlar (Dışa Aktar menüsü)
- Teklif (PDF) – A4 dikey: malzeme/kesim ücreti, elle girilen toplam tutar, yuvarlama,
  iskonto, KDV, KDV tevkifatı, koşullar, imza blokları
- Kesim föyü (PDF) – atölye için adım adım kesim ölçüleri + "Yapıldı" kutuları
- Parça etiketleri (PDF) – A4, 3×9 etiket, renk şeritli
- Excel (.xlsx) – Özet / Kesim Planı / Parça Listesi sayfaları
- Plan görseli (PNG, 1800 px) ve panoya kopyalama
- Parça listesi (CSV)

#### Öne çıkanlar (C# sürümüyle aynı)
- Her "profil cinsi + kalınlık" ayrı grup; kerf parça arası, kırpma baş/son.
- Algoritma: FFD + BFD + rastgele karıştırmalı yerel arama (deterministik tohum).
- Birden fazla stok boyu; her Boy Profil içeriğine yetecek en kısa boya indirilir.
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
- kg/m ve Fiyat/m → ağırlık ve maliyet raporu; kg/m otomatik hesap (çelik/paslanmaz/alüminyum).
- Teklif sayfası: malzeme tedariki (firma/müşteri), testere/lazer fiyatları,
  ek kalemler (nakliye, kaynak…), iskonto, KDV, KDV tevkifatı (2/10 … 9/10),
  para birimi, varsayılan olarak kaydetme.
- **Toplam ücret + yuvarlama (ters hesap)**: "Elle girilen tutar" (KDV hariç/dahil)
  seçildiğinde yazdığınız tutar teklifin toplamı olur; genel toplam seçtiğiniz adıma
  yuvarlanır ve malzeme/kesim **birim fiyatları bu nihai tutara göre otomatik ayarlanır**
  (ek kalemler sabit kalır). Kalemlerin toplamı her zaman yazdığınız tutara eşittir.
<<<<<<< HEAD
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

=======
- Geri al / yinele (Ctrl+Z / Ctrl+Y), otomatik kayıt + çökme kurtarma,
  son projeler, Ctrl+N/O/S, Ctrl+D (çoğalt), F5 (hesapla).
- Toplu giriş (`Ad Boy Adet` / `Boy x Adet` / sekmeyle tam satır), yapıştır,
  birleştir, sırala, toplu düzenle, üretim adedi (set çarpanı).

#### Kolay parça girişi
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

>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
### Proje dosyası uyumluluğu

Depoda örnek bir proje dosyası vardır: `ornek-proje.pnest` (C# biçiminde;
"Dosya > Aç..." ile açıp deneyebilirsiniz).

<<<<<<< HEAD
`.pnest` (JSON) dosyaları **C# sürümüyle birebir uyumludur** — bir projeyi C#
WinForms sürümünde kaydedip Rust sürümünde (ve tersini) açabilirsiniz. Uygulama
ayarları Windows'ta `%APPDATA%\ProfilNesting` klasöründe tutulur
(`quote-defaults.json`, `company.json`, `autosave.pnest`, `recent.txt`,
`settings.json`). Ayrıntılar için [CONTRIBUTING.md](CONTRIBUTING.md).

### Katkıda bulunma

Hata bildirimi, öneri ve kod katkısı için [CONTRIBUTING.md](CONTRIBUTING.md)'ye
bakın (geliştirme ortamı, kaynak yapısı, test kuralları, sürüm yayınlama).
=======
`.pnest` (JSON) dosyaları **C# sürümüyle birebir uyumludur**:
- Alan adları PascalCase (`Parts`, `Stocks`, `Settings.Kerf`, `Quote.Withholding` …),
- `Supplier`, `Basis`, `Method`, `CutMode` enum'ları sayı (0/1/2) olarak yazılır,
- girintili UTF-8 JSON.

Yani C# WinForms sürümüyle kaydedilmiş bir projeyi Rust sürümünde (ve tersini) açabilirsiniz.
Uygulama ayarları Windows'ta `%APPDATA%\ProfilNesting` klasöründe tutulur
(`quote-defaults.json`, `company.json`, `autosave.pnest`, `recent.txt`).

### Çift dil (TR/EN), Hakkında ve güncelleme

- **Dil seçimi:** Hakkında sekmesinden (sol menünün altındaki "Hakkında"
  düğmesi) Türkçe / English seçilir; tercih `settings.json` içinde kalıcıdır.
  Arayüz, PDF/Excel/PNG çıktı etiketleri ve teklif metni seçilen dile göre
  üretilir (`src/i18n.rs` sözlüğü TR anahtarlıdır; eksik dizgeler Türkçe kalır).
- **Hakkında:** Uygulama adı, sürüm, GitHub deposu bağlantıları, dil seçimi ve
  güncelleme kontrolü.
- **Güncelleme modülü:** Açılışta ve "Kontrol et" düğmesiyle GitHub Releases
  API'sine bakar (`src/update.rs`); yeni sürüm varsa Hakkında sekmesinde
  "Sürümler sayfası" düğmesi tarayıcıda
  <https://github.com/ufuqum/profil-nesting-rs/releases/latest> sayfasını açar.
  Güncelleme daima GitHub sayfası üzerinden yapılır; uygulama içinde dosya
  indirilmez.

### Kaynak yapısı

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

### C# sürümünden farklar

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
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da

### Lisans

MIT — [LICENSE](LICENSE).

---

## English

This is the **Rust** version of the **ProfilNesting** application originally written
in C# / WinForms. It performs one-dimensional (1D) profile cutting optimization and
<<<<<<< HEAD
produces layout plans, cutting sheets, part labels, quotes and Excel outputs.

**Version 1.12.3** — see [CHANGELOG.md](CHANGELOG.md) for details.
Repository: <https://github.com/ufuqum/profil-nesting-rs>

### Table of contents

- [Download](#download)
- [Build (Windows)](#build-windows)
- [Quick start](#quick-start)
- [Features](#features)
- [Project file compatibility](#project-file-compatibility)
- [Contributing](#contributing)
- [License](#license)

=======
produces layout plans, cutting sheets, part labels, quotes and Excel outputs. It uses
<<<<<<< HEAD
a modern, card- and table-based design (side menu: Parts / Stock Bars / Layout Plan /
Summary / Quote / About).

**Version 1.12.3** — Dark theme, one-click in-app updating ("Download and
install"), part-list search and resizable table columns, cutting-settings
profile export/import. See [CHANGELOG.md](CHANGELOG.md) for details.
=======
<<<<<<< HEAD
a modern, card- and table-based design (side menu: Parts / Stock Bars / Layout Plan /
Summary / Quote / About).

**Version 1.12.2** — Dark theme, one-click in-app updating ("Download and
install"), part-list search and resizable table columns, cutting-settings
profile export/import. See [CHANGELOG.md](CHANGELOG.md) for details.
=======
<<<<<<< HEAD
a modern, card- and table-based design (side menu: Parts / Stock Bars / Layout Plan /
Summary / Quote / About).

**Version 1.11.1** — Bilingual support (Turkish / English, fully translated UI),
an About tab and GitHub-based update checking were added.
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7

Repository: <https://github.com/ufuqum/profil-nesting-rs>

>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
### Download

The fastest way: download `ProfilNesting-vX.Y.Z-windows-x64.zip` from the
[Releases](https://github.com/ufuqum/profil-nesting-rs/releases/latest) page
<<<<<<< HEAD
and run the `ProfilNesting.exe` inside it (no installation needed). Already
have it installed? Use the **"Download and install"** button on the About
page to update in one click.
=======
and run the `ProfilNesting.exe` inside it (no installation needed).
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da

> **Note — Windows SmartScreen warning:** the .exe is unsigned (no paid code
> signing certificate), so on first run Windows may show a
> "Windows protected your PC" warning. This is because the file hasn't yet
> been downloaded by enough people to build reputation, not because it's
> malicious. Click **"More info"** → **"Run anyway"** to proceed. If you'd
> rather not see this warning at all, build it yourself on your own machine
> using the steps below.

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
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
a modern, card- and table-based design (side menu: Parts / Layout Plan /
Summary / Quote / About).

**Version 1.12.1** — Dark theme, bilingual support (Turkish / English, fully
translated UI), UI zoom control, resizable table columns and GitHub-based
update checking. This release also fixes the defects found in v1.12.0: the
blank TOTAL row of the Excel summary sheet, the misparsed `1200 x 4` spaced
input, quantity limits with a freeze guard, CSV special-character escaping,
and the silent error on corrupt .pnest files.
<<<<<<< HEAD
=======
=======
a modern, card- and table-based design (side menu: Parts / Stock Bars / Layout Plan /
Summary / Quote / About).

<<<<<<< HEAD
**Version 1.11.1** — Bilingual support (Turkish / English, fully translated UI),
an About tab and GitHub-based update checking were added.
=======
<<<<<<< HEAD
**Version 1.11.1** — Bilingual support (Turkish / English, fully translated UI),
an About tab and GitHub-based update checking were added.
=======
**Version 1.11.2** — The About tab was redesigned (professional layout:
feature tiles, step grid, settings form). The previous release added
bilingual support (Turkish / English, fully translated UI), the About tab
and GitHub-based update checking.
>>>>>>> e8ac39c92e05b08d58aee3f955c0101b4a973fd5
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a

Repository: <https://github.com/ufuqum/profil-nesting-rs>

>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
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
<<<<<<< HEAD
To install Rust manually: <https://rustup.rs>

For the source layout, dependencies and differences from the C# version, see
[CONTRIBUTING.md](CONTRIBUTING.md) (Turkish).

### Quick start
=======
To run the tests: `cargo test`.

To install Rust manually: https://rustup.rs

### Usage
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da

1. On the **Parts** page, the input row shows **Part Name – Length – Qty – Profile
   Type – Profile Thickness side by side**; just type the **Length** and press Enter.
   If no name is given, one is assigned automatically (P1, P2, …); the most recently
   used profile type and thickness values are applied. The LENGTH field understands:
   `1200`  •  `1.200`  •  `1200x4` (= 4 pcs)  •  `A1 1200 4` (= name + length + qty).
   (CSV import is also available: `Ad;Profil;Kalinlik;Boy;Adet` — Tools menu.)
2. Cutting settings (kerf, head/tail trim, stock length, production count) are in the
   **tabbed pane to the right of the input table** ("Cut settings" / "Groups" tabs).
<<<<<<< HEAD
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
=======
<<<<<<< HEAD
   Group-specific stock lengths are edited on the **Stock Bars** page
   ("Extra lengths": `6500;12000`).
=======
<<<<<<< HEAD
   Group-specific stock lengths are edited on the **Stock Bars** page
   ("Extra lengths": `6500;12000`).
=======
<<<<<<< HEAD
   Group-specific stock lengths are edited on the **Stock Bars** page
   ("Extra lengths": `6500;12000`).
=======
<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
   The **stock length is a single field that applies to all groups**.
   Group-specific stock lengths ("Extra lengths": `6500;12000`), kg/m and
   Price/m values cannot be entered in the UI; they are only read from older
   .pnest project files saved with the C# version.
<<<<<<< HEAD
=======
=======
   Group-specific stock lengths are edited on the **Stock Bars** page
   ("Extra lengths": `6500;12000`).
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
3. **CALCULATE** → the plan appears profile by profile on the "Layout Plan" page.
4. **Save PDF** → A4 landscape report (general summary, plan per group, part
   name/length/qty).

#### Exports (Export menu)
- Quote (PDF) – A4 portrait: material/cutting charges, manually entered total,
  rounding, discount, VAT, VAT withholding, terms, signature blocks
- Cutting sheet (PDF) – step-by-step cutting measurements for the workshop +
  "Done" checkboxes
- Part labels (PDF) – A4, 3×9 labels, with color strips
- Excel (.xlsx) – Summary / Cutting Plan / Part List sheets
- Plan image (PNG, 1800 px) and clipboard copy
- Part list (CSV)

#### Highlights (same as the C# version)
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
- Every "profile type + thickness" is a separate group; kerf between parts,
  head/tail trim.
- Algorithm: FFD + BFD + local search with random shuffling (deterministic seed).
- Multiple stock lengths; each stock bar is shortened to the shortest length that
  still fits its content.
<<<<<<< HEAD
- **Color legend always visible**: on the Layout Plan page, part colors, kerf
  allowance and trim legend stay above the plan (they do not disappear when
  scrolling). Parts are drawn with dark borders (adjacent same-colored parts
  are clearly separated).
- A short calculation indicator (spinner) appears when you click CALCULATE/F5.

#### Quotes and reporting
=======
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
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
<<<<<<< HEAD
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
=======
- Undo / redo (Ctrl+Z / Ctrl+Y), autosave + crash recovery,
  recent projects, Ctrl+N/O/S, Ctrl+D (duplicate), F5 (calculate).
- Bulk entry (`Name Length Qty` / `Length x Qty` / tab-separated full row), paste,
  merge, sort, bulk edit, production count (set multiplier).

#### Quick part entry
- **All fields on one line**: Part Name, Length, Qty, Profile Type and Profile
  Thickness sit side by side on a single line; just type the length and press
  Enter; "1200x4" = 4 pcs.
- **Live preview**: as you type, the line below ("To add: P10 • 20x10 / 2 mm •
  1300 mm × 5 pcs") updates; invalid input shows a red warning.
- **Automatic naming**: if the part name is left empty, P1, P2, … are assigned
  automatically.
- **Double-click to load into the form**: double-clicking a table row loads it
  into the quick entry form; change the length and press Enter to add a new
  measurement.
- **Last added row highlight**: the added row is marked with a green background +
  marker and is automatically scrolled into view in the table.
- **Ctrl+Enter for bulk add**: adds the bulk entry text to the list with a single
  keystroke.
- **Dialogs close with Escape / background click** (info, confirmation,
  "duplicate part" questions).
- **Color legend always visible**: on the Layout Plan page, part colors,
  kerf allowance and trim legend stay above the plan (they do not disappear
  when scrolling).
- In the plan view, parts are drawn with dark borders (adjacent same-colored parts
  are clearly separated, just like in the C# WinForms view).
- **Right tab pane**: cutting settings and group distribution sit next to the input
  table; the input area never disappears and all values are managed from one place.
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da

### Project file compatibility

The repository contains a sample project file: `ornek-proje.pnest` (in the C#
format; open it with "File > Open..." to try it out).

<<<<<<< HEAD
`.pnest` (JSON) files are **fully compatible with the C# version** — a project
saved with the C# WinForms version can be opened in the Rust version (and vice
versa). Application settings are kept in the `%APPDATA%\ProfilNesting` folder
on Windows (`quote-defaults.json`, `company.json`, `autosave.pnest`,
`recent.txt`, `settings.json`). See [CONTRIBUTING.md](CONTRIBUTING.md) for details.

### Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) (Turkish) for bug reports, suggestions,
code contributions, the development environment, source layout, test
conventions and the release process.
=======
`.pnest` (JSON) files are **fully compatible with the C# version**:
- Field names are PascalCase (`Parts`, `Stocks`, `Settings.Kerf`,
  `Quote.Withholding` …),
- the `Supplier`, `Basis`, `Method`, `CutMode` enums are written as numbers (0/1/2),
- indented UTF-8 JSON.

In other words, a project saved with the C# WinForms version can be opened in the
Rust version (and vice versa). Application settings are kept in the
`%APPDATA%\ProfilNesting` folder on Windows
(`quote-defaults.json`, `company.json`, `autosave.pnest`, `recent.txt`).

### Bilingual (TR/EN), About and updates

- **Language selection:** Turkish / English is chosen on the About tab
  (the "About" button at the bottom of the left menu); the preference is stored
  persistently in `settings.json`. The UI, PDF/Excel/PNG output labels and the
  quote text are produced in the selected language (`src/i18n.rs` uses a
  Turkish-keyed dictionary; missing strings fall back to Turkish).
- **About:** application name, version, GitHub repository links, language
  selection and update check.
- **Update module:** at startup and via the "Check" button it queries the GitHub
  Releases API (`src/update.rs`); if a new version is available, the About tab
  shows a "Releases page" button that opens
  <https://github.com/ufuqum/profil-nesting-rs/releases/latest> in your browser.
  Updates are always performed via the GitHub page; no files are downloaded
  inside the application.

### Source structure

```
src/
  main.rs     eframe entry point, window icon
  app.rs      application state + all actions (C# MainForm business logic)
  ui.rs       egui UI (C# MainForm/Ui.cs/PlanPanel equivalent)
  models.rs   data models (C# Models.cs), color palette
  engine.rs   cutting optimization (C# NestingEngine.cs)
  parser.rs   free-form row parser (C# PartParser.cs)
  project.rs  project save/open + CSV (C# ProjectIO.cs)
  quote.rs    quote calculator + defaults + company profile (C# Quote.cs)
  pdf.rs      PDF generation: plan, cutting sheet, labels, quote (printpdf + fontdue)
  excel.rs    .xlsx writing (rust_xlsxwriter) and reading (calamine)
  render.rs   plan image PNG (tiny-skia) + window icon generation
  fonts.rs    font loading: embedded Liberation Sans, else system font (Arial)
  fmt.rs      Turkish number formatting (1.234,56)
  util.rs     date/time helpers
```

Dependencies: `eframe/egui` (UI), `printpdf` (PDF), `fontdue` (text measurement),
`tiny-skia` (PNG), `rust_xlsxwriter` + `calamine` (Excel), `rfd` (file dialogs),
`arboard` (clipboard), `serde`/`serde_json` (project file), `chrono` (date).

PDF and PNG outputs embed **Liberation Sans** (metric-compatible with Arial;
redistributable under the SIL Open Font License 1.1). The fonts are under
`assets/fonts/`, `app.ico` sits in the repository root; `build.rs` embeds the fonts
into the build and sets the icon on the .exe in Windows. If the fonts are missing
from the tree (e.g. only the source was copied), `src/fonts.rs` falls back to the
system font at runtime: Arial on Windows, Liberation Sans on Linux — all are
metric-compatible, the output layout does not change.

### Differences from the C# version

- The UI was redesigned from scratch with egui (v2): dark edge menu with badges,
  card-based pages, header band, zebra-striped and hover-highlighted tables, row
  numbers and quick delete (×) on every row, statistic cards, empty-state
  placeholders.
- A "+ Add row" button was added to the stock table (in C#, adding an empty row
  was done through the DataGridView's last row).
- The "Remaining Stock" page of the C# version was removed; the calculation is
  done only with defined stock lengths. Old surplus data in `.pnest` files causes
  no problems (it is ignored).
- VAT rate is a free text field + a preset 0/1/10/20 option; withholding
  "None/2/10/…/9/10" + manual entry.
- The plan PNG output uses the same layout as C# (resolution 1800 px).
- Plan PNG texts are drawn with 4× supersampling (fontdue glyphs were muddy at
  small point sizes; now the edges are smooth and the letters are crisp).
- Data files, the settings folder and report contents are the same as the
  C# version.
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da

### License

MIT — [LICENSE](LICENSE).
