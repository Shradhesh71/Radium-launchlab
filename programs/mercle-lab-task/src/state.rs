use anchor_lang::prelude::*;

/// state account to track the number of pools created by each user
#[account]
#[derive(InitSpace)]
pub struct UserPoolCounter {
    pub user: Pubkey,
    pub pool_count: u64,
}

impl UserPoolCounter {    
    pub const SEED_PREFIX: &'static [u8] = b"user_pool_counter";
}
