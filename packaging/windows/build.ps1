param(
    [ValidateSet("x64", "x86")][string]$Arch = "x64"
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "../..")
$version = $env:QINGZHOU_VERSION
if (!$version) {
    $metadata = cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
    $version = $metadata.packages[0].version
}
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw "Invalid version: $version" }
$env:QINGZHOU_VERSION = $version
$cpu = if ($Arch -eq "x64") { "x86_64" } else { "i686" }
$target = "$cpu-pc-windows-msvc"
rustup target add $target
if ($LASTEXITCODE) { throw "rustup target add failed" }
cargo build --release --locked --target $target
if ($LASTEXITCODE) { throw "cargo build failed" }
cargo test --release --locked --target $target --bin qingzhou
if ($LASTEXITCODE) { throw "cargo test failed" }

$root = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
$binary = (Resolve-Path "$root/$target/release/qingzhou.exe").Path
$bytes = [IO.File]::ReadAllBytes($binary)
$pe = [BitConverter]::ToInt32($bytes, 60)
$machine = [BitConverter]::ToUInt16($bytes, $pe + 4)
$expected = if ($Arch -eq 'x64') { 0x8664 } else { 0x014c }
if ($machine -ne $expected) { throw "Unexpected PE machine: $machine" }
$nsis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe"
if (!(Test-Path -LiteralPath $nsis)) { $nsis = (Get-Command makensis.exe).Source }
New-Item -Type Directory -Force dist/windows | Out-Null
& $nsis /V3 /INPUTCHARSET UTF8 "/DVERSION=$version" "/DARCH=$Arch" "/DBINARY=$binary" packaging/windows/installer.nsi
if ($LASTEXITCODE) { throw "NSIS compilation failed" }

if ($env:GITHUB_ACTIONS -eq "true") {
    $installer = (Resolve-Path "dist/windows/qingzhou-$version-windows-$Arch-setup.exe").Path
    $dir = Join-Path $env:RUNNER_TEMP "QingzhouTest-$Arch"
    $p = Start-Process -FilePath $installer -ArgumentList "/S /D=$dir" -Wait -PassThru -WindowStyle Hidden
    if ($p.ExitCode -or (Get-FileHash "$dir/qingzhou.exe").Hash -ne (Get-FileHash $binary).Hash) {
        throw "Installed binary failed verification"
    }
    $p = Start-Process -FilePath "$dir/Uninstall.exe" -ArgumentList "/S _?=$dir" -Wait -PassThru -WindowStyle Hidden
    if ($p.ExitCode -or (Test-Path "$dir/qingzhou.exe")) { throw "Uninstall failed" }
}
