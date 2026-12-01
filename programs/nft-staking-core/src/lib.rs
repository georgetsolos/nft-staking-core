pub mod constants;
pub mod error;
pub mod instructions;
pub mod oracle_state;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("EKRdf77Yjdqaxt9qYufdroJEtHbydVhj8cqJjGFVmJM8");

#[program]
pub mod nft_staking_core {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        crate::instructions::initialize::handle_initialize(ctx)
    }

    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        crate::instructions::increment::handle_increment(ctx)
    }

    pub fn initialize_staking(ctx: Context<InitializeStaking>) -> Result<()> {
        crate::instructions::initialize_staking::handle_initialize_staking(ctx)
    }

    pub fn stake(ctx: Context<Stake>) -> Result<()> {
        crate::instructions::stake::handle_stake(ctx)
    }

    pub fn claim_rewards(ctx: Context<ClaimRewards>) -> Result<()> {
        crate::instructions::claim_rewards::handle_claim_rewards(ctx)
    }

    pub fn unstake(ctx: Context<Unstake>) -> Result<()> {
        crate::instructions::unstake::handle_unstake(ctx)
    }

    pub fn burn_staked_nft(ctx: Context<BurnStakedNft>) -> Result<()> {
        crate::instructions::burn_staked_nft::handle_burn_staked_nft(ctx)
    }

    pub fn initialize_oracle(ctx: Context<InitializeOracle>) -> Result<()> {
        crate::instructions::initialize_oracle::handle_initialize_oracle(ctx)
    }

    pub fn update_oracle(ctx: Context<UpdateOracle>) -> Result<()> {
        crate::instructions::update_oracle::handle_update_oracle(ctx)
    }

    pub fn fund_vault(ctx: Context<FundVault>, amount: u64) -> Result<()> {
        crate::instructions::fund_vault::handle_fund_vault(ctx, amount)
    }

    pub fn transfer_nft(ctx: Context<TransferNft>) -> Result<()> {
        crate::instructions::transfer_nft::handle_transfer_nft(ctx)
    }
}
