# NETMES

**NETMES is a decentralized messenger and peer-hosted website network built from the open-source Telegram client codebase.**

The product goal is to preserve Telegram's familiar client experience and messaging capabilities while replacing dependence on Telegram's centralized service infrastructure with a participant-operated peer-to-peer network. NETMES also lets participants publish and host websites through that same network.

> **Current status:** repository bootstrap and product architecture are in progress. The pinned Telegram Desktop source is a client-code foundation, not a working NETMES network. The P2P node, distributed storage, website hosting and NETMES messaging protocol still need implementation.

## Product principles

1. **No mandatory central messaging server.** Participating devices and user-operated nodes form the network. Bootstrap peers may help new nodes discover the network, but they must not be required as permanent message or account authorities.
2. **Telegram-derived client experience.** Reuse and adapt the open-source Telegram client UI and capabilities, subject to its license. NETMES must not depend on Telegram accounts, Telegram API credentials or Telegram servers.
3. **One participant network.** Nodes contribute connectivity, message routing, storage, relay and optional website-hosting capacity.
4. **Websites are first-class.** Users can publish sites into the same peer network; other participants can discover and open them through a NETMES browser/gateway.
5. **Resilient by design.** The network should continue operating when individual peers disappear. Replication, content addressing, routing and recovery are core requirements.
6. **Open and inspectable.** Network protocol, node software and client changes are documented and versioned.

## Telegram source foundation

- Upstream client: [telegramdesktop/tdesktop](https://github.com/telegramdesktop/tdesktop)
- Pinned source revision: `ee5819bf3913f9e61cb4135c07bb37f58798711e`
- Local path: `upstream/telegram-desktop`
- License: GNU GPLv3 with the OpenSSL exception; see [LICENSING](docs/LICENSING.md).

The Telegram source is used as the starting client code/UI. Telegram's private server code is not part of this repository and NETMES will implement its own decentralized networking and service protocols. The goal is not to connect NETMES to Telegram's infrastructure.

## Network design

See:
- [Product vision](docs/PRODUCT-VISION.md)
- [P2P network architecture](docs/ARCHITECTURE.md)
- [Messaging protocol](docs/NETMES-API.md)
- [Distributed website hosting](docs/WEBSITE-HOSTING.md)
- [Security model](docs/SECURITY-MODEL.md)
- [Roadmap](ROADMAP.md)

## Bootstrap the source

```sh
# Linux / macOS
bash scripts/bootstrap.sh

# Windows PowerShell
.\\scripts\\bootstrap.ps1
```

This fetches the pinned Telegram Desktop source and applies the initial NETMES identity patch. It does not yet create a running decentralized network or a production NETMES app.

## Important distinction

A Telegram-derived client is not itself a decentralized messenger. NETMES becomes independent only when its Telegram-specific networking/backend dependencies are replaced by the NETMES peer protocol and the participant-operated network is implemented. No Telegram API ID, Telegram account or Telegram server should be required by the finished NETMES product.
