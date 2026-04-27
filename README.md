# Sentinel Core

Rust CLI detection engine for analyzing Soroban smart contracts.

## Features
- Detects common vulnerabilities: reentrancy, auth bypass, integer overflow
- JSON report output
- CI/CD friendly

## Usage
```bash
cargo run -- scan --contract path/to/contract.wasm
```
