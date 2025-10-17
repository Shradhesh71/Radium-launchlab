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
    /// * `token_metadata` - Token name, symbol, URI, and decimals
    /// * `bonding_curve` - Curve type, supply, fundraising target, etc.
    /// * `vesting_config` - Vesting schedule and creator fee settings
    pub fn initialize_launchpad(
        ctx: Context<InitializeLaunchpad>,
        token_metadata: TokenMetadata,
        bonding_curve: BondingCurveParams,
        vesting_config: VestingConfig,
    ) -> Result<()> {
        ctx.accounts.initialize_launchpad(
            token_metadata,
            bonding_curve,
            vesting_config,
        )
    }
}
