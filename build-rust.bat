@echo off
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1
cd /d c:\home\workspace\toolbox\src-tauri
echo Build-Start: %date% %time%> "%TEMP%\cargo-build.log"
set "CARGO_BIN=%USERPROFILE%\.cargo\bin"
echo CARGO_BIN=%CARGO_BIN%>> "%TEMP%\cargo-build.log"
"%CARGO_BIN%\cargo.exe" build --release >> "%TEMP%\cargo-build.log" 2>&1
echo ExitCode: %errorlevel%>> "%TEMP%\cargo-build.log"
echo Build-Done: %date% %time%>> "%TEMP%\cargo-build.log"
