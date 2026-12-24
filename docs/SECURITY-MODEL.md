# NETMES security model — initial draft

**Status:** preliminary design notes, not a security audit or a claim of secure implementation.

## Assets to protect

- Account credentials and recovery factors.
- Device session tokens and signing keys.
- Private messages, group membership and contact metadata.
- Attachment contents and access grants.
- Push tokens and notification previews.
- Administrative credentials, service secrets and signing keys.

## Threats to address

- Account takeover, credential stuffing and session theft.
- Unauthorized conversation membership or role escalation.
- Replay, duplicate submission and message reordering.
- Malicious attachments, parser exploits and oversized payloads.
- Server compromise, database disclosure and backup leakage.
- Supply-chain compromise and malicious release artifacts.
- Abuse, spam, impersonation and denial of service.

## Required controls before production

- Reviewed authentication and recovery design; password hashing with a modern memory-hard password hashing function where passwords are used.
- Short-lived access tokens, refresh-token rotation, device inventory and immediate revocation.
- TLS for transport and secure secret management.
- Explicit authorization checks on every conversation and attachment operation.
- Input validation, payload limits, rate limiting and abuse controls.
- Encrypted backups, restore drills and key separation.
- Dependency pinning, vulnerability scanning, signed releases and reproducible build work.
- External cryptographic and application security review.

## Encryption policy

Do not invent cryptographic primitives or protocols. Select maintained, independently reviewed libraries and standard constructions. Specify device identity, key verification, key changes, lost-device recovery, multi-device synchronization and group membership changes before enabling end-to-end encryption. Until then, do not market the service as end-to-end encrypted.

## Operational rule

A health endpoint must not reveal secrets, environment variables, database credentials, internal topology or user data. Logs must not contain authentication tokens, private keys or message contents.
