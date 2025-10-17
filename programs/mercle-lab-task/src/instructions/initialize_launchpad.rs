use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token};
use crate::raydium::{TokenMetadata, BondingCurveParams, VestingConfig};
use crate::state::UserPoolCounter;

declare_id!("DRay6fNdQ5J82H7xV6uq2aV3mNrUZ1J4PgSKsWgptcm6");

/// instruction to initialize a raydium LaunchLab token launch
#[derive(Accounts)]
#[instruction(pool_counter: u64)]
pub struct InitializeLaunchpad<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    /// user creating the pool (used for tracking)
    pub user: Signer<'info>,

    /// tracks how many pools this user has created
    #[account(
        init_if_needed,
        payer = payer,
        space = 8 + UserPoolCounter::INIT_SPACE,
        seeds = [UserPoolCounter::SEED_PREFIX, user.key().as_ref()],
        bump
    )]
    pub user_pool_counter: Account<'info, UserPoolCounter>,

    /// CHECK: Uninitialized PDA that Raydium will initialize as a mint
    #[account(
        mut,
        seeds = [b"base_mint", pool_counter.to_le_bytes().as_ref()],
        bump
    )]
    pub base_mint: UncheckedAccount<'info>,

    pub quote_mint: Account<'info, Mint>,

    /// CHECK: Validated by Raydium program
    pub config: UncheckedAccount<'info>,

    /// CHECK: Validated by Raydium program
    pub platform: UncheckedAccount<'info>,

    /// CHECK: Raydium LaunchLab program ID
    #[account(address = ID)]
    pub raydium_program: UncheckedAccount<'info>,

    /// CHECK: PDA with seeds ["vault_auth_seed"] from Raydium program
    #[account(
        seeds = [b"vault_auth_seed"],
        bump,
        seeds::program = raydium_program.key()
    )]
    pub authority: UncheckedAccount<'info>,

    /// CHECK: PDA with seeds ["pool", base_mint, quote_mint] from Raydium program
    #[account(
        mut,
        seeds = [b"pool", base_mint.key().as_ref(), quote_mint.key().as_ref()],
        bump,
        seeds::program = raydium_program.key()
    )]
    pub pool: UncheckedAccount<'info>,

    /// CHECK: PDA with seeds ["pool_vault", pool, base_mint] from Raydium program
    #[account(
        mut,
        seeds = [b"pool_vault", pool.key().as_ref(), base_mint.key().as_ref()],
        bump,
        seeds::program = raydium_program.key()
    )]
    pub vault_a: UncheckedAccount<'info>,

    /// CHECK: PDA with seeds ["pool_vault", pool, quote_mint] from Raydium program
    #[account(
        mut,
        seeds = [b"pool_vault", pool.key().as_ref(), quote_mint.key().as_ref()],
        bump,
        seeds::program = raydium_program.key()
    )]
    pub vault_b: UncheckedAccount<'info>,

    /// CHECK: Metaplex metadata PDA
    #[account(
        mut,
        seeds = [
            b"metadata",
            metadata_program.key().as_ref(),
            base_mint.key().as_ref()
        ],
        bump,
        seeds::program = metadata_program.key()
    )]
    pub metadata: UncheckedAccount<'info>,

    /// CHECK: PDA with seeds ["__event_authority"] from Raydium program
    #[account(
        seeds = [b"__event_authority"],
        bump,
        seeds::program = raydium_program.key()
    )]
    pub event_authority: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,

    /// CHECK: Metaplex Token Metadata Program
    pub metadata_program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

impl<'info> InitializeLaunchpad<'info> {
    pub fn initialize_launchpad(
        &mut self,
        pool_counter: u64,
        base_mint_bump: u8,
        token_metadata: TokenMetadata,
        bonding_curve: BondingCurveParams,
        vesting_config: VestingConfig,
    ) -> Result<()> {
        if self.user_pool_counter.user == Pubkey::default() {
            self.user_pool_counter.user = self.user.key();
            self.user_pool_counter.pool_count = 0;
        }
        self.user_pool_counter.pool_count = self.user_pool_counter.pool_count.checked_add(1)
            .ok_or(ProgramError::ArithmeticOverflow)?;

        // encode the three data buffers required by launchlab 
        let metadata_data = token_metadata.try_to_vec()?;
        let curve_data = bonding_curve.try_to_vec()?;
        let vesting_data = vesting_config.try_to_vec()?;

        // launchLab initializeV2 discriminator: [67, 153, 175, 39, 218, 16, 38, 32]
        let mut instruction_data = vec![67, 153, 175, 39, 218, 16, 38, 32];
        instruction_data.extend_from_slice(&metadata_data);
        instruction_data.extend_from_slice(&curve_data);
        instruction_data.extend_from_slice(&vesting_data);

        // All PDAs are derived on chain, minimizing client side work
        let pool_counter_bytes = pool_counter.to_le_bytes();
        let base_mint_seeds = &[
            b"base_mint".as_ref(),
            pool_counter_bytes.as_ref(),
            &[base_mint_bump],
        ];
        
        let account_metas = vec![
            AccountMeta::new(self.payer.key(), true),                    
            AccountMeta::new_readonly(self.user.key(), false),          
            AccountMeta::new_readonly(self.config.key(), false),        
            AccountMeta::new_readonly(self.platform.key(), false),        
            AccountMeta::new_readonly(self.authority.key(), false),      
            AccountMeta::new(self.pool.key(), false),                     
            AccountMeta::new(self.base_mint.key(), true),                 
            AccountMeta::new_readonly(self.quote_mint.key(), false),      
            AccountMeta::new(self.vault_a.key(), false),                 
            AccountMeta::new(self.vault_b.key(), false),                
            AccountMeta::new(self.metadata.key(), false),                 
            AccountMeta::new_readonly(self.token_program.key(), false),  
            AccountMeta::new_readonly(self.token_program.key(), false),   
            AccountMeta::new_readonly(self.metadata_program.key(), false),
            AccountMeta::new_readonly(self.system_program.key(), false), 
            AccountMeta::new_readonly(self.rent.key(), false),            
            AccountMeta::new_readonly(self.event_authority.key(), false),
            AccountMeta::new_readonly(self.raydium_program.key(), false), 
        ];

        let instruction = anchor_lang::solana_program::instruction::Instruction {
            program_id: self.raydium_program.key(),
            accounts: account_metas,
            data: instruction_data,
        };

        let account_infos = vec![
            self.payer.to_account_info(),
            self.user.to_account_info(),
            self.config.to_account_info(),
            self.platform.to_account_info(),
            self.authority.to_account_info(),
            self.pool.to_account_info(),
            self.base_mint.to_account_info(),
            self.quote_mint.to_account_info(),
            self.vault_a.to_account_info(),
            self.vault_b.to_account_info(),
            self.metadata.to_account_info(),
            self.token_program.to_account_info(),
            self.token_program.to_account_info(),
            self.metadata_program.to_account_info(),
            self.system_program.to_account_info(),
            self.rent.to_account_info(),
            self.event_authority.to_account_info(),
        ];

        anchor_lang::solana_program::program::invoke_signed(
            &instruction,
            &account_infos,
            &[base_mint_seeds],
        )?;

        Ok(())
    }
}
