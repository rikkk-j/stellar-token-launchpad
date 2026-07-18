# Contributing to Stellar Token Launchpad

This project participates in the **Stellar Wave Program** on Drips.

## Setup

```bash
rustup target add wasm32-unknown-unknown
git clone https://github.com/YOUR_ORG/stellar-token-launchpad.git
cd stellar-token-launchpad
cargo test --features testutils
```

## Wave Contribution Flow

1. Browse issues tagged **`Stellar Wave`** on this repo
2. Apply via the Drips Wave app — wait to be assigned before starting
3. Branch: `fix/<issue-number>-description` or `feat/<issue-number>-description`
4. PR must include `Closes #<issue-number>`
5. Respond to review feedback promptly

## Code Standards

- `cargo fmt` before committing
- `cargo clippy --features testutils` must pass with no warnings
- All new logic needs tests
- Public functions need `///` doc comments

## PR Checklist

- [ ] `cargo test --features testutils` passes
- [ ] `cargo fmt --check` passes
- [ ] `cargo clippy` passes
- [ ] New logic covered by tests
- [ ] PR references issue (`Closes #N`)
