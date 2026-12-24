# NETMES protocol interfaces

**Status:** protocol design draft. No production P2P protocol is implemented yet.

NETMES is not a Telegram API wrapper. The client must speak NETMES-native protocols over the participant-operated network.

## Protocol domains

| Domain | Responsibility |
|---|---|
| Identity | User keys, device keys, enrollment, recovery and revocation |
| Peer | Node identity, capabilities, addresses and connection state |
| Discovery | DHT records, peer exchange and replaceable bootstrap hints |
| Messaging | Signed events, conversation membership, ordering and acknowledgements |
| Groups/channels | Membership proofs, roles, topics, moderation and key rotation |
| Attachments | Content-addressed encrypted blobs and resumable transfer |
| Storage | Replication leases, quotas, integrity checks and repair |
| Websites | Signed manifests, content roots, site names and version history |
| Gateway | Optional HTTP/DNS bridge to NETMES-native resources |

## Design requirements

- Use maintained, reviewed networking and cryptographic libraries; no custom cryptography.
- Authenticate peers and bind every protocol message to a cryptographic identity.
- Separate user identity, device identity, node identity and site-owner identity.
- Use content hashes for immutable objects and signed manifests for mutable pointers.
- Make operations idempotent and replay-resistant.
- Use bounded message sizes, rate limits, resource quotas and backpressure.
- Use multiple bootstrap peers and DHT/peer exchange; bootstrap nodes must not be authorities.
- Encrypt private conversation content end-to-end before storing or replicating it.
- Replicate data across independent operators and provide integrity verification and repair.
- Define version negotiation and backwards-compatible protocol evolution.

## Conceptual message event

A message event should include a unique event ID, conversation ID, sender user/device identity, membership epoch, logical ordering metadata, event type, encrypted payload, attachment content hashes, signature and protocol version. The protocol must define how peers validate membership, reject replays, reconcile concurrent events and acknowledge delivery without relying on a central message sequence server.

## Website manifest

A site manifest should include site identity, owner public key, version, content root hash, MIME metadata, entry point, publication timestamp, previous manifest reference and owner signature. The content root points to immutable assets that peers can verify and replicate.

## Not yet specified

Exact wire formats, DHT record schemas, group key agreement, message conflict resolution, offline delivery guarantees, retention, private metadata protection, site-name governance, abuse handling and recovery require protocol design, threat modeling and interoperability tests before production.
