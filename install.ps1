$ErrorActionPreference = "Stop"

$repoSlug = if ($env:BINARY_GAME_REPO_SLUG) { $env:BINARY_GAME_REPO_SLUG } else { "LencoDigitexer/bingame" }
$installDir = Join-Path $env:LOCALAPPDATA "BinaryGame"
$exePath = Join-Path $installDir "binary-game.exe"

Write-Host "=== Установка Binary Game для Windows (без Cargo) ===" -ForegroundColor Cyan

New-Item -ItemType Directory -Force -Path $installDir | Out-Null

Write-Host "[1/2] Получение ссылки на последний релиз..." -ForegroundColor Yellow
$release = Invoke-RestMethod -Uri "https://api.github.com/repos/$repoSlug/releases/latest"
$asset = $release.assets | Where-Object { $_.name -like "*-windows-x86_64.exe" } | Select-Object -First 1

if (-not $asset) {
    throw "Не найден Windows .exe в последнем релизе репозитория $repoSlug."
}

Write-Host "[2/2] Скачивание $($asset.name)..." -ForegroundColor Yellow
Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $exePath

$desktopShortcut = Join-Path ([Environment]::GetFolderPath("Desktop")) "Binary Game.lnk"
$wsh = New-Object -ComObject WScript.Shell
$shortcut = $wsh.CreateShortcut($desktopShortcut)
$shortcut.TargetPath = $exePath
$shortcut.IconLocation = "$exePath,0"
$shortcut.Description = "Binary Game — изучение двоичной системы счисления"
$shortcut.Save()

Write-Host "`nГотово! Ярлык создан на рабочем столе, а программа установлена в:" -ForegroundColor Green
Write-Host "  $exePath" -ForegroundColor White
