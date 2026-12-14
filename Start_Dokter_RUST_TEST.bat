@echo off
setlocal
cd /d "%~dp0"
title Dokter Task Manager - Rust TEST
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed. Install Rustup from https://rustup.rs/
  echo Choose the default stable MSVC toolchain, then run this file again.
  echo Windows C++ Build Tools may also be required.
  start "" "https://rustup.rs/"
  pause
  exit /b 1
)
rustup target add x86_64-pc-windows-msvc
if errorlevel 1 (
  echo Could not install Windows MSVC target.
  pause
  exit /b 1
)
echo Building Dokter Task Manager Native v0.6.13...
echo First build downloads Rust dependencies from crates.io.
cargo build --release --target x86_64-pc-windows-msvc
if errorlevel 1 (
  echo.
  echo Build failed. See the error above. For missing link.exe or SDK,
  echo install Visual Studio Build Tools - Desktop development with C++.
  echo https://visualstudio.microsoft.com/visual-cpp-build-tools/
  pause
  exit /b 1
)
copy /y "target\x86_64-pc-windows-msvc\release\dokter-task-manager.exe" "Dokter Task manager.exe" >nul
if errorlevel 1 (
  echo Could not copy EXE. Close a running Rust TEST instance and try again.
  pause
  exit /b 1
)
start "" "%~dp0Dokter Task manager.exe"
