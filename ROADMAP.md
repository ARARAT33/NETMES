# NETMES roadmap

The destination is a Telegram-derived, fully decentralized messenger plus peer-hosted websites. Milestones are marked complete only when code exists and tests pass.

## Phase 0 — Repository and source foundation
- [x] Create the NETMES repository foundation.
- [x] Pin the official open-source Telegram Desktop client as the initial client-code/UI base.
- [x] Record upstream licensing and attribution requirements.
- [x] Add bootstrap scripts and repository integrity checks.
- [ ] Verify a clean upstream baseline build.

## Phase 1 — Product separation from Telegram
- [x] Define NETMES as an independent decentralized product, not a Telegram client service.
- [ ] Inventory Telegram-specific network, account, update, push and media dependencies in the client.
- [ ] Define clean interfaces for identity, messaging, calls, media, discovery and file transfer.
- [ ] Add NETMES profile/configuration/data directories and branding.
- [ ] Replace Telegram login and Telegram API configuration with NETMES identity.
- [ ] Preserve upstream UI and features while routing them through NETMES adapters.

## Phase 2 — Participant-operated P2P network
- [ ] Implement a node runtime for Windows, Linux, macOS and mobile.
- [ ] Implement peer identity using standard cryptographic libraries.
- [ ] Implement peer discovery, DHT routing, NAT traversal and relay fallback.
- [ ] Implement authenticated encrypted peer connections.
- [ ] Implement message gossip/routing, delivery acknowledgements and offline queues.
- [ ] Implement distributed storage, content addressing, replication and repair.
- [ ] Ensure bootstrap peers are replaceable discovery helpers, not central authorities.
- [ ] Add network health, peer contribution and abuse controls.

## Phase 3 — Telegram-level messaging capabilities
- [ ] One-to-one chats and multi-device sync.
- [ ] Groups, supergroups, channels, topics and roles.
- [ ] Text, reactions, edits, deletes, replies, forwards and pinned messages.
- [ ] Images, video, audio, documents, large files and resumable transfers.
- [ ] Voice messages, voice/video calls and group calls.
- [ ] Bots, bot APIs, commands and bot hosting.
- [ ] Search, contacts, presence, notifications and moderation.
- [ ] E2E encryption and verifiable device/key changes using reviewed protocols.

## Phase 4 — Websites on the same network
- [ ] Publish static websites to content-addressed storage.
- [ ] Replicate website content across participant nodes.
- [ ] Resolve human-readable site names without a mandatory central DNS authority.
- [ ] Provide browser access through NETMES clients and optional gateways.
- [ ] Support custom domains as an optional bridge, not a network dependency.
- [ ] Add versioning, ownership proofs, pinning, takedown/abuse policy and site recovery.

## Phase 5 — Production network and ecosystem
- [ ] Incentives and transparent resource accounting, if required by product policy.
- [ ] Node operator controls, quotas and opt-in resource sharing.
- [ ] Network-wide monitoring without centralizing private content.
- [ ] Independent security review, load tests and adversarial network simulations.
- [ ] Signed cross-platform releases, updates and recovery procedures.
- [ ] Public protocol documentation and developer SDKs.

## Non-negotiable constraints
- Do not require Telegram accounts, API credentials or Telegram servers in the finished product.
- Do not make a single NETMES server a permanent authority or single point of failure.
- Do not claim decentralization while all message delivery or site hosting depends on one operator.
- Do not invent cryptography; use reviewed standards and maintained libraries.
- Do not claim features complete based only on design documents or mockups.
- Preserve all applicable upstream open-source license obligations.
