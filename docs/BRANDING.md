# NETMES branding patch

NETMES keeps the official Telegram Desktop source as a pinned submodule and applies a small, deterministic identity patch after checkout.

Run:

- Linux/macOS: `python3 scripts/apply-netmes-branding.py`
- Windows: `py -3 scripts/apply-netmes-branding.py`

The current patch changes CMake product metadata and the About dialog identity and repository links. It does not remove required upstream attribution or alter Telegram's protocol/cryptographic code.

This is an early identity change, not a complete product adaptation. The next substantial client work is to introduce NETMES service interfaces and replace Telegram-specific account, transport, synchronization, push and update integrations. Package identifiers, icons and platform metadata will be adapted after the independent client runtime exists.
