# Security policy

NETMES is an early-stage project. Do not use it for sensitive communications or production accounts until the security architecture has been implemented and independently reviewed.

## Reporting a vulnerability

Please do not publish exploitable details in a public issue. Use GitHub's private vulnerability reporting feature for this repository if it is enabled. If it is unavailable, contact the repository maintainer privately through a verified channel.

Include affected commit or release, platform, impact, reproduction steps and any proof-of-concept that does not expose real user data.

## Security principles

- No custom cryptographic algorithms.
- Use maintained, reviewed cryptographic libraries and standard protocols.
- Keep secrets out of source control and logs.
- Apply least privilege, input validation, rate limits and secure defaults.
- Protect account recovery and session revocation.
- Treat attachments and untrusted message content as hostile input.
- Require review and regression tests for security-sensitive changes.
