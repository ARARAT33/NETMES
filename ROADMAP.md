# NETMES roadmap

This roadmap separates verified bootstrap work from future implementation. A checkbox is marked complete only after the corresponding code and checks exist.

## Phase 0 — Repository foundation
- [x] Confirm the NETMES repository and write access.
- [x] Identify the official Telegram Desktop upstream repository.
- [x] Record the upstream GPL-3.0 license and OpenSSL exception.
- [x] Pin the upstream source as a Git submodule.
- [x] Document architecture boundaries and licensing obligations.
- [x] Add Linux/macOS and Windows bootstrap scripts.
- [x] Add CI checks for submodule integrity and project documentation.
- [x] Add a manual Linux build workflow and protected-secret handling.
- [ ] Run a clean native Linux build and inspect its artifact.
- [ ] Verify the upstream build prerequisites and compile a clean baseline.

## Phase 1 — NETMES identity and desktop shell
- [x] Add an initial checked patch for CMake description, homepage and About dialog identity.
- [ ] Replace remaining application name, package identifiers, icons and platform assets where legally and technically appropriate.
- [ ] Add NETMES-specific About, version and support information.
- [ ] Add a NETMES settings section without breaking upstream settings.
- [ ] Add a separate NETMES configuration profile and data directory.
- [ ] Add Windows, Linux and macOS build workflows.

## Phase 2 — Client quality and communication
- [ ] Audit login, session, media, file transfer, notification and call flows.
- [ ] Add regression tests for NETMES-owned changes.
- [ ] Add accessibility, keyboard navigation and responsive layout improvements.
- [ ] Add localization infrastructure and Armenian, English and Russian translations.

## Phase 3 — Independent NETMES network
- [ ] Specify account identity, registration, authentication and recovery.
- [ ] Specify message delivery, sync, attachments, groups, channels and presence APIs.
- [ ] Implement a separately deployable backend and documented API.
- [ ] Define end-to-end encryption and key lifecycle using reviewed standards and libraries.
- [ ] Add abuse prevention, rate limits, reporting, blocking and moderation controls.
- [ ] Add backups, observability, migrations and disaster recovery.

## Phase 4 — Release engineering
- [ ] Reproducible builds and signed release artifacts.
- [ ] Dependency and license inventory.
- [ ] Security threat model and independent review.
- [ ] Installation, update, rollback and data migration tests.
- [ ] Public release notes and support documentation.

## Non-goals / constraints
- Do not claim access to Telegram's private server source.
- Do not silently send NETMES user data to Telegram services.
- Do not implement custom cryptography.
- Do not mark features complete based only on mockups or documentation.
