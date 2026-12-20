@echo off
rem PDFtoMD starten (Windows). Baut beim ersten Aufruf automatisch.
rem   start.bat            starten
rem   start.bat --rebuild  neu bauen und starten
setlocal
cd /d "%~dp0"
set "BIN=target\release\pdf2md-desktop.exe"

if "%~1"=="--rebuild" goto build
if exist "%BIN%" goto run

:build
where node >nul 2>nul || (echo Fehlt: Node.js - https://nodejs.org & pause & exit /b 1)
where cargo >nul 2>nul || (echo Fehlt: Rust - https://rustup.rs & pause & exit /b 1)
call npm install || (pause & exit /b 1)
call npm run build || (pause & exit /b 1)
cargo build --release || (pause & exit /b 1)

:run
"%BIN%"
