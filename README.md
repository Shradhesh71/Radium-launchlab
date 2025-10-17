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
    poolCounter,      // Unique counter for PDA derivation
    baseMintBump,     // PDA bump seed
    tokenMetadata,    // Token name, symbol, URI
    bondingCurve,     // Supply, pricing, migrate type
    vestingConfig     // Vesting schedule & fees
  )
  .accounts({ /* ... */ })
  .rpc();
```

## Architecture

**State Accounts**:
- `UserPoolCounter`: Tracks tokens created per user

**Key Implementation Details**:
- All Raydium PDAs derived on-chain using `seeds::program`
- Base mint is a PDA with seeds `["base_mint", pool_counter]`
- Uses `invoke_signed()` to sign with base_mint PDA
- Raydium's `initializeV2` initializes the uninitialized PDA

## Test Results

![Test Complete](./image.png)

```
✔ Creates LaunchLab token with PDA-based approach (2661ms)
```

**Latest Transaction**: [NeL435hoDfZs3aGAGf7ErmSTiCg2RuRhfVChRyJBDBmA](https://explorer.solana.com/tx/NeL435hoDfZs3aGAGf7ErmSTiCg2RuRhfVChRyJBDBmAarDgufCouCtYQn2dpvqwY9pNXPNzGbuJm1kSraaureo?cluster=devnet)

## References

- [Raydium SDK V2](https://github.com/raydium-io/raydium-sdk-V2)
- [Anchor Framework](https://www.anchor-lang.com/)
- [Solana Program Library](https://spl.solana.com/)
