param([string]$Wix = 'wix')
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    $version = (Get-Content Cargo.toml | Select-String '^version = "(.+)"$').Matches[0].Groups[1].Value
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'Rust build failed' }
    New-Item -ItemType Directory -Path dist -Force | Out-Null
    $name = "Matte-$version-x64"
    & $Wix extension add WixToolset.UI.wixext/4.0.6
    if ($LASTEXITCODE) { throw 'WiX UI extension unavailable' }
    New-Item -ItemType Directory -Path "dist/$name" -Force | Out-Null
    Copy-Item target/release/matte.exe "dist/$name/Matte.exe"
    & $Wix build scripts/Matte.wxs -ext WixToolset.UI.wixext -d "Version=$version" -arch x64 -out "dist/Matte-Setup-x64.msi"
    if ($LASTEXITCODE) { throw 'MSI build failed' }
    Compress-Archive -Path "dist/$name/Matte.exe",Quickstart.md,CHANGELOG.md -DestinationPath "dist/Matte-Portable-x64.zip" -Force
    Get-FileHash -Algorithm SHA256 -Path "dist/$name/Matte.exe","dist/Matte-Portable-x64.zip","dist/Matte-Setup-x64.msi" |
        ForEach-Object { "$($_.Hash.ToLowerInvariant())  $(Split-Path $_.Path -Leaf)" } |
        Set-Content dist/SHA256SUMS.txt -Encoding ascii
} finally { Pop-Location }
