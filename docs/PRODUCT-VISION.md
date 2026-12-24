# NETMES product vision

## One-sentence definition

NETMES is Telegram's open-source client experience extended into a participant-powered peer-to-peer network where people can message each other and publish websites without relying on one central service operator.

## What stays from Telegram

The intention is to retain and adapt Telegram's familiar client experience and feature set: private chats, groups, channels, topics, media and file sharing, voice messages, calls, bots, search, reactions, editing, forwarding, moderation and multi-device use. Each feature must be audited and connected to NETMES-native protocol services; visual similarity alone does not count as implementation.

## What changes

- Telegram's centralized service infrastructure is replaced by a P2P overlay formed by participating users and node operators.
- Telegram login and Telegram API credentials are replaced by NETMES cryptographic identities and device enrollment.
- Telegram message transport and storage are replaced by NETMES routing, encrypted event replication and distributed attachment storage.
- Telegram update/push assumptions are replaced by signed NETMES releases and peer/gateway notification mechanisms.
- No single company-operated server is required for core messaging or native website hosting.

## What is added

- Nodes that contribute connectivity, storage, relay and optional compute under owner-controlled limits.
- A distributed website platform: publish a site once, replicate it to willing peers, and open it through a NETMES name.
- A built-in browser experience and optional HTTP gateway for ordinary browsers.
- Resilient peer discovery and recovery when nodes disconnect.
- Transparent resource quotas and operator controls.

## Roles in the network

A single device may perform more than one role:
- **Client peer:** messaging, identity and local cache.
- **Storage peer:** stores encrypted message data or public website objects under quotas.
- **Relay peer:** forwards encrypted traffic for peers behind restrictive NATs.
- **Bootstrap peer:** helps new peers discover the overlay; it is replaceable and not a central authority.
- **Gateway peer:** bridges NETMES-native websites to HTTP/DNS for users outside the overlay.
- **Indexer peer:** optional search/index assistance with verifiable results and no exclusive authority.

## Product acceptance tests

NETMES is not considered decentralized until:
1. A new node can join using multiple independent bootstrap peers.
2. Existing peers can continue exchanging messages after all initial bootstrap peers are shut down.
3. No single node is required to authenticate every user or authorize every conversation.
4. Messages and attachments remain available according to replication policy after some hosting peers leave.
5. A website can be published and fetched from multiple independent peers with content integrity verified.
6. A site remains resolvable when one name-resolution peer disappears.
7. A normal user can run the client without manually operating a server.

## Important engineering truth

A fully decentralized system still needs protocol rules, abuse handling, identity recovery, spam resistance, key management, NAT traversal and data availability. These are engineering requirements, not reasons to introduce one permanent central server.
