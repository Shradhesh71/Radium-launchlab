use anchor_lang::prelude::*;

declare_id!("895K5UUSoUdnyKPoZmwsK6RceDFt4EKhPeH2XPHUV6iK");

pub mod instructions;
pub mod raydium;
pub mod state;

use instructions::*;
use raydium::{TokenMetadata, BondingCurveParams, VestingConfig};

#[program]
pub mod mercle_lab_task {
    use super::*;

    /// Initialize a new Raydium LaunchLab token launch
    /// 
    /// # Arguments
    /// * `pool_counter` - A unique counter to derive the base_mint PDA
    /// * `base_mint_bump` - The bump seed for the base_mint PDA
    /// * `token_metadata` - Token name, symbol, URI, and decimals
    /// * `bonding_curve` - Curve type, supply, fundraising target, etc.
    /// * `vesting_config` - Vesting schedule and creator fee settings
    pub fn initialize_launchpad(
        ctx: Context<InitializeLaunchpad>,
        pool_counter: u64,
        base_mint_bump: u8,
        token_metadata: TokenMetadata,
        bonding_curve: BondingCurveParams,
        vesting_config: VestingConfig,
    ) -> Result<()> {
        ctx.accounts.initialize_launchpad(
            pool_counter,
            base_mint_bump,
            token_metadata,
            bonding_curve,
            vesting_config,
        )
    }
}
