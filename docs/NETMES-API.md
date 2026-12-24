# NETMES service API — initial contract

**Status:** design draft; no production backend is implemented yet.

This API is for a future independent NETMES service. It is not the Telegram API and does not connect to Telegram's private servers.

## Principles

- HTTPS only outside local development.
- Version all public endpoints under `/v1`.
- Authenticate every private endpoint with short-lived access tokens and revocable device sessions.
- Use opaque server-generated IDs; never expose sequential database IDs.
- Paginate message history with stable cursors.
- Make message submission idempotent with a client-generated idempotency key.
- Validate content type, payload size, membership and rate limits server-side.
- Do not log message bodies, passwords, access tokens or encryption keys.
- Keep attachment transfer separate from message metadata and enforce quotas.
- Define end-to-end encryption before claiming that message contents are private from the service operator.

## Initial resources

| Resource | Purpose |
|---|---|
| Account | Registration, profile and account state |
| Device | Sessions, device labels and revocation |
| Conversation | Direct chats and group membership |
| Message | Ordered conversation events and delivery state |
| Attachment | Upload metadata, content hash and access policy |
| Membership | Roles, permissions, invitations and bans |
| Event cursor | Incremental sync and reconnect recovery |

## Planned endpoint families

- `GET /healthz` — process liveness.
- `GET /readyz` — readiness, including required dependency checks.
- `POST /v1/accounts` — account registration.
- `POST /v1/sessions` — authenticate a device.
- `DELETE /v1/sessions/current` — revoke the current session.
- `GET /v1/conversations` — list conversations visible to the current account.
- `POST /v1/conversations` — create a direct or group conversation.
- `GET /v1/conversations/{conversation_id}/messages` — read a cursor-paginated history.
- `POST /v1/conversations/{conversation_id}/messages` — submit an idempotent message.
- `POST /v1/attachments` — begin an attachment upload.
- `GET /v1/sync?cursor=...` — retrieve events since a cursor.

## Message envelope (proposed)

A message envelope should contain a message ID, conversation ID, sender device ID, client timestamp, server sequence, content type, ciphertext or explicitly marked plaintext payload, attachment references and an idempotency key. The server must validate authorization and envelope size. The server sequence, not a client clock, determines canonical ordering.

## Not yet specified

Account recovery, multi-device key synchronization, group key rotation, abuse reporting for encrypted content, push delivery, federation, voice/video signaling, retention, legal requests and backup semantics require separate decisions and threat modeling before implementation.
