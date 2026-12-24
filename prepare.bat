@echo off
REM Yandex Music Widget — Setup Script for Windows

setlocal EnableDelayedExpansion

echo ============================================
echo   🎵 Yandex Music Widget - Setup
echo ============================================
echo.

REM --- Check if Rust is installed ---
where rustc >nul 2>&1
if %ERRORLEVEL% neq 0 (
    echo [INFO] Installing Rust toolchain...
    choco install rustup --yes || (curl https://sh.rustup.rs -sSf | powershell -ExecutionPolicy ByPass -Argument "-y","--default-host","x86_64-pc-windows-msvc")
)

echo.
echo [INFO] Checking Tauri CLI...
where cargo >nul 2>&1
if %ERRORLEVEL% neq 0 (
    echo [WARN] Cargo not found! Please install Rust first:
    echo       https://rustup.rs/
    goto :error
)

REM --- Install tauri-cli if missing ---
echo [INFO] Installing Tauri CLI...
cargo install tauri-cli@latest --locked

echo.
echo ============================================
echo   ✅ Setup complete!
echo ============================================
echo.
echo You can now run:
echo     cargo tauri dev          — Dev mode (hot reload)
echo     cargo tauri build        — Build release MSI
echo.
endlocal
pause
