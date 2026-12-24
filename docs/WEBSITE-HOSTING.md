# NETMES distributed website hosting

## Goal

Let participants publish and host websites on the same peer network used by NETMES messaging. Native sites must remain available through multiple independent peers rather than a single hosting provider.

## Publishing model

1. A publisher builds a static site bundle.
2. NETMES hashes each asset and creates a content-addressed object.
3. A signed site manifest records the site identity, owner key, version and content root.
4. The publisher announces the signed record to the network's name-resolution layer.
5. The publisher or selected storage peers replicate the objects under explicit quotas.
6. A client resolves the site name, verifies the signed manifest and hashes, retrieves assets from available peers and renders the site.

## Availability and replication

- Support multiple replicas across independent node operators.
- Let site owners choose desired replication and pinning policies.
- Verify every retrieved object against its content hash.
- Detect missing replicas and schedule repair from surviving copies.
- Support version rollback using signed manifest history.
- Do not claim a replication level until peers provide verifiable storage/availability evidence.

## Names

NETMES-native site names should resolve through a distributed signed-record system. The design must specify uniqueness, renewal, transfer, expiry, dispute handling and recovery. Ordinary DNS/custom domains may be supported through optional gateways, but must not be required for native network access.

## Browser and gateways

NETMES clients should include a browser or web-view capable of opening native site names. Optional gateways can map native site names to HTTPS for ordinary browsers. Gateways are convenience bridges; the client should verify signed manifests independently and avoid trusting one gateway as the source of truth.

## Security

- Treat every site as untrusted content.
- Use browser sandboxing, content security policy and safe MIME handling.
- Do not execute arbitrary node-side code just because a site is hosted.
- Separate public website data from private messaging storage.
- Require owner signatures for site updates and ownership changes.
- Provide abuse reporting and network policy without creating a single hidden takedown authority.

## Current status

This is a design specification only. Distributed storage, site-name resolution, browser integration and gateway software remain to be implemented.
