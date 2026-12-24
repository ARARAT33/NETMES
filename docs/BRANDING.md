# NETMES branding patch

NETMES keeps the official Telegram Desktop source as a pinned submodule and applies a small, deterministic branding patch after checkout.

Run:

- Linux/macOS: `python3 scripts/apply-netmes-branding.py`
- Windows: `py -3 scripts/apply-netmes-branding.py`

The patch changes only:
- CMake project description and homepage metadata.
- The About dialog title.
- About dialog links to the NETMES repository and its licensing notes.

It deliberately does not remove Telegram attribution, alter the protocol, change cryptographic code, or rename internal CMake targets. The script fails closed if the expected upstream text is missing or ambiguous. Review the resulting submodule diff before building or distributing.

This is an initial identity patch, not a complete rebrand. Application icons, package identifiers, update channels, executable names and platform-specific bundle metadata still require separate audited changes.
