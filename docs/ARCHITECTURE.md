# NETMES architecture

## Current repository state

NETMES is being bootstrapped around the official Telegram Desktop client source. The upstream project is included as a Git submodule at `upstream/telegram-desktop`, pinned to a known commit. This keeps the upstream history and license notices intact and avoids copying a very large upstream tree through a partial file-by-file import.

## Architectural boundaries

1. **Upstream client layer** — code in the submodule. Treat it as third-party GPL-licensed code. Keep NETMES-specific changes in clearly documented patches or a maintained fork strategy.
2. **NETMES desktop identity layer** — application branding, product metadata, settings, localization and packaging owned by NETMES.
3. **NETMES network adapter** — a future explicit interface between the client and NETMES services. It must not assume Telegram's private backend is available.
4. **NETMES backend** — a separately deployable service to be designed and implemented. Client-side changes alone do not create a functioning independent messenger network.
5. **Security layer** — reviewed cryptographic libraries, secure storage, key lifecycle, transport security, update integrity and threat-model-driven tests.

## Data and account separation

NETMES must clearly identify which service a user is connected to. Telegram sessions and NETMES sessions must not be conflated. No account migration, data transfer or external service connection should occur without an explicit user action and clear disclosure.

## Build strategy

First establish a clean upstream build using the upstream instructions for the selected platform. Only then introduce small, reviewable NETMES changes and keep a baseline build available. Build workflows should pin dependencies and publish logs and artifacts.

## Current limitations

This repository bootstrap does not yet contain a NETMES backend, independent account system, independent message protocol, calls infrastructure or end-to-end encryption implementation. Those require separate design, implementation and security review.
