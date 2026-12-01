use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

use crate::{
    constants::*,
    error::StakingError,
    oracle_state::{eligible_crank_boundary, is_transfer_allowed, OracleState},
    state::StakingConfig,
};

#[derive(Accounts)]
pub struct UpdateOracle<'info> {
    #[account(mut)]
    pub caller: Signer<'info>,

    #[account(
        seeds = [
            CONFIG_SEED,
            config.collection.as_ref()
        ],
        bump = config.bump
    )]
    pub config: Account<'info, StakingConfig>,

    #[account(
        mut,
        seeds = [
            ORACLE_SEED,
            config.key().as_ref()
        ],
        bump = oracle.bump,
        has_one = config,
        constraint =
            oracle.collection == config.collection
            @ StakingError::InvalidCollection
    )]
    pub oracle: Account<'info, OracleState>,

    #[account(
        mut,
        seeds = [
            VAULT_SEED,
            config.key().as_ref()
        ],
        bump
    )]
    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handle_update_oracle(ctx: Context<UpdateOracle>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;

    require!(
        now >= ctx.accounts.oracle.last_updated_at,
        StakingError::InvalidTimestamp
    );

    let allowed = is_transfer_allowed(now)?;

    let new_result: u8 = if allowed { 2 } else { 1 };

    let previous_result = ctx.accounts.oracle.transfer_result;

    ctx.accounts.oracle.transfer_result = new_result;

    ctx.accounts.oracle.last_updated_at = now;

    let mut paid_reward = false;

    if let Some(boundary) = eligible_crank_boundary(now)? {
        let not_rewarded = boundary > ctx.accounts.oracle.last_rewarded_boundary;

        let rent_reserve = Rent::get()?.minimum_balance(0);

        let available = ctx
            .accounts
            .vault
            .to_account_info()
            .lamports()
            .saturating_sub(rent_reserve);

        if not_rewarded && available >= CRANK_REWARD {
            let config_key = ctx.accounts.config.key();

            let bump = [ctx.bumps.vault];

            let seeds: &[&[u8]] = &[VAULT_SEED, config_key.as_ref(), &bump];

            let signer_seeds = &[seeds];

            let accounts = Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.caller.to_account_info(),
            };

            let cpi_context = CpiContext::new(ctx.accounts.system_program.key(), accounts)
                .with_signer(signer_seeds);

            system_program::transfer(cpi_context, CRANK_REWARD)?;

            ctx.accounts.oracle.last_rewarded_boundary = boundary;

            paid_reward = true;

            msg!("Crank reward paid: {} lamports", CRANK_REWARD);
        }
    }

    msg!("Oracle updated successfully");
    msg!("Previous result: {}", previous_result);
    msg!("Current result: {}", new_result);
    msg!("Transfer allowed: {}", allowed);
    msg!("Crank reward paid: {}", paid_reward);

    Ok(())
}
