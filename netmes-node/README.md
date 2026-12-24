# NETMES node prototype

This is the first NETMES-owned runtime component. It is an experimental P2P transport/devnet node, not a finished messenger backend.

## Implemented in this prototype

- Locally persisted Ed25519 node identity.
- TCP + Noise + Yamux and QUIC transports through libp2p.
- Replaceable, repeatable bootstrap peer addresses.
- Kademlia DHT behavior and peer identification.
- Signed Gossipsub announcements on a configurable development topic.
- Ping-based connection liveness.
- A simple stdin publisher for testing between multiple local processes.

## Not implemented yet

This prototype does **not** provide private chats, end-to-end encrypted conversations, groups/channels, offline message queues, durable DHT records, distributed file storage, website hosting, user accounts, calls, bot execution, NAT hole punching/relay configuration, production abuse controls, or Telegram client integration. Gossipsub announcements are a public development channel and must never be used for private messages.

## Requirements

- Rust stable toolchain (edition 2021).
- Network access to download crates on first build.

## Run

    cargo run --manifest-path netmes-node/Cargo.toml -- --listen /ip4/0.0.0.0/tcp/0

The node prints its Peer ID and listening multiaddress. Start a second node with the first node's complete /ip4/.../tcp/.../p2p/<peer-id> address:

    cargo run --manifest-path netmes-node/Cargo.toml -- --listen /ip4/0.0.0.0/tcp/0 --bootstrap '/ip4/127.0.0.1/tcp/PORT/p2p/PEER_ID'

Type a line in either terminal to publish it to the development topic. Both nodes should report the received Gossipsub event. Use a different --data-dir for each local node.

## Security warning

Node identity keys are private local files. Protect the data directory and back it up securely. The development topic is public to connected subscribers; do not publish secrets or personal data. This prototype has not undergone a security audit.
