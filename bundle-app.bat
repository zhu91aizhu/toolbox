@echo off
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1
cd /d c:\home\workspace\toolbox
echo Bundle-Start: %date% %time%> "%TEMP%\tauri-bundle.log"
call npm run tauri build -- --no-bundle >> "%TEMP%\tauri-bundle.log" 2>&1
set BUILD_RC=%errorlevel%
echo ExitCode: %BUILD_RC%>> "%TEMP%\tauri-bundle.log"
if not "%BUILD_RC%"=="0" goto end
powershell -NoProfile -ExecutionPolicy Bypass -Command "$s=Join-Path $env:TEMP 'mzx-stage'; Remove-Item $s -Recurse -Force -ErrorAction SilentlyContinue; $d=Join-Path $s 'mzxtoolbox'; New-Item -ItemType Directory -Path $d -Force | Out-Null; New-Item -ItemType Directory -Path (Join-Path $d 'tools') -Force | Out-Null; Copy-Item 'src-tauri\target\release\mzxtoolbox.exe' (Join-Path $d 'mzxtoolbox.exe') -Force; Compress-Archive -Path $s\* -DestinationPath 'mzxtoolbox_1.0.0_x64.zip' -Force" >> "%TEMP%\tauri-bundle.log" 2>&1
set ZIP_RC=%errorlevel%
echo Zip-Exit: %ZIP_RC%>> "%TEMP%\tauri-bundle.log"
if "%ZIP_RC%"=="0" echo Zip-To-Root: %CD%\mzxtoolbox_1.0.0_x64.zip>> "%TEMP%\tauri-bundle.log"
:end
echo Bundle-Done: %date% %time%>> "%TEMP%\tauri-bundle.log"
