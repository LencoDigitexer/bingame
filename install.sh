#!/usr/bin/env bash
set -euo pipefail

APP_NAME="binary-game"
REPO_URL="${BINARY_GAME_REPO:-https://github.com/LencoDigitexer/bingame.git}"

echo "=== Установка Binary Game (Rust) ==="

# 1. Установка Rust (rustup), если cargo ещё не установлен
if ! command -v cargo >/dev/null 2>&1; then
  echo "[1/4] Rust не найден. Устанавливаем rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
else
  echo "[1/4] Rust уже установлен: $(cargo --version)"
fi

# 2. Определение исходников (локальная папка или клонирование репозитория)
WORK_DIR=""
CLEANUP_DIR=""
if [ -f "./Cargo.toml" ] && grep -q 'name = "binary-game"' "./Cargo.toml"; then
  WORK_DIR="$(pwd)"
  echo "[2/4] Используем текущую директорию проекта: $WORK_DIR"
else
  if ! command -v git >/dev/null 2>&1; then
    echo "Ошибка: требуется git для загрузки исходного кода." >&2
    exit 1
  fi
  CLEANUP_DIR="$(mktemp -d)"
  WORK_DIR="$CLEANUP_DIR/binary-game"
  echo "[2/4] Клонируем репозиторий $REPO_URL..."
  git clone --depth 1 "$REPO_URL" "$WORK_DIR"
fi

# 3. Сборка и установка бинарника в ~/.cargo/bin
echo "[3/4] Компиляция release-сборки и установка..."
cargo install --path "$WORK_DIR" --force

# 4. Установка иконки и ярлыка на Linux
if [ "$(uname -s)" = "Linux" ] && [ -f "$WORK_DIR/assets/icon.png" ]; then
  echo "[4/4] Установка иконки и .desktop ярлыка..."
  ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
  APP_DIR="$HOME/.local/share/applications"
  mkdir -p "$ICON_DIR" "$APP_DIR"
  cp "$WORK_DIR/assets/icon.png" "$ICON_DIR/$APP_NAME.png"

  cat > "$APP_DIR/$APP_NAME.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Binary Game
Comment=Программа для изучения двоичной системы счисления
Exec=$HOME/.cargo/bin/$APP_NAME
Icon=$ICON_DIR/$APP_NAME.png
Terminal=false
Categories=Education;Game;
EOF
fi

if [ -n "$CLEANUP_DIR" ]; then
  rm -rf "$CLEANUP_DIR"
fi

echo ""
echo "Готово! Запустите игру командой:"
echo "  $HOME/.cargo/bin/$APP_NAME"
