@echo off
setlocal
cd /d "%~dp0"
where cargo.exe >nul 2>nul || goto :norust
where dotnet.exe >nul 2>nul || goto :nodotnet
set "OUT=%CD%\dist"
set "CARGO_TARGET_DIR=%CD%\asi\target"
if exist "%OUT%" (
  echo Output folder dist already exists. Move it out of the source tree to build again.
  goto :fail
)
where node.exe >nul 2>nul
if errorlevel 1 goto :rust
node.exe --test tests\player.cjs || goto :fail
:rust
set "ERRORLEVEL="
pushd asi || goto :fail
cargo.exe test --lib --locked --release --target x86_64-pc-windows-msvc -- --test-threads=1
if not "%ERRORLEVEL%"=="0" goto :rustfail
cargo.exe build --lib --locked --release --target x86_64-pc-windows-msvc
if not "%ERRORLEVEL%"=="0" goto :rustfail
popd
dotnet.exe publish player\CloudPlayer.csproj -c Release -r win-x64 --self-contained true -o "%OUT%\CloudPlayer"
if not "%ERRORLEVEL%"=="0" goto :fail
if not exist "%OUT%\CloudPlayer\CloudPlayer.exe" goto :fail
if not exist "%OUT%\CloudPlayer\www\index.html" goto :fail
if not exist "%OUT%\CloudPlayer\www\radio.js" goto :fail
copy /y "asi\target\x86_64-pc-windows-msvc\release\vi_radio.dll" "%OUT%\soundcloud_radio.asi" >nul || goto :fail
for %%F in (soundcloud_radio.toml LICENSE README.md RU_README.md CHANGELOG.md) do (
  copy /y "%%F" "%OUT%\" >nul || goto :fail
)
xcopy "docs\*" "%OUT%\docs\" /E /I /Y >nul || goto :fail
powershell.exe -NoProfile -NonInteractive -Command "$ErrorActionPreference='Stop'; $p=(Resolve-Path -LiteralPath 'dist').Path; $list=Get-ChildItem -LiteralPath $p -File -Recurse; $list | Sort-Object FullName | ForEach-Object { (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()+'  '+$_.FullName.Substring($p.Length+1) } | Set-Content -LiteralPath 'dist\SHA256SUMS.txt' -Encoding UTF8" || goto :fail
echo Build complete. See dist and README.md
if not defined CI pause
exit /b 0
:rustfail
echo Rust tests or build failed with exit code %ERRORLEVEL%.
popd
goto :fail
:norust
echo Rustup and the MSVC Rust toolchain are required. See README.md
goto :fail
:nodotnet
echo Install .NET 8 SDK x64. See README.md
:fail
echo Build failed. Do not copy partial output. See the first error above.
if not defined CI pause
exit /b 1
