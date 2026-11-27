#!/usr/bin/env bash
set -euo pipefail

APP_NAME="binary-game"
REPO_SLUG="${BINARY_GAME_REPO_SLUG:-LencoDigitexer/bingame}"
BINARY_URL="https://github.com/${REPO_SLUG}/releases/latest/download/binary-game-linux-x86_64"
ICON_URL="https://raw.githubusercontent.com/${REPO_SLUG}/main/assets/icon.png"

ARCH="$(uname -m)"
if [ "$ARCH" != "x86_64" ] && [ "$ARCH" != "amd64" ]; then
  echo "Внимание: готовый бинарник собран для x86_64 (ваша архитектура: $ARCH)." >&2
  echo "Для сборки из исходников используйте: cargo install --git https://github.com/${REPO_SLUG}.git --force" >&2
  exit 1
fi

if ! command -v curl >/dev/null 2>&1; then
  echo "Ошибка: требуется утилита curl для скачивания бинарника." >&2
  exit 1
fi

BIN_DIR="$HOME/.local/bin"
ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
APP_DIR="$HOME/.local/share/applications"

mkdir -p "$BIN_DIR" "$ICON_DIR" "$APP_DIR"

echo "=== Установка Binary Game (готовый Linux-бинарник, без Cargo) ==="
echo "[1/3] Скачивание бинарника из GitHub Releases..."
curl -fsSL "$BINARY_URL" -o "$BIN_DIR/$APP_NAME"
chmod +x "$BIN_DIR/$APP_NAME"

echo "[2/3] Установка иконки..."
if [ -f "./assets/icon.png" ]; then
  cp "./assets/icon.png" "$ICON_DIR/$APP_NAME.png"
else
  curl -fsSL "$ICON_URL" -o "$ICON_DIR/$APP_NAME.png"
fi

echo "[3/3] Создание ярлыка в меню приложений..."
cat > "$APP_DIR/$APP_NAME.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Binary Game
Comment=Программа для изучения двоичной системы счисления
Exec=$BIN_DIR/$APP_NAME
Icon=$ICON_DIR/$APP_NAME.png
Terminal=false
Categories=Education;Game;
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
fi

echo ""
echo "Готово! Binary Game установлен в: $BIN_DIR/$APP_NAME"
case ":$PATH:" in
  *":$BIN_DIR:"*)
    echo "Запуск: $APP_NAME"
    ;;
  *)
    echo "Запуск: $BIN_DIR/$APP_NAME"
    echo "(Добавьте $BIN_DIR в PATH: export PATH=\"\$HOME/.local/bin:\$PATH\")"
    ;;
esac
