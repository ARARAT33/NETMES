# Building NETMES

## Current scope

The first build target is Linux x86_64 using the official Telegram Desktop Docker build environment. Windows and macOS builds are planned after the first Linux build is validated.

## Required credentials

The Telegram-connected desktop client requires an API ID and API hash from Telegram's developer portal. These credentials are for connecting the client to Telegram's API; they do not create a NETMES backend or NETMES user accounts.

Never commit credentials. For local builds, export `TDESKTOP_API_ID` and `TDESKTOP_API_HASH` in the shell. For GitHub Actions, add repository Actions secrets with those exact names.

## Local Linux build

Requirements: Git with submodule support, Docker, Python 3, Jinja2 and a Linux environment supported by the upstream build scripts.

```sh
bash scripts/bootstrap.sh
export TDESKTOP_API_ID="your-api-id"
export TDESKTOP_API_HASH="your-api-hash"
bash scripts/build-linux.sh
```

Build output is written under `upstream/telegram-desktop/out`.

## GitHub Actions build

1. Add `TDESKTOP_API_ID` and `TDESKTOP_API_HASH` as repository Actions secrets.
2. Open the repository's Actions tab.
3. Select **Build NETMES for Linux**.
4. Choose **Run workflow** on `main`.
5. Download the `netmes-linux-...` artifact when the run succeeds.

The workflow is manual so pushes do not repeatedly run a large native build. The workflow has a 90-minute timeout and retains the artifact for 14 days.

## Important

A successful build means the NETMES-branded Telegram Desktop client compiled. It does not mean an independent NETMES server, NETMES account system or NETMES network exists yet. See [NETMES-API.md](NETMES-API.md) and [ROADMAP.md](../ROADMAP.md).
