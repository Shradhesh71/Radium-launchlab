use anchor_lang::prelude::*;
use std::str::FromStr;

#[derive(Clone)]
pub struct RaydiumLaunchLab;
impl anchor_lang::Id for RaydiumLaunchLab {
    fn id() -> Pubkey {
        // raydium launchLab program on devnet
        Pubkey::from_str("DRay6fNdQ5J82H7xV6uq2aV3mNrUZ1J4PgSKsWgptcm6")
            .expect("Invalid Raydium LaunchLab program id")
    }
}

// LaunchLab initializeV2 requires three encoded data buffers:
// Buffer 1: Token metadata (decimals, name, symbol, uri)
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct TokenMetadata {
    pub decimals: u8,
    pub name: String,
    pub symbol: String,
    pub uri: String,
}

// Buffer 2: bonding curve parameters
// Type 0 = ConstantCurve (requires totalSellA)
// Type 1 = FixedCurve
// Type 2 = LinearCurve
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct BondingCurveParams {
    pub index: u8,              // curve type: 0=Constant, 1=Fixed, 2=Linear
    pub supply: u64,            // total token supply
    pub total_sell_a: u64,      // total tokens to sell (for constantCurve)
    pub total_fund_raising_b: u64, // fundraising target in quote tokens
    pub migrate_type: u8,       // 0=amm, 1=cpmm
}

// Buffer 3: vesting and fee configuration
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct VestingConfig {
    pub total_locked_amount: u64,
    pub cliff_period: u64,
    pub unlock_period: u64,
    pub cpmm_creator_fee_on: u8, // 0=OnlyTokenA, 1=OnlyTokenB, 2=both
}

