# Binary Game (вайбкод-клон для Linux на Rust)

[![Репозиторий](https://img.shields.io/badge/GitHub-LencoDigitexer%2Fbingame-181717?logo=github)](https://github.com/LencoDigitexer/bingame)
[![Веб-версия](https://img.shields.io/badge/GitHub%20Pages-Играть%20онлайн-0284c7)](https://lencodigitexer.github.io/bingame/)
[![Релизы](https://img.shields.io/badge/Releases-.deb%20%7C%20.AppImage%20%7C%20.exe-f59e0b)](https://github.com/LencoDigitexer/bingame/releases)

**Binary Game** — это **вайбкод-клон** программы для изучения двоичной системы счисления с сайта [kpolyakov.spb.ru/prog/bingame.htm](https://kpolyakov.spb.ru/prog/bingame.htm), написанный на **Rust** (`eframe` / `egui`) **для Linux** (а также собираемый под Windows, macOS и браузер).

Оригинальная программа Константина Полякова была реализована под Windows как альтернатива Flash-игре Cisco, а данная версия переносит её интерфейс и механику в нативное Linux-приложение без Wine, Flash и навязчивой фоновой музыки.

---

## Скриншоты

| Игровой процесс | Иконка приложения |
| :---: | :---: |
| ![Скриншот Binary Game](assets/screenshot.png) | ![Иконка Binary Game](assets/icon.png) |

---

## Онлайн-версия (GitHub Pages)

Играть прямо в браузере без установки:  
👉 **[https://lencodigitexer.github.io/bingame/](https://lencodigitexer.github.io/bingame/)**

Публикация веб-версии выполняется автоматически через `.github/workflows/pages.yml` при каждом пуше в `main`.  
*(В настройках репозитория: **Settings → Pages → Source → GitHub Actions**.)*

---

## Установка в одну команду (без Cargo и компиляции)

Установщики автоматически скачивают готовый скомпилированный бинарник из [GitHub Releases](https://github.com/LencoDigitexer/bingame/releases) и создают ярлык с иконкой:

### Linux (готовый бинарник x86_64, без Cargo)
```bash
curl -fsSL https://raw.githubusercontent.com/LencoDigitexer/bingame/main/install.sh | bash
```

### Windows (PowerShell, готовый `.exe` без Cargo)
```powershell
irm https://raw.githubusercontent.com/LencoDigitexer/bingame/main/install.ps1 | iex
```

### Сборка из исходников через Cargo (опционально)
```bash
cargo install --git https://github.com/LencoDigitexer/bingame.git --force && binary-game
```

---

## Готовые пакеты (`.deb`, `.AppImage`, `.exe`, Linux binary)

Скачать готовые сборки можно со страницы [GitHub Releases](https://github.com/LencoDigitexer/bingame/releases) (обновляются автоматически при пуше в `main` или создании тега):

- `binary-game-linux-x86_64` — готовый бинарник Linux (собран в Ubuntu 20.04, работает на Ubuntu 20.04+);
- `binary-game_<версия>_ubuntu20.04-22.04_amd64.deb` — `.deb`-пакет, собранный в окружении Ubuntu 20.04 для совместимости со старыми версиями Ubuntu (от 20.04 до 22.04 и новее);
- `binary-game_<версия>_ubuntu22.04_amd64.deb` — нативный `.deb`-пакет для Ubuntu 22.04+;
- `Binary_Game-<версия>-x86_64.AppImage` — универсальный портативный пакет для Linux;
- `binary-game-<версия>-windows-x86_64.exe` — версия для Windows со встроенной иконкой.

**Установка `.deb` на Ubuntu / Debian:**
```bash
sudo apt install ./binary-game_*_amd64.deb
```

**Запуск `.AppImage`:**
```bash
chmod +x Binary_Game-*-x86_64.AppImage
./Binary_Game-*-x86_64.AppImage
```

---

## Правила игры и интерфейс

- **Верхняя панель**: текущий **Уровень**, звезда и **Счёт**, а также кнопка справки **`?`**.
- **Заголовок и нижняя шкала**: степени двойки от $2^7$ до $2^0$ и их десятичные веса (`128, 64, 32, 16, 8, 4, 2, 1`).
- **Цепочки битов**:
  - **Слева** от цепочки указано целевое десятичное число.
  - **Щелчком мыши** (или клавишами `1`–`8` для нижней строки) переключаются биты `0` / `1`.
  - **Серые `0`** — незначащие нули слева от старшей единицы.
  - **Синие `0`** — значащие нули справа от старшей единицы.
  - **Оранжевые `1`** — установленные единицы.
  - **Справа** отображается текущее десятичное значение набранного кода (скрыто, когда равно `0`).
- Как только набранное число совпадает с заданным слева, строка исчезает (`+20` очков). Каждые **10** решённых строк уровень повышается, а скорость появления новых строк плавно растёт.
- **Горячие клавиши**: `1`–`8` — переключить бит нижней строки, `P` / `Esc` — пауза, `F1` — справка, `R` — новая игра.

---

## Структура проекта

- `src-rust/main.rs` — единая кодовая база на Rust (`eframe` / `egui`) для Linux, Windows и Web (WebAssembly)
- `Cargo.toml` и `build.rs` — манифест Rust и встраивание иконки для Windows `.exe`
- `web.html` — шаблон страницы для сборки Rust → WebAssembly через `Trunk`
- `assets/screenshot.png`, `assets/icon.png`, `assets/icon.ico`, `assets/DejaVuSans-Bold.ttf` — скриншот, иконки и встроенный шрифт с кириллицей
- `install.sh` / `install.ps1` — скрипты установки готового бинарника в одну команду
- `.github/workflows/pages.yml` — автосборка Rust/WebAssembly-версии и публикация на GitHub Pages
- `.github/workflows/release.yml` — автосборка бинарника Linux, `.deb`, `.AppImage` и `.exe` в GitHub Releases

## Ручная сборка на Linux

```bash
sudo apt-get install -y libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev libgtk-3-dev libgl1-mesa-dev libegl1-mesa-dev
cargo run --release
```

## Локальный запуск Rust WebAssembly-версии

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
cp web.html index.html && trunk serve
```

