pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("EKRdf77Yjdqaxt9qYufdroJEtHbydVhj8cqJjGFVmJM8");

#[program]
pub mod nft_staking_core {
    use super::*;

    // Temporary baseline instruction.
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        crate::instructions::initialize::handle_initialize(ctx)
    }

    // Temporary baseline instruction.
    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        crate::instructions::increment::handle_increment(ctx)
    }

    // Initialize the NFT staking program.
    pub fn initialize_staking(ctx: Context<InitializeStaking>) -> Result<()> {
        crate::instructions::initialize_staking::handle_initialize_staking(ctx)
    }
}
