# Değişiklik Günlüğü

Bu dosya, projedeki önemli değişiklikleri listeler.
Biçim [Keep a Changelog](https://keepachangelog.com/tr/1.1.0/) temel alınarak
tutulur; sürüm numaraları [Semantic Versioning](https://semver.org/lang/tr/)
izler.

## [Yayınlanmamış]

<<<<<<< HEAD
### Düzeltildi (koyu tema ince ayar)
- Tablo başlık bandı (`TABLE_HEAD`) koyu modda yanlışlıkla neredeyse beyaza
  dönüyordu (bir dolgu rengiydi, metin rengi gibi ele alınmıştı); artık her
  iki temada da aynı koyu slate bandı olarak kalıyor.
- `KERF_RED`, yerleşim planı çiziminde kullanıldığından (o çizim her zaman
  sabit/açık "kağıt" görünümünde kalır) temadan bağımsız sabit yapıldı.

=======
>>>>>>> cd8c5c8cf7c5b0563ba6badd62b10d51179f24b2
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
