use anchor_lang::prelude::*;

use mpl_core::{
    accounts::BaseAssetV1,
    instructions::AddPluginV1CpiBuilder,
    types::{
        BurnDelegate, FreezeDelegate, Key as CoreKey, Plugin, PluginAuthority, UpdateAuthority,
    },
};

use crate::{
    constants::*,
    error::StakingError,
    instructions::collection_stats::update_collection_stats,
    state::{StakeAccount, StakingConfig},
};

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    /// CHECK: Validated against the Metaplex Core
    /// program and deserialized in the handler.
    #[account(mut, owner = mpl_core::ID)]
    pub asset: UncheckedAccount<'info>,

    /// CHECK: Validated against staking configuration.
    #[account(mut, owner = mpl_core::ID)]
    pub collection: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [
            CONFIG_SEED,
            collection.key().as_ref()
        ],
        bump = config.bump,
        has_one = collection
    )]
    pub config: Account<'info, StakingConfig>,

    #[account(
        init,
        payer = owner,
        space = 8 + StakeAccount::INIT_SPACE,
        seeds = [
            STAKE_SEED,
            config.key().as_ref(),
            asset.key().as_ref()
        ],
        bump
    )]
    pub stake_account: Account<'info, StakeAccount>,

    /// CHECK: Fixed executable Metaplex Core program.
    #[account(address = mpl_core::ID, executable)]
    pub core_program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handle_stake(ctx: Context<Stake>) -> Result<()> {
    let asset_info = ctx.accounts.asset.to_account_info();

    // Validate the NFT before modifying its plugins.
    let asset =
        BaseAssetV1::try_from(&asset_info).map_err(|_| error!(StakingError::InvalidOwner))?;

    require!(asset.key == CoreKey::AssetV1, StakingError::InvalidOwner);

    require_keys_eq!(
        asset.owner,
        ctx.accounts.owner.key(),
        StakingError::InvalidOwner
    );

    require!(
        asset.update_authority == UpdateAuthority::Collection(ctx.accounts.collection.key()),
        StakingError::InvalidCollection
    );

    let config_key = ctx.accounts.config.key();
    let collection_key = ctx.accounts.collection.key();

    let core_program = ctx.accounts.core_program.to_account_info();

    let collection = ctx.accounts.collection.to_account_info();

    let owner = ctx.accounts.owner.to_account_info();

    let config_info = ctx.accounts.config.to_account_info();

    let system_program = ctx.accounts.system_program.to_account_info();

    // Install BurnDelegate before freezing the NFT.
    AddPluginV1CpiBuilder::new(&core_program)
        .asset(&asset_info)
        .collection(Some(&collection))
        .payer(&owner)
        .authority(Some(&owner))
        .system_program(&system_program)
        .plugin(Plugin::BurnDelegate(BurnDelegate {}))
        .init_authority(PluginAuthority::Address {
            address: config_key,
        })
        .invoke()?;

    // Freeze the NFT using FreezeDelegate.
    AddPluginV1CpiBuilder::new(&core_program)
        .asset(&asset_info)
        .collection(Some(&collection))
        .payer(&owner)
        .authority(Some(&owner))
        .system_program(&system_program)
        .plugin(Plugin::FreezeDelegate(FreezeDelegate { frozen: true }))
        .init_authority(PluginAuthority::Address {
            address: config_key,
        })
        .invoke()?;

    let now = Clock::get()?.unix_timestamp;

    let stake = &mut ctx.accounts.stake_account;

    stake.owner = ctx.accounts.owner.key();
    stake.asset = ctx.accounts.asset.key();
    stake.config = config_key;
    stake.staked_at = now;
    stake.last_claimed_at = now;
    stake.reward_remainder = 0;
    stake.total_claimed = 0;
    stake.bump = ctx.bumps.stake_account;

    let new_total = ctx
        .accounts
        .config
        .total_staked
        .checked_add(1)
        .ok_or(StakingError::ArithmeticOverflow)?;

    let bump = [ctx.accounts.config.bump];

    let seeds: &[&[u8]] = &[CONFIG_SEED, collection_key.as_ref(), &bump];

    update_collection_stats(
        &core_program,
        &collection,
        &owner,
        &config_info,
        &system_program,
        new_total,
        &[seeds],
    )?;

    ctx.accounts.config.total_staked = new_total;

    msg!("NFT staked successfully");
    msg!("Asset: {}", stake.asset);
    msg!("Owner: {}", stake.owner);
    msg!("Total staked: {}", new_total);

    Ok(())
}
