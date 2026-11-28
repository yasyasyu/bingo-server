# 当日用の release フォルダを作る
#   release/
#   ├── backend.exe   ← ダブルクリックで起動 (画面と API を両方配信する)
#   ├── dist/         ← フロントエンドのビルド結果
#   └── config.toml   ← 設定 (ポート・景品数・シード)
#   (seeds.txt は当日に exe の隣へ置く)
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
# 設定ファイル: backend/config.toml があればそれを、無ければ config.example.toml を使う
if (Test-Path "$root/backend/config.toml") {
    Copy-Item "$root/backend/config.toml" "$out/config.toml"
} else {
    $config = Get-Content "$root/backend/config.example.toml" -Raw
    # 旧形式の prize.txt があれば、その景品数を引き継ぐ
    if (Test-Path "$root/backend/prize.txt") {
        $n = (Get-Content "$root/backend/prize.txt" -Raw).Trim()
        $config = $config -replace '(?m)^prize_count = \d+', "prize_count = $n"
    }
    Set-Content "$out/config.toml" $config -NoNewline
}
Write-Host "release/ に出力しました: $out"
