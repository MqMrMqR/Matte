param([string]$Wix = 'wix')
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    $version = (Get-Content Cargo.toml | Select-String '^version = "(.+)"$').Matches[0].Groups[1].Value
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'Rust build failed' }
    New-Item -ItemType Directory -Path dist -Force | Out-Null
    $name = "Matte-$version-x64"
    Copy-Item target/release/matte.exe dist/Matte.exe
    & $Wix build scripts/Matte.wxs -d "Version=$version" -arch x64 -out "dist/$name.msi"
    if ($LASTEXITCODE) { throw 'MSI build failed' }
    Compress-Archive -Path dist/Matte.exe,Quickstart.md,CHANGELOG.md -DestinationPath "dist/$name-portable.zip" -Force
    Get-FileHash -Algorithm SHA256 -Path dist/Matte.exe,"dist/$name-portable.zip","dist/$name.msi" |
        ForEach-Object { "$($_.Hash.ToLowerInvariant())  $(Split-Path $_.Path -Leaf)" } |
        Set-Content dist/SHA256SUMS.txt -Encoding ascii
} finally { Pop-Location }
