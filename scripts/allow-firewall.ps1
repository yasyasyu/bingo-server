# スマホなど同じネットワークの端末から backend.exe につながるように、
# Windows ファイアウォールでポート (既定 3000) の受信を許可する。
#
# - 許可するのは「プライベート」ネットワークだけ (公衆 Wi-Fi などの「パブリック」では開かない)
# - exe の場所ではなくポートで許可するので、release フォルダをどこにコピーしても効く
# - 何度実行しても同じ (既にあるルールは作り直す)
# - 管理者権限が必要。管理者でなければ、管理者として自分自身を起動し直す
#
# 使い方:
#   allow-firewall.cmd をダブルクリック                  … 許可する
#   powershell -ExecutionPolicy Bypass -File allow-firewall.ps1 -Remove   … 許可を取り消す
#   ポートは -Port で指定。省略すると、同じフォルダの config.toml の port (無ければ 3000)
#
# Windows PowerShell 5.1 でも動くように書いている (当日の PC に PowerShell 7 が無くてもよい)。
param(
    [int]$Port = 0,
    [switch]$Remove
)

$ErrorActionPreference = 'Stop'
$RuleName = 'Christmas Bingo (backend.exe)'

function Wait-Exit([int]$code) {
    Write-Host ''
    Read-Host 'Enter キーで閉じます' | Out-Null
    exit $code
}

# ポート番号: 引数 → config.toml の port → 3000
if ($Port -eq 0) {
    $Port = 3000
    $configPath = Join-Path $PSScriptRoot 'config.toml'
    if (Test-Path $configPath) {
        $m = Select-String -Path $configPath -Pattern '^\s*port\s*=\s*(\d+)' | Select-Object -First 1
        if ($m) { $Port = [int]$m.Matches[0].Groups[1].Value }
    }
}

# 管理者でなければ、管理者として起動し直す (UAC の確認が出る)
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$isAdmin = (New-Object Security.Principal.WindowsPrincipal $identity).IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host '管理者として実行し直します (確認画面で「はい」を押してください)...'
    $argList = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"", '-Port', $Port)
    if ($Remove) { $argList += '-Remove' }
    try {
        Start-Process -FilePath 'powershell.exe' -ArgumentList $argList -Verb RunAs
    } catch {
        Write-Host "管理者として起動できませんでした: $($_.Exception.Message)" -ForegroundColor Red
        Wait-Exit 1
    }
    exit 0
}

try {
    $existing = Get-NetFirewallRule -DisplayName $RuleName -ErrorAction SilentlyContinue
    if ($existing) { $existing | Remove-NetFirewallRule }

    if ($Remove) {
        Write-Host "ファイアウォールの許可を取り消しました: $RuleName" -ForegroundColor Green
        Wait-Exit 0
    }

    New-NetFirewallRule -DisplayName $RuleName `
        -Description 'Christmas Bingo System: スマホなど同じネットワークの端末から backend.exe に接続するための許可' `
        -Direction Inbound -Protocol TCP -LocalPort $Port -Action Allow -Profile Private | Out-Null

    Write-Host "ポート $Port の受信を「プライベート」ネットワークで許可しました。" -ForegroundColor Green
    Write-Host ''

    # 今つないでいるネットワークがパブリックだと、この許可は効かないので知らせる
    $publics = Get-NetConnectionProfile | Where-Object { $_.NetworkCategory -eq 'Public' }
    foreach ($p in $publics) {
        Write-Host "注意: 「$($p.Name)」($($p.InterfaceAlias)) はパブリック ネットワークです。" -ForegroundColor Yellow
        Write-Host '      テザリングで使う場合は、設定 → ネットワークとインターネット → Wi-Fi → (ネットワーク名) →' -ForegroundColor Yellow
        Write-Host '      ネットワーク プロファイルの種類 を「プライベート ネットワーク」にしてください。' -ForegroundColor Yellow
    }
    if (-not $publics) {
        Write-Host '今つないでいるネットワークはすべてプライベートです。スマホからつながるはずです。'
    }
    Wait-Exit 0
} catch {
    Write-Host "失敗しました: $($_.Exception.Message)" -ForegroundColor Red
    Wait-Exit 1
}
