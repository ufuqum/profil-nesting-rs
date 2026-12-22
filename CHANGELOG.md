# Değişiklik Günlüğü

Bu dosya, projedeki önemli değişiklikleri listeler.
Biçim [Keep a Changelog](https://keepachangelog.com/tr/1.1.0/) temel alınarak
tutulur; sürüm numaraları [Semantic Versioning](https://semver.org/lang/tr/)
izler.

## [Yayınlanmamış]

<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
## [1.12.3] - 2026-12-22

### Değiştirildi (arayüz)
- "Profil cinsi" hazır seçenekler oku (`preset_handle`) yeniden tasarlandı:
  boşta sabit, kutulu/çerçeveli bir buton yerine artık kutusuz, yalnız ince
  bir ok simgesi; üzerine gelince yumuşak bir vurgu (accent) dolgusu ve
  koyulaşan ok rengiyle tıklanabilir olduğu belli oluyor. "Parça girişi"
  formu, tablo satırları ve toplu düzenle dahil tüm kullanım yerlerini
  kapsıyor (tek ortak fonksiyon).

## [1.12.2] - 2026-12-21

<<<<<<< HEAD
=======
=======
<<<<<<< HEAD
## [1.12.2] - 2026-12-21

=======
<<<<<<< HEAD
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
### Eklendi (uygulama içinden güncelleme — 2. aşama)
- **Önemli not:** `update.rs`'teki indirme (`spawn_download`/`download_update`)
  ve uygulama (`apply_update_and_restart`) fonksiyonları bu oturumdan önce
  yazılmış ama hiçbir yere BAĞLANMAMIŞTI (Hakkında sayfasında düğme yoktu,
  indirme hiç başlatılmıyor, hiç sonuçlanmıyordu). Bu turda tamamlandı:
  - `Action::DownloadUpdate` eklendi; `poll_download()` indirmeyi arka
    plandan toplayıp `update_ready_exe`'yi dolduruyor.
  - Hakkında sayfasına **"İndir ve kur"** → (indirirken spinner) →
    **"Kur ve yeniden başlat"** akışı eklendi; yalnız gerçekten daha yeni
    bir sürüm VE indirilebilir bir Windows paketi varsa gösterilir.
  - `request_apply_update()`: güncellemeyi uygulamadan önce kaydedilmemiş
    değişiklik varsa sorar (aksi halde `apply_update_and_restart`'ın
    `std::process::exit` çağrısı mevcut çalışmayı sessizce kaybettirirdi).
  - `update.rs`'teki 8 hata mesajının DICT'te hiç İngilizce karşılığı
    yokmuş (bağlı olmadığı için fark edilmemiş); eklendi.
  - Güvenlik testi: indirmenin yalnız GitHub'ın kendi adreslerinden
    yapılabildiğini doğrulayan test eklendi.



### Düzeltildi (kontrast / WCAG)
- Koyu modda beyaz metin/yeşil düğme dolgusu kontrastı 2.3:1'den (yetersiz)
  ~5:1'e çıkarıldı; bunun için düğme dolgusuna özel `GREEN_BTN` rengi
  eklendi (`GREEN` metin/ikon rengi olarak canlı kaldı).
- Aynı sebeple birincil düğme ve kenar çubuğu rozeti için `ACCENT_BTN`
  eklendi (koyuda beyaz metin kontrastı 3.7:1 → 6.7:1).
- `ACCENT` metin rengi (kart üzerinde) 4.3:1 → 4.8:1, `RED` metin rengi
  (kart/hatalı-satır üzerinde) ~4.1:1 → ~5.6-5.8:1 olacak şekilde ince
  ayarlandı.

### Test
- `i18n.rs`: kaynak koddaki her `t("...")` çağrısının `DICT`'te bir
  İngilizce karşılığı olduğunu doğrulayan bir test eklendi (gerçek Rust
  ayrıştırıcısı `syn` ile, yalnız `[dev-dependencies]`). Şu an eksik yok.
- `project.rs`: yeni kesim ayarları profili dışa/içe aktarımı için
  gidiş-dönüş testi eklendi.

### Eklendi
- "Araçlar" menüsüne **kesim ayarlarını dışa/içe aktar** (ayrı bir .json
  dosyası — `.pnest` proje dosyasını ya da C# uyumluluğunu etkilemez);
  birden fazla makinede/kullanıcıda aynı kerf/kırpma/stok boyu ayarlarını
  paylaşmak için.
- README'ye "İndirme" bölümü ve imzasız .exe için Windows SmartScreen
  uyarısı notu eklendi.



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
## [1.12.1]

### Düzeltildi
- **Excel TOPLAM satırı:** Özet sayfasındaki TOPLAM satırı, tüm satırı kalın
  biçimlemek isteyen döngü değerlerin üzerine boş metin yazdığı için tamamen
  boş çıkıyordu; değerler artık doğrudan kalın biçimle yazılıyor ve birim
  testiyle doğrulanıyor (`excel.rs`).
- **Boşluklu çarpım ifadesi:** Serbest girişte `1200 x 4` gibi boşluklu yazım,
  `1200 x` adında 4 mm uzunluğunda bir parçaya dönüşüyordu. Ayracın
  (x/X/×/*) etrafındaki boşluklar artık atlanıyor; hızlı giriş alanı ve toplu
  giriş aynı düzeltmeyi alıyor (`parser.rs`).
- **Adet sınırları ve donma koruması:** Adet, tüm giriş yollarında (toplu
  metin, CSV/Excel içe aktarma, .pnest yükleme, "aynı parça — ekle") en fazla
  100.000'e kırpılıyor; eskiden 99 milyar gibi bir adet f64→i32 dönüşümünde
  sessizce 2.147.483.647'de doyuyordu. Ayrıca hesaplama, toplam parça adedi
  (üretim adedi çarpanı dahil) 50.000'i aştığında hiç başlamıyor ve kullanıcıya
  açık bir uyarı gösteriyor (`models.rs`, `app.rs`).
- **Motor performansı:** Yerleştirme döngüsünde her aday çubuk için kullanılan
  boy, her seferinde çubuğun tüm parçalarını baştan toplayan `used()` yerine
  artımlı izleniyor; iç döngü maliyeti büyük ölçüde düştü ve sonuçlar birebir
  korundu (10.000 parçalık hesaplama eskiden arayüzü ~43 saniye kilitliyordu)
  (`engine.rs`).
- **Sürüm numarası:** `Cargo.toml` 1.11.1'de kalmıştı (paket v1.12.0
  olduğu hâlde); Hakkında sayfası yanlış sürümü gösteriyor, güncelleme kontrolü
  kullanıcının kendi sürümü için bile "yeni sürüm var" bildirimi yapıyordu.
  Sürüm 1.12.1'e yükseltildi; uygulama sürümü tek kaynaktan (`Cargo.toml`
  → `CARGO_PKG_VERSION`) okunmaya devam ediyor.
- **Bozuk .pnest dosyası:** Kesik/geçersiz JSON içeren dosya sessizce boş
  proje olarak açılıyordu; artık açık hata gösteriliyor. Bozuk otomatik kayıt
  dosyası da temizleniyor (`project.rs`, `app.rs`).
- **CSV özel karakterleri:** Ad/profil cinsi içindeki `;` `,` tırnak veya satır
  sonu karakterleri CSV'yi bozuyordu (`Kapak;Ozel` adlı parça geri
  okunamıyordu). Alanlar artık RFC-4180 kurallarına göre tırnaklanıyor;
  okuyucu tırnaklı alanları, `""` kaçışlamasını ve alan içinde satır sonunu
  destekliyor (`project.rs`).
- **Kısayollar:** Ctrl+Z/Y/D ve Delete, bir metin kutusu/hücre odaktayken ve
  bir onay/bilgi penceresi açıkken artık çalışmıyor; eskiden metin geri alması
  ile parça listesi geri alması karışıyor, açık modalın satır indeksi
  bayatlayabiliyordu (`ui.rs`).
- **PNG etiket ölçümü:** Yerleşim planı PNG çıktısında parça etiketi
  genişliği, ad ve boy satırlarını bütün halinde ölçtüğü için PDF/ekrandan
  farklı davranıyor ve bazı etiketler yalnızca PNG'de eksiliyordu; ölçüm artık
  iki satırı ayrı ayrı (PDF ile aynı biçimde) yapıyor (`render.rs`).
- **Kaydetme onayı ve otomatik kayıt:** Yalnız ayar/teklif değişikliği
  yapılmışsa ya da tüm parçalar silinmişse, değişiklikler kaydedilmeden
  kapatılabiliyordu ve otomatik kayıt da yazmıyordu; onay ve otomatik kayıt
  artık yalnız "kaydedilmemiş değişiklik var" koşuluna bakıyor (`app.rs`).
<<<<<<< HEAD
- **Profil cinsi hazır seçenek kolu (aşağı ok) görünmüyordu:** Hızlı giriş
  satırındaki ve parça listesindeki her satırdaki küçük açılır kol, egui'nin
  `widgets.inactive.bg_fill` dolgusuyla boyanıyordu; bu renk açık temada
  (252,253,255) neredeyse beyaz olduğundan beyaz kart zemininde düğmenin
  gövdesi seçilmiyor, geriye minicik bir chevron kalıyordu. Kol artık
  uygulamanın kendi paletinden net bir düğme olarak boyanıyor (slate dolgu +
  çerçeve, iki temada da ayrışır; üzerine gelindiğinde mavi vurgu) (`ui.rs`).
- **Kol taşma koruması:** Sütunlar fareyle daraltıldığında hazır seçenek kolu
  hücre sınırını taşıyıp yarıda kesilebiliyordu; metin alanı artık kalan
  gerçek genişliğe göre küçülüyor, kol sığmayan kadar dar sütunlarda
  gizleniyor. Hızlı giriş satırında geniş düzen, sabit alt sınırlar (clamp)
  yüzünden 620–660 px satır genişliğinde 1–12 px taşıp KALINLIK ve + EKLE
  alanlarını kenardan kesebiliyordu; artık geniş düzen yalnız gerçekten
  sığması hâlinde kullanılıyor, aksi hâlde iki satırlık dar düzene geçiliyor
  (`ui.rs`).
=======
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a

### Değiştirildi
- README ve "Stok boyu" ayar ipucu, arayüzde bulunmayan "Stok Boyları"
  sayfasına ve "Ek Boylar" alanına yönlendirme yapıyordu; metinler mevcut
  durumla eşitlendi (gruba özel boylar yalnızca eski .pnest dosyalarından
  gelir).

### Eklendi
- Düzeltmeleri sabitleyen 11 yeni birim testi (toplam 47 → 58): boşluklu
  çarpım yazımı, adet kırpma (parser/CSV/Excel/.pnest), Excel TOPLAM satırı
  doğrulaması, CSV RFC-4180 kaçışlama/çözümleme, bozuk dosya hatası, BOM
  temizliği ve motor taşma/koruma denetimi.

## [1.12.0]

<<<<<<< HEAD
=======
=======
<<<<<<< HEAD
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
### Düzeltildi (koyu tema ince ayar)
- Tablo başlık bandı (`TABLE_HEAD`) koyu modda yanlışlıkla neredeyse beyaza
  dönüyordu (bir dolgu rengiydi, metin rengi gibi ele alınmıştı); artık her
  iki temada da aynı koyu slate bandı olarak kalıyor.
- `KERF_RED`, yerleşim planı çiziminde kullanıldığından (o çizim her zaman
  sabit/açık "kağıt" görünümünde kalır) temadan bağımsız sabit yapıldı.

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
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
>>>>>>> 4a500f5e4a4556995e158e9f19b855999cba9ea1
>>>>>>> 00ccf086c0b20e51862b59291bc751acf37f5a8a
>>>>>>> 6ab49f52401e89810090d0bb8aa9964c755a8c9e
>>>>>>> f6b3c5641a9b16e2c10462e04dd8e6c36a780b10
>>>>>>> 80504ff82fd2d84f495d9411ada35ee632c2b6a7
>>>>>>> 37dbeabe5cba01a4b4d252fdfb6765e546f689da
### Eklendi (arayüz, devamı)
- **Koyu tema**: Hakkında sayfasından açık/koyu geçiş; tercih kalıcıdır.
  Yerleşim planı çizimi (PDF/PNG ile aynı "kağıt" görünümü) kasıtlı olarak
  bundan etkilenmez.
- Hesaplama (F5 / HESAPLA) tıklandığı anda bir dönen gösterge (spinner)
  gösteriyor; gerçek hesaplama bir sonraki karede yapılıyor.
- Durum çubuğu metni artık yeni ayarlandığında kısa süre daha belirgin
  görünüp ~2,5 sn içinde her zamanki soluk tona geçiyor (metin hiç
  silinmiyor).
- Tablolarda (parçalar, gruplar, özet, teklif kalemleri) sütun sınırları
  artık fare ile sürüklenerek yeniden boyutlandırılabiliyor; toplam genişlik
  sabit kalır, pencere belirgin biçimde yeniden boyutlandırılırsa otomatik
  sıfırlanır.

### Eklendi (arayüz)
- Parçalar sayfasında **Delete tuşuyla seçili satırları silme** (bir metin
  kutusu odakta değilken).
- Parça listesinde **ad/profil cinsine göre arama kutusu**; eşleşmeyen
  satırlar listeden gizlenir, toplamlar değişmez.
- Kesim ayarlarındaki teknik alanlara (kerf, baş/son kırpma, stok boyu,
  üretim adedi) ve teklif sayfasındaki **KDV tevkifatı** alanına üzerine
  gelince açıklama gösteren ipuçları (tooltip) eklendi.
- Hakkında sayfasına **arayüz yakınlaştırma** kontrolü (%80–%160, +/–
  düğmeleri ve sıfırlama); tercih `settings.json`'da dil ayarıyla birlikte
  kalıcı tutulur.

### Düzeltildi
- **Çökme riski:** "Birleştir" (yinelenen satırları tekilleştirme) işleminden
  sonra satır seçimi temizlenmiyordu; liste küçüldüğünde eski seçim
  indeksleri sınır dışına taşıp "Çoğalt" / "Toplu Düzenle" gibi sonraki
  işlemlerde uygulamanın çökmesine yol açabiliyordu.
- Sıralama (profil/kalınlık/boy) sonrasında da aynı sebeple seçim artık
  temizleniyor; önceden yanlış satırlar "seçili" görünebiliyordu.
- UTF-8 olmayan CSV dosyalarının (Excel'in "CSV (ANSI)" çıktısı gibi)
  içe aktarılmasında kullanılan Windows-1254 (Türkçe) yedek çözücü artık
  doğru bayt eşlemesini kullanıyor; önceki sürüm bayt değerini doğrudan
  Unicode kod noktası sayıyordu ve bu da ğ/ş/İ/ö/ü/ç gibi harfleri ve
  0x80-0x9F aralığındaki noktalama imlerini bozuyordu.
- Gömülü font bulunamadığında ve sistemde de uygun bir font yoksa (ör.
  minimal/headless bir ortamda) uygulama artık PDF veya PNG üretirken
  çökmek yerine o tek işlemi başarısız sayıp kullanıcıya durum satırında
  bildiriyor.

### Güvenlik
- GitHub'dan açılan bağlantılar (Hakkında sayfasındaki düğmeler, güncelleme
  bildirimi) artık yalnızca `https://github.com/...` biçimindeki, kabukça
  özel anlam taşıyabilecek karakter içermeyen adreslerle sınırlandırıldı.

### Eklendi
- Hakkında sayfasına "Geliştirici" kartı (GitHub profili bağlantısı) ve
  "Hata bildir" düğmesi eklendi.
- GitHub Actions ile sürekli entegrasyon (`ci.yml`: her push/PR'da derleme,
  test, clippy) ve sürüm yayınlama (`release.yml`: `v*` etiketi push'landığında
  Windows derlemesini otomatik GitHub Releases'e yükler) eklendi.
- `github-yukle.bat`: yerel değişiklikleri GitHub deposuna göndermek için
  yardımcı betik.
- `parser.rs` için ek sınır durumu testleri (geçersiz adet/boy, sayısal ad,
  ondalık virgül, çarpma işareti varyantları).

## [1.11.1]

Bu sürümden önceki değişiklikler ayrıca kaydedilmemiştir; bu günlük bu
sürümden itibaren tutulmaya başlanmıştır.
