# Security Policy

`Capira-contract` is the immutable Soroban commitment anchoring layer for institutional Real-World Asset distributions. Smart contract security and authorization soundness are critical.

## Reporting a Vulnerability

**Do not open a public GitHub issue for security vulnerabilities.**

Please report vulnerabilities privately to **chisomsk2016@gmail.com** or via GitHub Security Advisories with:
- Affected entrypoint or storage module (`src/lib.rs`, `src/storage.rs`, `src/types.rs`, `src/error.rs`)
- Reproduction test case (Soroban `testutils` or `proptest` counterexample)
- Impact description (e.g., auth bypass, commitment overwrite, TTL expiration loss, storage DoS)

We aim to respond within **48 hours** and coordinate responsible disclosure after a fix is verified.
