use anchor_lang::prelude::Pubkey;
use nft_staking_core::{constants::*, state::StakeAccount};

fn sample_stake() -> StakeAccount {
    StakeAccount {
        owner: Pubkey::default(),
        asset: Pubkey::default(),
        config: Pubkey::default(),
        staked_at: 0,
        last_claimed_at: 0,
        reward_remainder: 0,
        total_claimed: 0,
        bump: 0,
    }
}

#[test]
fn test_one_day_reward() {
    let stake = sample_stake();

    let (reward, remainder) = stake.calculate_rewards(86_400, DAILY_REWARD).unwrap();

    assert_eq!(reward, 10 * TOKEN_UNIT);
    assert_eq!(remainder, 0);
}

#[test]
fn test_half_day_reward() {
    let stake = sample_stake();

    let (reward, _) = stake.calculate_rewards(43_200, DAILY_REWARD).unwrap();

    assert_eq!(reward, 5 * TOKEN_UNIT);
}

#[test]
fn test_zero_elapsed_time() {
    let stake = sample_stake();

    let (reward, _) = stake.calculate_rewards(0, DAILY_REWARD).unwrap();

    assert_eq!(reward, 0);
}

#[test]
fn test_invalid_timestamp() {
    let stake = sample_stake();

    assert!(stake.calculate_rewards(-1, DAILY_REWARD).is_err());
}

#[test]
fn test_repeated_claims_preserve_rewards() {
    let mut stake = sample_stake();
    let mut total = 0u64;

    for timestamp in 1..=100 {
        let (reward, remainder) = stake.calculate_rewards(timestamp, DAILY_REWARD).unwrap();

        total += reward;
        stake.last_claimed_at = timestamp;
        stake.reward_remainder = remainder;
    }

    let (expected, remainder) = sample_stake().calculate_rewards(100, DAILY_REWARD).unwrap();

    assert_eq!(total, expected);
    assert_eq!(stake.reward_remainder, remainder);
}

#[test]
fn test_burn_reward_amount() {
    let stake = sample_stake();

    let (pending, _) = stake.calculate_rewards(86_400, DAILY_REWARD).unwrap();

    let total = pending.checked_add(BURN_BONUS).unwrap();

    assert_eq!(total, 1_010 * TOKEN_UNIT);
}
