# Raydium LaunchLab Token Creation via CPI

An Anchor program that creates tokens on Raydium LaunchLab through CPI

## Overview

**Program ID (Devnet)**: `895K5UUSoUdnyKPoZmwsK6RceDFt4EKhPeH2XPHUV6iK`

**Raydium LaunchLab (Devnet)**: `DRay6fNdQ5J82H7xV6uq2aV3mNrUZ1J4PgSKsWgptcm6`

## Quick Start

```bash
# Install dependencies
yarn install

# Build program
cargo build-sbf

# Deploy to devnet
solana program deploy target/deploy/mercle_lab_task.so -u devnet

# Run tests
ANCHOR_PROVIDER_URL=https://api.devnet.solana.com ANCHOR_WALLET=~/.config/solana/id.json \
  yarn run ts-mocha -p ./tsconfig.json -t 1000000 tests/initialize-launchpad.ts
```

## Usage

```typescript
await program.methods
  .initializeLaunchpad(
    tokenMetadata,    // Token name, symbol, URI
    bondingCurve,     // Supply, pricing, migrate type
    vestingConfig     // Vesting schedule & fees
  )
  .accounts({ /* ... */ })
  .signers([baseMintKeypair])
  .rpc();
```

## Architecture

**State Accounts**:
- `UserPoolCounter`: Tracks tokens created per user

**Key Implementation Details**:
- All Raydium PDAs derived on-chain using `seeds::program`
- No `remaining_accounts` used
- Base mint passed as signer (Raydium initializes it)

## Test Results

![Test Complete](./image.png)

```
✔ Creates LaunchLab token with PDA-based approach (1789ms)
```

**Latest Transaction**: [J75XFSuqNjZkmsyBfwavErGWBNfZ4FoeJcG6FvGy5v5R](https://explorer.solana.com/tx/J75XFSuqNjZkmsyBfwavErGWBNfZ4FoeJcG6FvGy5v5ReWR9YLjNVJSvk7kjTwC3Jd4GcLSaf8JwHXbV7n74qyW?cluster=devnet)

## References

- [Raydium SDK V2](https://github.com/raydium-io/raydium-sdk-V2)
- [Anchor Framework](https://www.anchor-lang.com/)
- [Solana Program Library](https://spl.solana.com/)
