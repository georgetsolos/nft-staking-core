use anchor_lang::prelude::*;

use crate::{constants::*, error::StakingError};

#[account]
#[derive(InitSpace)]
pub struct OracleState {
    // Metaplex Oracle validation bytes.
    pub validation_version: u8,
    pub create_result: u8,
    pub transfer_result: u8,
    pub burn_result: u8,
    pub update_result: u8,

    // Staking program metadata.
    pub collection: Pubkey,
    pub config: Pubkey,
    pub last_updated_at: i64,
    pub last_rewarded_boundary: i64,
    pub bump: u8,
}

pub fn seconds_since_midnight(timestamp: i64) -> Result<u64> {
    require!(timestamp >= 0, StakingError::InvalidTimestamp);

    Ok(timestamp as u64 % SECONDS_PER_DAY)
}

pub fn is_transfer_allowed(timestamp: i64) -> Result<bool> {
    let seconds = seconds_since_midnight(timestamp)?;

    Ok(seconds >= ORACLE_OPEN_TIME && seconds < ORACLE_CLOSE_TIME)
}

pub fn eligible_crank_boundary(timestamp: i64) -> Result<Option<i64>> {
    let seconds = seconds_since_midnight(timestamp)?;

    let day_start = timestamp - seconds as i64;

    for boundary in [ORACLE_OPEN_TIME, ORACLE_CLOSE_TIME] {
        if seconds >= boundary && seconds < boundary + CRANK_WINDOW {
            return Ok(Some(day_start + boundary as i64));
        }
    }

    Ok(None)
}
