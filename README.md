# Stellar Token Launchpad

[![CI](https://github.com/YOUR_ORG/stellar-token-launchpad/actions/workflows/ci.yml/badge.svg)](https://github.com/YOUR_ORG/stellar-token-launchpad/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](./LICENSE)
[![Stellar Wave](https://img.shields.io/badge/Stellar-Wave%20Program-blue)](https://www.drips.network/wave/stellar)

A permissionless token creation and fair-launch distribution platform built on **Stellar** using **Soroban** smart contracts (Rust). Project creators escrow their token supply, set a sale price and contribution limits, and let contributors buy in during a fixed window. After the sale ends, creators receive raised funds and contributors claim their tokens — optionally with a linear vesting schedule.

## Architecture

```
LaunchpadContract
├── initialize(admin)
├── create_launch(creator, token, supply, price, sale_token, start, end, min, max)
├── contribute(launch_id, contributor, amount)   — buy tokens during active sale
├── finalize_launch(launch_id)                   — creator claims raised funds
├── cancel_launch(launch_id)                     — creator cancels, refunds available
├── claim_tokens(launch_id, claimant, cliff, vesting_end) — claim with linear vesting
├── claim_refund(launch_id, contributor)         — refund on cancelled launch
├── get_launch(launch_id)                        — read-only: full launch config
├── get_allocation(launch_id, contributor)       — read-only: contributor's paid amount
├── launch_count()                               — read-only: total launches created
├── pause() / unpause()                          — admin circuit breaker
└── transfer_admin(new_admin)
```

## Launch Lifecycle

```
create_launch → [start_ledger] → ACTIVE → [end_ledger] → finalize_launch → claim_tokens
                                         ↘ cancel_launch → claim_refund
```

## Vesting

Token claims use linear vesting with a cliff:
- Before `cliff_ledger`: 0 tokens claimable
- Between cliff and `vesting_end_ledger`: proportional unlock
- After `vesting_end_ledger`: 100% claimable

## Getting Started

```bash
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
cargo test --features testutils
```

## Contract Interface

| Function | Auth | Description |
|---|---|---|
| `initialize(admin)` | — | One-time setup |
| `create_launch(...)` | creator | Create and escrow token supply |
| `contribute(id, contributor, amount)` | contributor | Buy tokens during active sale |
| `finalize_launch(id)` | creator | End sale, receive funds |
| `cancel_launch(id)` | creator | Cancel sale, enable refunds |
| `claim_tokens(id, claimant, cliff, vest_end)` | claimant | Claim with vesting |
| `claim_refund(id, contributor)` | contributor | Refund from cancelled sale |
| `get_launch(id)` | — | Query full launch config |
| `get_allocation(id, contributor)` | — | Query contribution amount |
| `launch_count()` | — | Total launches created |
| `pause()` / `unpause()` | admin | Emergency controls |

## Events

| Event | Data |
|---|---|
| `created` | `(creator, token)` |
| `contrib` | `(contributor, amount)` |
| `final` | `total_raised` |
| `cancel` | `()` |
| `claimed` | `(claimant, amount)` |
| `refund` | `(contributor, amount)` |

## Roadmap / Open Issues

See [Issues](../../issues) tagged **`Stellar Wave`** for contribution opportunities:

- [ ] Whitelist-gated launches (KYC/allowlist)
- [ ] Soft cap / hard cap mechanics
- [ ] Multi-round launches (seed → public)
- [ ] Launch fee collected by protocol
- [ ] Testnet deploy script
- [ ] Refund pro-rata on partial fills

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md).

## Security

Unaudited. Do not use in production without a security audit.

## License

[MIT](./LICENSE)
# stellar-token-launchpad
