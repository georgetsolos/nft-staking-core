use anchor_lang::prelude::*;

use anchor_lang::system_program::{self, Transfer};

use crate::{constants::*, state::StakingConfig};

#[derive(Accounts)]
pub struct FundVault<'info> {
    #[account(mut)]
    pub funder: Signer<'info>,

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
            VAULT_SEED,
            config.key().as_ref()
        ],
        bump
    )]
    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handle_fund_vault(ctx: Context<FundVault>, amount: u64) -> Result<()> {
    let accounts = Transfer {
        from: ctx.accounts.funder.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
    };

    let cpi_context = CpiContext::new(ctx.accounts.system_program.key(), accounts);

    system_program::transfer(cpi_context, amount)?;

    msg!("Vault funded: {} lamports", amount);

    Ok(())
}
