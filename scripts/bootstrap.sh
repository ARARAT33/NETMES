#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if ! command -v git >/dev/null 2>&1; then
  echo "ERROR: Git is required." >&2
  exit 1
fi

if [ ! -f .gitmodules ]; then
  echo "ERROR: .gitmodules is missing; this is not a complete NETMES checkout." >&2
  exit 1
fi

echo "[NETMES] Initializing official Telegram Desktop source..."
git submodule sync --recursive
git submodule update --init --recursive --depth 1

UPSTREAM="$ROOT/upstream/telegram-desktop"
for required in README.md LICENSE Telegram/CMakeLists.txt Telegram/build/prepare/linux.sh; do
  if [ ! -f "$UPSTREAM/$required" ]; then
    echo "ERROR: upstream source is incomplete: $required" >&2
    exit 1
  fi
done

if ! command -v python3 >/dev/null 2>&1; then
  echo "ERROR: Python 3 is required to apply the NETMES branding patch." >&2
  exit 1
fi

python3 scripts/apply-netmes-branding.py

echo "[NETMES] Upstream source ready and NETMES branding applied."
echo "NETMES root: $ROOT"
echo "Telegram Desktop revision: $(git -C "$UPSTREAM" rev-parse HEAD)"
echo "Next: follow upstream build instructions in upstream/telegram-desktop/README.md."
