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

## Değişiklik göndermeden önce

1. `cargo test` tüm testleri geçmeli.
2. `cargo clippy` yeni uyarı eklememeli.
3. `cargo fmt` çalıştırılmış olmalı.
4. Davranışı değiştiren her düzeltme/özellik için mümkünse bir test eklenmeli
   (bkz. `engine.rs`, `quote.rs`, `parser.rs`, `project.rs` içindeki
   `#[cfg(test)] mod tests` blokları — örnek alınabilir).
5. Kullanıcıya görünür bir değişiklikse `CHANGELOG.md`'nin "Yayınlanmamış"
   bölümüne bir satır eklenmeli.

## .pnest / C# uyumluluğu

Veri modelleri (`models.rs`, `project.rs`) C# ProfilNesting-CL'nin
`System.Text.Json` çıktısıyla alan alan uyumlu tutulur (PascalCase, 0
varsayılan değerler vb.). Bu alanların anlamını (ör. `StockSetting.Kerf`
alanında 0 = "genel ayarı kullan") değiştiren bir düzenleme, eski `.pnest`
dosyalarının yanlış açılmasına yol açabileceğinden önce bir issue'da
tartışılmalı.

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
git tag v1.12.4
git push origin v1.12.4
```

Bu, `.github/workflows/release.yml` workflow'unu tetikler: Windows
derlemesi otomatik yapılır ve `ProfilNesting-v1.12.4-windows-x64.zip`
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
olarak GitHub Releases'e yüklenir.
