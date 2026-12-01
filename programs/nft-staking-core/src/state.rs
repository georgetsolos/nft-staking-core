use anchor_lang::prelude::*;

use crate::constants::*;
use crate::error::StakingError;

// Temporary baseline account.
// Removed when staking initialization is implemented.
#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub count: u64,
    pub authority: Pubkey,
}

#[account]
#[derive(InitSpace)]
pub struct StakingConfig {
    pub authority: Pubkey,
    pub collection: Pubkey,
    pub reward_mint: Pubkey,
    pub daily_reward: u64,
    pub burn_bonus: u64,
    pub total_staked: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct StakeAccount {
    pub owner: Pubkey,
    pub asset: Pubkey,
    pub config: Pubkey,
    pub staked_at: i64,
    pub last_claimed_at: i64,
    pub reward_remainder: u64,
    pub total_claimed: u64,
    pub bump: u8,
}

impl StakeAccount {
    pub fn calculate_rewards(&self, current_time: i64, daily_reward: u64) -> Result<(u64, u64)> {
        let elapsed = current_time
            .checked_sub(self.last_claimed_at)
            .ok_or(StakingError::ArithmeticOverflow)?;

        require!(elapsed >= 0, StakingError::InvalidTimestamp);

        let numerator = (elapsed as u128)
            .checked_mul(daily_reward as u128)
            .ok_or(StakingError::ArithmeticOverflow)?
            .checked_add(self.reward_remainder as u128)
            .ok_or(StakingError::ArithmeticOverflow)?;

        let reward = numerator / SECONDS_PER_DAY as u128;
        let remainder = numerator % SECONDS_PER_DAY as u128;

        let reward = u64::try_from(reward).map_err(|_| error!(StakingError::ArithmeticOverflow))?;

        Ok((reward, remainder as u64))
    }
}
