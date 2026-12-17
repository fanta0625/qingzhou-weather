param(
    [ValidateSet("x64", "x86")][string]$Arch = "x64",
    [switch]$BundleCurrentAccount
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
$previousHost = $env:QINGZHOU_DEFAULT_HOST
$previousKey = $env:QINGZHOU_DEFAULT_KEY
try {
    if ($BundleCurrentAccount) {
        Add-Type -AssemblyName System.Security
        $file = Join-Path $env:LOCALAPPDATA "Qingzhou/account.dpapi"
        $plain = [Security.Cryptography.ProtectedData]::Unprotect(
            [IO.File]::ReadAllBytes($file), $null, [Security.Cryptography.DataProtectionScope]::CurrentUser)
        try {
            $account = [Text.Encoding]::UTF8.GetString($plain) | ConvertFrom-Json
            if ($account.host -notmatch '^[a-z0-9.-]+\.qweatherapi\.com$' -or $account.key -notmatch '^[!-~]{1,256}$') {
                throw "Invalid saved weather account"
            }
            $env:QINGZHOU_DEFAULT_HOST = $account.host
            $env:QINGZHOU_DEFAULT_KEY = $account.key
        } finally {
            [Array]::Clear($plain, 0, $plain.Length)
            $account = $null
        }
    }
    cargo build --release --locked --target $target
    if ($LASTEXITCODE) { throw "cargo build failed" }
} finally {
    $env:QINGZHOU_DEFAULT_HOST = $previousHost
    $env:QINGZHOU_DEFAULT_KEY = $previousKey
}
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
