#!/usr/bin/env bash
set -euo pipefail
set +x

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
UPSTREAM="$ROOT/upstream/telegram-desktop"

if [[ -z "${TDESKTOP_API_ID:-}" || -z "${TDESKTOP_API_HASH:-}" ]]; then
  echo "ERROR: set TDESKTOP_API_ID and TDESKTOP_API_HASH as local environment variables or protected CI secrets." >&2
  exit 2
fi

if [[ ! -f "$UPSTREAM/Telegram/build/docker/centos_env/build.sh" ]]; then
  echo "ERROR: Telegram Desktop source is not initialized. Run scripts/bootstrap.sh first." >&2
  exit 2
fi

cd "$UPSTREAM"
echo "[NETMES] Preparing the official Linux build environment..."
bash Telegram/build/prepare/linux.sh

echo "[NETMES] Building the NETMES-branded Telegram Desktop client..."
docker run --rm \
  -u "$(id -u):$(id -g)" \
  -v "$PWD:/usr/src/tdesktop" \
  -e CONFIG=Release \
  tdesktop:centos_env \
  /usr/src/tdesktop/Telegram/build/docker/centos_env/build.sh \
  -D "TDESKTOP_API_ID=$TDESKTOP_API_ID" \
  -D "TDESKTOP_API_HASH=$TDESKTOP_API_HASH"

if [[ ! -d "$UPSTREAM/out" ]]; then
  echo "ERROR: build finished without creating the expected out directory." >&2
  exit 1
fi

echo "[NETMES] Build output:"
find "$UPSTREAM/out" -maxdepth 3 -type f -printf '%p (%s bytes)\n' | head -100
