@echo off
setlocal EnableExtensions
cd /d "%~dp0"
title Profil Nesting (Rust) - Derleme

echo ==================================================
echo    Profil Nesting (Rust) - Derleme Betigi
echo ==================================================
echo.

REM ------------------------------------------------------------
REM 1) cargo kontrolu: PATH'te var mi, yoksa varsayilan konumda mi?
REM ------------------------------------------------------------
where cargo >nul 2>nul
if %errorlevel%==0 goto :build

if exist "%USERPROFILE%\.cargo\bin\cargo.exe" (
    set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
    goto :build
)

REM ------------------------------------------------------------
REM 2) Rust kurulu degil: rustup'i otomatik indir ve kur
REM ------------------------------------------------------------
echo Rust (cargo) bulunamadi. Otomatik kurulum basliyor.
echo Kurulum konumu: %USERPROFILE%\.cargo  (hakkinizi degistirmez,
echo tum bilesenler kullanici klasorune kurulur, isterseniz
echo "%USERPROFILE%\.cargo\bin\rustup.exe self uninstall" ile kaldirilir.)
echo.

set "RUSTUP=%TEMP%\rustup-init.exe"
set "RUSTUP_URL=https://win.rustup.rs/x86_64"
if /i "%PROCESSOR_ARCHITECTURE%"=="ARM64" set "RUSTUP_URL=https://win.rustup.rs/aarch64"

echo [1/2] rustup-init indiriliyor (%RUSTUP_URL%) ...
where powershell >nul 2>nul
if %errorlevel%==0 (
    powershell -NoProfile -ExecutionPolicy Bypass -Command ^
      "[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -Uri '%RUSTUP_URL%' -OutFile '%RUSTUP%'"
) else (
    certutil -urlcache -split -f "%RUSTUP_URL%" "%RUSTUP%" >nul
)
if not exist "%RUSTUP%" (
    echo.
    echo HATA: rustup-init indirilemedi. Internet baglantinizi kontrol edin
    echo veya Rust'i https://rustup.rs adresinden elle kurun.
    echo.
    pause
    exit /b 1
)

echo [2/2] Rust kuruluyor (varsayilan arac: stable) ...
"%RUSTUP%" -y --default-toolchain stable
if errorlevel 1 (
    echo.
    echo HATA: Rust kurulumu basarisiz oldu.
    echo.
    pause
    exit /b 1
)
del "%RUSTUP%" >nul 2>nul
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
echo Rust kuruldu: 
cargo --version
echo.

REM ------------------------------------------------------------
REM 3) Release derlemesi
REM ------------------------------------------------------------
:build
echo Derleme basliyor (cargo build --release) ...
echo Ilk derlemede bagimliliklar crates.io'dan indirilir, internet gerekir.
echo Bu bir GUI uygulamasidir; derleme birkaç dakika surebilir.
echo.
cargo build --release
if errorlevel 1 (
    echo.
    echo ==================================================
    echo   DERLEME BASARISIZ - hatalar yukarida listelendi
    echo   "cargo check" ile de deneyebilirsiniz.
    echo ==================================================
    echo.
    pause
    exit /b 1
)

REM ------------------------------------------------------------
REM 4) exe'yi dist klasorune kopyala
REM ------------------------------------------------------------
if not exist dist mkdir dist
copy /y "target\release\ProfilNesting.exe" "dist\ProfilNesting.exe" >nul
echo.
echo ==================================================
echo    DERLEME TAMAMLANDI
echo    Uygulama : %cd%\dist\ProfilNesting.exe
echo    Aynen calistirabilirsiniz (kurulum gerekmez).
echo ==================================================
echo.
pause
