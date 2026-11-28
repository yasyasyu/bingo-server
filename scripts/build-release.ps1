# 当日用の release フォルダを作る (すでにあれば更新する)
#   release/
#   ├── backend.exe   ← ダブルクリックで起動 (画面と API を両方配信する)
#   ├── dist/         ← フロントエンドのビルド結果
#   ├── config.toml   ← 設定 (ポート・景品数・シード)
#   ├── allow-firewall.cmd / .ps1  ← スマホからつながるようにファイアウォールを許可 (初回に1回)
#   └── data/         ← 抽選履歴などの保存先 (backend.exe が作る)
#   (seeds.txt は当日に exe の隣へ置く)
#
# 入れ替えるのは backend.exe / dist / allow-firewall.* だけ。
# data/ (抽選履歴)、config.toml (手で直した設定)、seeds.txt はそのまま残す。
#
# 使い方: PowerShell 7 で  ./scripts/build-release.ps1
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true   # npm や cargo が失敗したら止める (PS 7.3+)
$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root 'release'
$exe = Join-Path $out 'backend.exe'

# release の backend.exe が動いていると入れ替えられないので、何もする前に確認する。
# (管理者として起動されていると Get-Process からはパスが読めないので、ファイルを開けるかで判定する)
function Test-FileLocked([string]$path) {
    if (-not (Test-Path $path)) { return $false }
    try {
        $stream = [System.IO.File]::Open($path, 'Open', 'ReadWrite', 'None')
        $stream.Close()
        return $false
    } catch {
        return $true
    }
}
if (Test-FileLocked $exe) {
    Write-Host 'release/backend.exe が起動中です。' -ForegroundColor Red
    Write-Host 'backend.exe のウィンドウを閉じてから、もう一度実行してください。release/ は変更していません。' -ForegroundColor Red
    exit 1
}

Push-Location "$root/frontend"
try { npm ci; npm run build } finally { Pop-Location }

Push-Location "$root/backend"
try { cargo build --release } finally { Pop-Location }

New-Item -ItemType Directory $out -Force | Out-Null
Copy-Item "$root/backend/target/release/backend.exe" $out -Force
# dist は古いファイルが残らないように入れ替える
if (Test-Path "$out/dist") { Remove-Item "$out/dist" -Recurse -Force }
Copy-Item "$root/frontend/dist" "$out/dist" -Recurse
Copy-Item "$root/scripts/allow-firewall.ps1" $out -Force
Copy-Item "$root/scripts/allow-firewall.cmd" $out -Force

# 設定ファイル: release にすでにあれば残す (当日用に手で直していることがあるため)。
# 無ければ backend/config.toml を、それも無ければ config.example.toml を使う
if (Test-Path "$out/config.toml") {
    Write-Host 'release/config.toml はすでにあるので、そのまま残しました。'
} elseif (Test-Path "$root/backend/config.toml") {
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

if (Test-Path "$out/data") {
    Write-Host 'release/data (抽選履歴など) はそのまま残しました。最初からやり直す場合は、画面の RESET か data フォルダの削除で初期化してください。'
}
Write-Host "release/ に出力しました: $out"
