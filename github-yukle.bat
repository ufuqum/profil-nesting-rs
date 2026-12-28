@echo off
setlocal EnableExtensions EnableDelayedExpansion
cd /d "%~dp0"
title Profil Nesting (Rust) - GitHub'a Yukleme

set "REPO_URL=https://github.com/ufuqum/profil-nesting-rs.git"
set "BRANCH=main"

echo ==================================================
echo    GitHub'a Yukleme - ufuqum/profil-nesting-rs
echo ==================================================
echo.

REM ------------------------------------------------------------
REM 1) git kurulu mu?
REM ------------------------------------------------------------
where git >nul 2>nul
if not %errorlevel%==0 (
    echo HATA: Bu bilgisayarda "git" bulunamadi.
    echo.
    echo Lutfen https://git-scm.com/download/win adresinden Git'i kurun,
    echo kurulumdan sonra bu dosyayi tekrar calistirin.
    echo.
    pause
    exit /b 1
)

REM ------------------------------------------------------------
REM 2) kullanici adi / e-posta ayarli mi (ilk kullanimda gerekir)
REM ------------------------------------------------------------
git config --global user.name >nul 2>nul
if not %errorlevel%==0 (
    set /p GIT_NAME="GitHub kullanici adiniz (ornek: ufuqum): "
    git config --global user.name "!GIT_NAME!"
)
git config --global user.email >nul 2>nul
if not %errorlevel%==0 (
    set /p GIT_EMAIL="GitHub hesabinizdaki e-posta adresi: "
    git config --global user.email "!GIT_EMAIL!"
)

REM ------------------------------------------------------------
REM 3) depo yoksa baslat
REM ------------------------------------------------------------
if not exist ".git" (
    echo [1/5] Git deposu baslatiliyor ...
    git init
    git branch -M %BRANCH%
) else (
    echo [1/5] Mevcut git deposu kullaniliyor.
)

REM ------------------------------------------------------------
REM 4) .gitignore yoksa olustur (derleme ciktisi / gecici dosyalar haric)
REM ------------------------------------------------------------
if not exist ".gitignore" (
    echo [2/5] .gitignore olusturuluyor ...
    (
        echo /target/
        echo /dist/
        echo *.pdb
    ) > .gitignore
)

REM ------------------------------------------------------------
REM 5) uzak adresi (origin) ayarla
REM ------------------------------------------------------------
git remote get-url origin >nul 2>nul
if %errorlevel%==0 (
    echo [3/5] origin adresi guncelleniyor: %REPO_URL%
    git remote set-url origin "%REPO_URL%"
) else (
    echo [3/5] origin ekleniyor: %REPO_URL%
    git remote add origin "%REPO_URL%"
)

REM ------------------------------------------------------------
REM 6) degisiklikleri ekle ve kaydet
REM ------------------------------------------------------------
echo [4/5] Degisiklikler ekleniyor ve kaydediliyor ...
for /f "tokens=3 delims= " %%v in ('findstr /b /c:"version = " Cargo.toml 2^>nul') do echo    Bu klasordeki surum: %%v
git add -A
git commit -m "Profil Nesting (Rust) guncelleme" >nul 2>nul
if errorlevel 1 (
    echo.
    echo    UYARI: Kaydedilecek degisiklik bulunamadi - bu klasordeki dosyalar
    echo    zaten son GitHub gonderisiyle AYNI demektir. Yukaridaki surum
    echo    numarasi beklediginiz surum degilse, buradaki dosyalar guncellenmemis
    echo    olabilir. Ornegin yeni zip'i eski klasorun uzerine cikarirken bazi
    echo    dosyalar, ozellikle README.md, degistirilmeden kalmis olabilir.
    echo    Cozum: bu klasoru tamamen silip son zip'i bos bir klasore yeniden
    echo    acin, sonra bu dosyayi tekrar calistirin.
    echo.
    echo    Degisen/degismeyen dosyalarin tam listesi:
    git status --short
    echo.
)

REM ------------------------------------------------------------
REM 7) uzak depodaki olasi gecmisle birlestir, sonra gonder
REM    (GitHub'da depo bos degil de olusturulmussa - ornegin README ile -
REM    bu adim yerel ve uzak gecmisi birlestirir)
REM ------------------------------------------------------------
echo [5/5] GitHub'a gonderiliyor (ilk seferde tarayicidan giris isteyebilir) ...
git fetch origin %BRANCH% >nul 2>nul
git pull origin %BRANCH% --allow-unrelated-histories --no-edit >nul 2>nul
git push -u origin %BRANCH%
if errorlevel 1 (
    echo.
    echo ==================================================
    echo   GONDERME BASARISIZ
    echo   Olasi nedenler:
    echo    - github.com/ufuqum/profil-nesting-rs adresinde depo
    echo      henuz olusturulmamis olabilir - GitHub'da "New repository"
    echo      ile olusturup tekrar deneyin.
    echo    - Kimlik dogrulama penceresini onaylamamis olabilirsiniz.
    echo    - Uzak depoda bu gonderiyle celisen baska bir gecmis olabilir;
    echo      gerekirse: git push -u origin %BRANCH% --force
    echo      DIKKAT: force, GitHub'daki gecmisin uzerine yazar
    echo ==================================================
    echo.
    pause
    exit /b 1
)

echo.
echo ==================================================
echo    YUKLEME TAMAMLANDI
echo    https://github.com/ufuqum/profil-nesting-rs
echo ==================================================
echo.
pause
