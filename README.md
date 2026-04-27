# sentinel-core

CLI static analysis engine for detecting vulnerabilities in Soroban smart contracts.

Part of [Sentinel Protocol Labs](https://github.com/Sentinel-Protocol-Labs) — a security toolkit for the Stellar/Soroban ecosystem.

---

## Overview

`sentinel-core` is a Rust CLI tool that scans Soroban contract source code for common security vulnerabilities. It outputs findings in human-readable or JSON format, making it easy to integrate into CI/CD pipelines.

---

## Detectors

| Detector | Severity | Status |
|----------|----------|--------|
| `missing-auth` — detects functions missing `require_auth()` | HIGH | ✅ Implemented |
| `integer-overflow` — detects unchecked arithmetic operations | HIGH | 🚧 TODO |
| `unprotected-admin` — detects admin functions without access control | CRITICAL | 🚧 TODO |
| `missing-event-emission` — detects state changes without events | LOW | 🚧 TODO |

---

## Usage

```bash
# Scan a contract source file
cargo run -- scan --contract path/to/contract.rs

# Output as JSON
cargo run -- scan --contract path/to/contract.rs --output json
```

### Example Output
```
[HIGH] missing-auth — Function at line 12 may be missing require_auth()
[HIGH] missing-auth — Function at line 28 may be missing require_auth()
```

---

## Setup

```bash
cargo build
cargo test
```

---

## Contributing

Open issues are tagged for [Drips Stellar Wave](https://drips.network). Pick an issue, fix it, earn rewards.

## License
MIT
