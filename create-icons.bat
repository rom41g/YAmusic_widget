@echo off
REM Создаёт иконки для Tauri приложения

set "ICON_DIR=%~dp0icons"
set "TARI_DIR=C:\AI\gpt_chatsaver\yt-widget\src-tauri\icons"

mkdir "%TARI_DIR%" 2>nul

copy /Y "%ICON_DIR%\icon.svg" "%TARI_DIR%\32x32.png" 2>nul || echo [WARN] Could not copy icon
copy /Y "%ICON_DIR%\icon.svg" "%TARI_DIR%\128x128.png" 2>nul || echo [WARN] Could not copy icon

echo Icons copied to: %TARI_DIR%
dir "%TARI_DIR%"
