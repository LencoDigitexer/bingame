$ErrorActionPreference = "Stop"

Write-Host "=== Установка Binary Game (Rust) для Windows ===" -ForegroundColor Cyan

# 1. Проверка и установка Rust (rustup)
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "[1/3] Rust не найден. Устанавливаем rustup..." -ForegroundColor Yellow
    if (Get-Command winget -ErrorAction SilentlyContinue) {
        winget install --id Rustlang.Rustup -e --silent --accept-package-agreements --accept-source-agreements
    } else {
        $rustupInit = Join-Path $env:TEMP "rustup-init.exe"
        Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile $rustupInit
        Start-Process -FilePath $rustupInit -ArgumentList "-y" -Wait -NoNewWindow
        Remove-Item $rustupInit -Force
    }
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
} else {
    Write-Host "[1/3] Rust уже установлен: $(cargo --version)" -ForegroundColor Green
}

# 2. Определение директории проекта
$cleanupDir = $null
if ((Test-Path ".\Cargo.toml") -and ((Get-Content ".\Cargo.toml" -Raw) -match 'name = "binary-game"')) {
    $workDir = (Get-Location).Path
    Write-Host "[2/3] Используем текущую директорию проекта: $workDir" -ForegroundColor Green
} else {
    $repoUrl = if ($env:BINARY_GAME_REPO) { $env:BINARY_GAME_REPO } else { "https://github.com/LencoDigitexer/bingame.git" }
    $cleanupDir = Join-Path $env:TEMP ("binary-game-" + [Guid]::NewGuid().ToString("N"))
    $workDir = Join-Path $cleanupDir "repo"
    Write-Host "[2/3] Клонируем репозиторий $repoUrl..." -ForegroundColor Yellow
    git clone --depth 1 $repoUrl $workDir
}

# 3. Компиляция release-сборки со встроенной иконкой (.ico)
Write-Host "[3/3] Сборка и установка binary-game.exe..." -ForegroundColor Yellow
cargo install --path $workDir --force

$exePath = Join-Path $env:USERPROFILE ".cargo\bin\binary-game.exe"
if (Test-Path $exePath) {
    $desktopShortcut = Join-Path ([Environment]::GetFolderPath("Desktop")) "Binary Game.lnk"
    $wsh = New-Object -ComObject WScript.Shell
    $shortcut = $wsh.CreateShortcut($desktopShortcut)
    $shortcut.TargetPath = $exePath
    $shortcut.IconLocation = "$exePath,0"
    $shortcut.Description = "Binary Game — изучение двоичной системы счисления"
    $shortcut.Save()
    Write-Host "`nГотово! Ярлык создан на рабочем столе, а программа установлена в:" -ForegroundColor Green
    Write-Host "  $exePath" -ForegroundColor White
}

if ($cleanupDir -and (Test-Path $cleanupDir)) {
    Remove-Item $cleanupDir -Recurse -Force
}
