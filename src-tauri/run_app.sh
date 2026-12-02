#!/bin/bash
# Launch the locally built Telepathy debug binary.
#
# Why TELEPATHY_DATA_DIR:
#   Keeps db / library / downloads / temp inside the project instead of
#   ~/Library/Application Support, which avoids sandbox SQLite readonly errors
#   and keeps development data disposable.
#
# Why DYLD_LIBRARY_PATH:
#   The binary needs the llama.cpp dylibs that cargo puts next to it.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"   # .../src-tauri
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
TARGET_DIR="$SCRIPT_DIR/target/debug"
BIN="$TARGET_DIR/telepathy"

export TELEPATHY_DATA_DIR="${TELEPATHY_DATA_DIR:-$PROJECT_ROOT/.data}"
mkdir -p "$TELEPATHY_DATA_DIR"

if [ ! -x "$BIN" ]; then
  echo "未找到调试二进制：$BIN" >&2
  echo "请先构建，例如：cd \"$PROJECT_ROOT\" && pnpm tauri build --debug" >&2
  exit 1
fi

cd "$PROJECT_ROOT"
exec env DYLD_LIBRARY_PATH="$TARGET_DIR" "$BIN" "$@"
