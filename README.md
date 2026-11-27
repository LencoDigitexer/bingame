# Binary Game (Rust)

**Binary Game** — настольное приложение на **Rust** (`eframe` / `egui`) для изучения двоичной системы счисления, полностью повторяющее интерфейс и игровую логику классической версии программы (*Binary Game. Версия 1.0.1.35*).

В отличие от оригинальной Flash-версии Cisco, программа:
- не требует Flash-проигрывателя и работает нативно на **Windows, Linux и macOS**;
- не содержит автоматически включающейся навязчивой музыки;
- плавно увеличивает сложность по мере прохождения уровней;
- использует встроенную иконку `assets/icon.png` / `assets/icon.ico` (и для окна программы, и для `.exe` в Windows).

---

## Установка в одну команду

### Из локальной папки проекта

**Linux / macOS (Bash):**
```bash
bash install.sh
```

**Windows (PowerShell):**
```powershell
powershell -ExecutionPolicy Bypass -File install.ps1
```

**Через Cargo (любая ОС, если установлен Rust):**
```bash
cargo install --path . --force && binary-game
```

### Удалённая установка в одну команду (после публикации в Git)

**Linux / macOS:**
```bash
BINARY_GAME_REPO="https://github.com/<USER>/<REPO>.git" bash <(curl -fsSL https://raw.githubusercontent.com/<USER>/<REPO>/main/install.sh)
```

**Windows (PowerShell):**
```powershell
$env:BINARY_GAME_REPO="https://github.com/<USER>/<REPO>.git"; irm https://raw.githubusercontent.com/<USER>/<REPO>/main/install.ps1 | iex
```

**Напрямую через Cargo из Git:**
```bash
cargo install --git https://github.com/<USER>/<REPO>.git --force && binary-game
```

---

## Правила и интерфейс

- **Верхняя панель**: текущий **Уровень**, иконка звезды и **Счёт**, а также синяя кнопка справки **`?`**.
- **Заголовок и нижняя шкала**: степени двойки от $2^7$ до $2^0$ и их десятичные веса (`128, 64, 32, 16, 8, 4, 2, 1`).
- **Цепочки битов**:
  - **Слева** от цепочки указано десятичное число, которое нужно набрать.
  - **Щелчком мыши** (или клавишами `1`–`8` для нижней строки) переключаются биты `0` / `1`.
  - **Серые `0`** — незначащие нули слева от старшей единицы.
  - **Синие `0`** — значащие нули справа от старшей единицы.
  - **Оранжевые `1`** — установленные единичные биты.
  - **Справа** показывается текущая сумма набранных битов (скрыта, если сумма равна `0`).
- Как только набранное двоичное представление совпадает с заданным числом, цепочка исчезает (`+20` очков). Каждые **10** решённых цепочек уровень повышается.
- Горячие клавиши: `1`–`8` — переключить бит нижней строки, `P` / `Esc` — пауза, `F1` — справка, `R` — новая игра.

---

## Структура проекта (Rust)

- `Cargo.toml` — конфигурация пакета и зависимости (`eframe`, `image`, `rand`, `winres`)
- `build.rs` — встраивание `assets/icon.ico` в бинарный файл Windows (`.exe`)
- `src-rust/main.rs` — полный исходный код графического интерфейса и игровой логики
- `assets/icon.png` и `assets/icon.ico` — иконка приложения
- `install.sh` / `install.ps1` — установщики в одну команду

## Ручная сборка и запуск

```bash
cargo run --release
```

Для Linux перед сборкой убедитесь, что установлены стандартные заголовки графической подсистемы (если ещё не установлены):
```bash
sudo apt-get install -y libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev libgtk-3-dev
```

---

## GitHub Pages (веб-версия)

В репозитории настроен workflow `.github/workflows/pages.yml`, который автоматически собирает и публикует интерактивную веб-версию на **GitHub Pages** при каждом `push` в ветку `main` или `master`.

Чтобы включить публикацию:
1. Откройте **Settings → Pages** в вашем репозитории на GitHub.
2. В разделе **Build and deployment → Source** выберите **GitHub Actions**.

---

## Автоматические релизы (`.exe`, `.AppImage`, `.deb`)

Workflow `.github/workflows/release.yml` автоматически собирает и публикует в **GitHub Releases** готовые сборки:
- `binary-game-<версия>-windows-x86_64.exe` — исполняемый файл Windows со встроенной иконкой;
- `Binary_Game-<версия>-x86_64.AppImage` — портативный пакет Linux (собран в окружении Ubuntu 20.04, работает на Ubuntu 20.04, 22.04, 24.04 и др.);
- `binary-game_<версия>_ubuntu20.04-22.04_amd64.deb` — `.deb`-пакет с совместимостью со старыми версиями Ubuntu (от 20.04 до 22.04 и новее);
- `binary-game_<версия>_ubuntu22.04_amd64.deb` — нативный `.deb`-пакет для Ubuntu 22.04+.

Для запуска релиза создайте тег или запустите workflow вручную во вкладке **Actions → Release Binaries**:
```bash
git tag v1.0.1
git push origin v1.0.1
```

Установка `.deb` на Ubuntu:
```bash
sudo apt install ./binary-game_*_amd64.deb
```

Запуск `.AppImage`:
```bash
chmod +x Binary_Game-*-x86_64.AppImage
./Binary_Game-*-x86_64.AppImage
```

