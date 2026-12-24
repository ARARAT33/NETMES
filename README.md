# NETMES

NETMES is an independent messenger project built by adapting the open-source Telegram Desktop client as its initial desktop client foundation.

> **Project status:** bootstrap / upstream integration. The Telegram Desktop source is tracked as a Git submodule at `upstream/telegram-desktop`. NETMES-specific implementation work is tracked separately and will be added here incrementally.

## Goals

- Build a clearly branded NETMES desktop messenger for Windows, Linux and macOS.
- Preserve upstream attribution and comply with the upstream GNU GPL v3 license and its OpenSSL exception.
- Keep upstream Telegram compatibility code clearly separated from NETMES-owned features.
- Add a NETMES service layer rather than pretending Telegram's private server implementation is available.
- Establish reproducible builds, automated checks, security review and multilingual documentation.

## Source foundation

- Upstream: [Telegram Desktop](https://github.com/telegramdesktop/tdesktop)
- Tracked revision: `ee5819bf3913f9e61cb4135c07bb37f58798711e`
- Local submodule path: `upstream/telegram-desktop`
- Upstream license: GNU GPL v3 with OpenSSL exception. See [LICENSE](https://github.com/telegramdesktop/tdesktop/blob/dev/LICENSE).

Initialize the source checkout and apply the initial NETMES identity patch:

```sh
# Linux / macOS
bash scripts/bootstrap.sh

# Windows PowerShell
.\\scripts\\bootstrap.ps1
```

The bootstrap script initializes the pinned upstream source and applies a small, checked branding patch. It does not yet produce a binary. Follow the official build guide inside `upstream/telegram-desktop`; a Telegram API ID and hash are required for the Telegram-connected client build. Keep credentials in local configuration or protected CI secrets, never in Git.

For the first Linux binary build, follow [docs/BUILDING.md](docs/BUILDING.md). The manual GitHub Actions build requires the protected `TDESKTOP_API_ID` and `TDESKTOP_API_HASH` repository secrets.

Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/BRANDING.md](docs/BRANDING.md), [docs/BUILDING.md](docs/BUILDING.md), [docs/NETMES-API.md](docs/NETMES-API.md), [docs/SECURITY-MODEL.md](docs/SECURITY-MODEL.md), [docs/LICENSING.md](docs/LICENSING.md), and [ROADMAP.md](ROADMAP.md) before making changes.

## Important distinction

The upstream repository is a Telegram client, not a complete self-hostable Telegram server. NETMES must implement and operate its own backend if it is to become an independent messaging network. Telegram accounts and Telegram infrastructure are not silently replaced by NETMES accounts or servers.

## Development

The upstream build requirements and platform instructions are maintained in the submodule's README and official documentation. This bootstrap commit does not claim that a NETMES binary has already been built or tested.
