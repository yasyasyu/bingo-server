# 当日用の release フォルダを作る
#   release/
#   ├── backend.exe   ← ダブルクリックで起動 (画面と API を両方配信する)
#   ├── dist/         ← フロントエンドのビルド結果
#   └── prize.txt     ← 景品数 (あみだくじ)
#
# 使い方: PowerShell 7 で  ./scripts/build-release.ps1
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true   # npm や cargo が失敗したら止める (PS 7.3+)
$root = Split-Path -Parent $PSScriptRoot

Push-Location "$root/frontend"
try { npm ci; npm run build } finally { Pop-Location }

Push-Location "$root/backend"
try { cargo build --release } finally { Pop-Location }

$out = "$root/release"
if (Test-Path $out) { Remove-Item $out -Recurse -Force }
New-Item -ItemType Directory $out | Out-Null
Copy-Item "$root/backend/target/release/backend.exe" $out
Copy-Item "$root/frontend/dist" "$out/dist" -Recurse
if (Test-Path "$root/backend/prize.txt") { Copy-Item "$root/backend/prize.txt" $out }
Write-Host "release/ に出力しました: $out"
