# Building NETMES

## Current repository build status

The repository currently contains the Telegram Desktop source as a pinned submodule, a small branding patch and bootstrap scripts. This is only the client-code foundation. It is not yet the finished NETMES application because the NETMES P2P network adapter and node runtime are not implemented.

## Important distinction

The upstream Telegram Desktop project expects Telegram's own API configuration and service infrastructure. A build of unmodified upstream code is only an upstream baseline check; it is **not** a NETMES release and must not be presented as a decentralized NETMES client.

The finished NETMES product must not require Telegram API IDs, Telegram accounts or Telegram servers. Those dependencies must be removed/replaced as the NETMES client adapters and network runtime are implemented.

## Source bootstrap

```sh
bash scripts/bootstrap.sh
```

Windows PowerShell:

```powershell
.\\scripts\\bootstrap.ps1
```

## Build policy

- First verify the upstream baseline build separately.
- Build NETMES-native components with reproducible, pinned toolchains.
- Keep upstream and NETMES-owned patches clearly separated.
- Do not ship the upstream baseline as if it were the finished NETMES product.
- Do not place Telegram API credentials in NETMES release workflows.
- Publish only after the NETMES network adapter and client are connected and tested against independent peers.

Cross-platform NETMES release builds are a later milestone. See [ROADMAP.md](../ROADMAP.md).
