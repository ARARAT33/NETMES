# NETMES architecture

## Product definition

NETMES is a decentralized communications and website network. Its client starts from the open-source Telegram Desktop codebase, preserving and adapting the familiar Telegram user experience. Its service infrastructure is independent: NETMES must not require Telegram accounts, Telegram API credentials or Telegram servers.

The target topology is a network of participant-operated nodes. There is no mandatory central message server, account database, storage server or website host. Some nodes may offer optional bootstrap, relay, gateway or indexing services, but each role must be replaceable and the network must not depend on one operator.

## Main layers

1. **Telegram-derived client/UI** — the pinned upstream source under `upstream/telegram-desktop`. Reuse and adapt client UI, media handling and interaction patterns where technically and legally appropriate. Upstream code remains clearly attributable.
2. **NETMES client adapters** — replace Telegram-specific account, transport, sync, media, push and update integrations with NETMES interfaces. UI components call these interfaces rather than Telegram's private service infrastructure.
3. **NETMES node runtime** — runs on participant devices and optional always-on nodes. It owns peer identity, connectivity, discovery, routing, relay, local storage and resource policy.
4. **P2P overlay** — authenticated peer connections, DHT discovery, NAT traversal, relay fallback and topic/message propagation. A peer can join through multiple bootstrap peers and continue after they disappear.
5. **Distributed data layer** — content-addressed objects, replicated encrypted message envelopes and attachments, retention rules, availability proofs and repair/re-replication.
6. **Messaging protocol** — account/device identities, conversations, groups, channels, roles, events, delivery acknowledgements, offline queues and multi-device synchronization.
7. **Website layer** — publish static site bundles as content-addressed objects, replicate them to peers, resolve site names and serve them from the network through a client browser or optional gateway.
8. **Optional gateways** — bridges to ordinary HTTP/DNS and the public internet. These improve reachability but are not authoritative for NETMES-native content.

## Network behavior

- Each participant has a cryptographic node identity and explicit resource-sharing settings.
- Nodes discover peers through a replaceable list of bootstrap peers, DHT routing and peer exchange.
- Peer-to-peer connections use authenticated encryption and standard transport libraries.
- NAT-restricted peers use opt-in relays; relay operators cannot silently become message authorities.
- Messages are signed by sender devices, encrypted for recipients where the selected protocol supports it, and replicated according to conversation policy.
- Nodes cache and replicate data under quotas. Content hashes verify integrity; replication repair restores availability when peers leave.
- No single peer is the global source of truth for user identity, message history or website content. Conflict resolution and group membership authority must be defined by protocol rules and cryptographic proofs.

## Telegram code reuse boundary

Telegram Desktop is a client codebase, not the Telegram server implementation. Reusing it does not automatically create an independent network. NETMES must identify and replace Telegram-specific MTProto/API assumptions behind explicit adapters. The goal is to preserve Telegram's client experience and supported capabilities while implementing NETMES-native protocols underneath.

## Website hosting

A website is packaged as a versioned manifest plus content-addressed assets. Publishers sign the manifest with a site-owner key. Nodes pin and replicate selected site objects. A NETMES name-resolution layer maps a human-readable name to a signed site record and current content root. Clients verify hashes and signatures before rendering. Optional gateways expose HTTP access but must not control native site ownership or resolution.

## Security boundaries

Node identity, user identity and site ownership are separate concepts. A participant may run multiple nodes; a user may have multiple devices; a site may be hosted by many unrelated peers. Private message data must be encrypted end-to-end before replication. Public website content is public by design. Storage providers should learn as little as practical about private content and access patterns.

## Current state

The repository contains the pinned Telegram Desktop source, bootstrap/documentation infrastructure and an experimental Rust node at `netmes-node/`. The node currently provides persisted Ed25519 node identity, TCP/QUIC transport, Kademlia behavior, Identify, Ping and signed public Gossipsub development announcements. It is an initial connectivity prototype only. NETMES-native private messaging, offline delivery, durable distributed storage, website hosting, production NAT traversal/relay and Telegram-service replacement are not implemented yet.
