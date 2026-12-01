use anchor_lang::prelude::*;

use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, MintTo, Token, TokenAccount},
};

use mpl_core::{
    accounts::BaseAssetV1,
    fetch_plugin,
    types::{FreezeDelegate, PluginAuthority, PluginType, UpdateAuthority},
};

use crate::{
    constants::*,
    error::StakingError,
    state::{StakeAccount, StakingConfig},
};

#[derive(Accounts)]
pub struct ClaimRewards<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    /// CHECK: Core NFT ownership and plugins
    /// are validated in the handler.
    #[account(owner = mpl_core::ID)]
    pub asset: UncheckedAccount<'info>,

    /// CHECK: Validated against the config PDA.
    #[account(owner = mpl_core::ID)]
    pub collection: UncheckedAccount<'info>,

    #[account(
        seeds = [
            CONFIG_SEED,
            collection.key().as_ref()
        ],
        bump = config.bump,
        has_one = collection,
        has_one = reward_mint
    )]
    pub config: Account<'info, StakingConfig>,

    #[account(
        mut,
        seeds = [
            STAKE_SEED,
            config.key().as_ref(),
            asset.key().as_ref()
        ],
        bump = stake_account.bump,
        has_one = owner,
        has_one = asset,
        has_one = config
    )]
    pub stake_account: Account<'info, StakeAccount>,

    #[account(
        mut,
        seeds = [
            REWARD_MINT_SEED,
            config.key().as_ref()
        ],
        bump,
        mint::authority = config
    )]
    pub reward_mint: Account<'info, Mint>,

    #[account(
        init_if_needed,
        payer = owner,
        associated_token::mint = reward_mint,
        associated_token::authority = owner
    )]
    pub reward_ata: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,

    pub associated_token_program: Program<'info, AssociatedToken>,

    pub system_program: Program<'info, System>,
}

pub fn handle_claim_rewards(ctx: Context<ClaimRewards>) -> Result<()> {
    let asset_info = ctx.accounts.asset.to_account_info();

    let asset =
        BaseAssetV1::try_from(&asset_info).map_err(|_| error!(StakingError::InvalidOwner))?;

    require_keys_eq!(
        asset.owner,
        ctx.accounts.owner.key(),
        StakingError::InvalidOwner
    );

    require!(
        asset.update_authority == UpdateAuthority::Collection(ctx.accounts.collection.key()),
        StakingError::InvalidCollection
    );

    // Confirm that the NFT remains frozen.
    let (freeze_authority, freeze_delegate, _) =
        fetch_plugin::<BaseAssetV1, FreezeDelegate>(&asset_info, PluginType::FreezeDelegate)
            .map_err(|_| error!(StakingError::NotStaked))?;

    require!(freeze_delegate.frozen, StakingError::NotStaked);

    require!(
        freeze_authority
            == PluginAuthority::Address {
                address: ctx.accounts.config.key(),
            },
        StakingError::InvalidPluginAuthority
    );

    let now = Clock::get()?.unix_timestamp;

    let (reward, remainder) = ctx
        .accounts
        .stake_account
        .calculate_rewards(now, ctx.accounts.config.daily_reward)?;

    require!(reward > 0, StakingError::NoRewards);

    let collection_key = ctx.accounts.collection.key();
    let bump = [ctx.accounts.config.bump];

    let seeds: &[&[u8]] = &[CONFIG_SEED, collection_key.as_ref(), &bump];

    let signer_seeds = &[seeds];

    // Mint reward tokens into the user's ATA.
    let cpi_accounts = MintTo {
        mint: ctx.accounts.reward_mint.to_account_info(),
        to: ctx.accounts.reward_ata.to_account_info(),
        authority: ctx.accounts.config.to_account_info(),
    };

    let cpi_context =
        CpiContext::new(ctx.accounts.token_program.key(), cpi_accounts).with_signer(signer_seeds);

    token::mint_to(cpi_context, reward)?;

    // Prevent claiming the same rewards twice.
    let stake = &mut ctx.accounts.stake_account;

    stake.last_claimed_at = now;
    stake.reward_remainder = remainder;

    stake.total_claimed = stake
        .total_claimed
        .checked_add(reward)
        .ok_or(StakingError::ArithmeticOverflow)?;

    msg!("Rewards claimed successfully");
    msg!("Reward base units: {}", reward);
    msg!("Total claimed: {}", stake.total_claimed);
    msg!("NFT remains staked");

    Ok(())
}
