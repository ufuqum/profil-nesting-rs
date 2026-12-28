# Değişiklik Günlüğü

Bu dosya, projedeki önemli değişiklikleri listeler.
Biçim [Keep a Changelog](https://keepachangelog.com/tr/1.1.0/) temel alınarak
tutulur; sürüm numaraları [Semantic Versioning](https://semver.org/lang/tr/)
izler.

## [Yayınlanmamış]

<<<<<<< HEAD
=======
<<<<<<< HEAD
>>>>>>> c440ad791cd7577bf64611c8d91bf5672faf4d2d
## [1.12.4] - 2026-12-25

### Değiştirildi (performans)
- **Gerçek ölçekte ölçtüm**: ~600 satır/~2300 parçalık bir projede hesaplama
  ~1,6 sn, ~2000 satır/~9600 parçalık bir projede ~7,4 sn sürüyor (bkz.
  `engine.rs::test_buyuk_olcek_600_satir`). Bu, önceki "muhtemelen çok hızlı,
  thread'lemeye değmez" varsayımımı yanlışladı.
- **HESAPLA/F5 artık gerçek arka plan thread'inde çalışıyor** (önceki sürümde
  yalnız tıklama anında bir kare spinner gösterilip hesaplama yine aynı
  karede arayüzü donduruyordu). Hesaplama süresince arayüz tepkimeye devam
  ediyor, "Hesaplanıyor..." + spinner gösteriliyor, bitince plan sayfasına
  geçiliyor. PDF/Excel/PNG dışa aktarım akışları (`export_*_dialog`) kasıtlı
  olarak senkron bırakıldı — zaten ardından engelleyici bir dosya kaydetme
  penceresi açıyorlar, threadlemenin getirisi yok.
- Yeni test: `engine.rs::test_buyuk_olcek_600_satir` — 20 grup × 30 satır
  (~2300 parça) ile motorun makul sürede bitip her parçanın (reddedilen
  dahil) bir yere düştüğünü doğruluyor.

### Not (araştırma)
- Kod imzalama için ücretsiz, gerçek bir seçenek bulundu: SignPath Foundation
  (açık kaynak projeleri için). Başvuru depo sahibinin kendisini gerektiriyor;
  ayrıntı [CONTRIBUTING.md](CONTRIBUTING.md)'de.

<<<<<<< HEAD
=======
=======
>>>>>>> b5f143dcaa7b1014cf83a3b59f9573df8b9f72db
>>>>>>> c440ad791cd7577bf64611c8d91bf5672faf4d2d
## [1.12.3] - 2026-12-22

### Değiştirildi (arayüz)
- "Profil cinsi" hazır seçenekler oku (`preset_handle`) yeniden tasarlandı:
  boşta sabit, kutulu/çerçeveli bir buton yerine artık kutusuz, yalnız ince
  bir ok simgesi; üzerine gelince yumuşak bir vurgu (accent) dolgusu ve
  koyulaşan ok rengiyle tıklanabilir olduğu belli oluyor. "Parça girişi"
  formu, tablo satırları ve toplu düzenle dahil tüm kullanım yerlerini
  kapsıyor (tek ortak fonksiyon).

## [1.12.2] - 2026-12-21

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



### Düzeltildi (koyu tema ince ayar)
- Tablo başlık bandı (`TABLE_HEAD`) koyu modda yanlışlıkla neredeyse beyaza
  dönüyordu (bir dolgu rengiydi, metin rengi gibi ele alınmıştı); artık her
  iki temada da aynı koyu slate bandı olarak kalıyor.
- `KERF_RED`, yerleşim planı çiziminde kullanıldığından (o çizim her zaman
  sabit/açık "kağıt" görünümünde kalır) temadan bağımsız sabit yapıldı.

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
