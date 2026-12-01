use anchor_lang::prelude::*;

use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, MintTo, Token, TokenAccount},
};

use mpl_core::{
    accounts::BaseAssetV1,
    fetch_plugin,
    instructions::{BurnV1CpiBuilder, UpdatePluginV1CpiBuilder},
    types::{BurnDelegate, FreezeDelegate, Plugin, PluginAuthority, PluginType, UpdateAuthority},
};

use crate::{
    constants::*,
    error::StakingError,
    instructions::collection_stats::update_collection_stats,
    state::{StakeAccount, StakingConfig},
};

#[derive(Accounts)]
pub struct BurnStakedNft<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    /// CHECK: Validated in the handler.
    #[account(mut, owner = mpl_core::ID)]
    pub asset: UncheckedAccount<'info>,

    /// CHECK: Validated against config.
    #[account(mut, owner = mpl_core::ID)]
    pub collection: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [
            CONFIG_SEED,
            collection.key().as_ref()
        ],
        bump = config.bump,
        has_one = collection,
        has_one = reward_mint
    )]
    pub config: Box<Account<'info, StakingConfig>>,

    #[account(
        mut,
        close = owner,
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
    pub stake_account: Box<Account<'info, StakeAccount>>,

    #[account(
        mut,
        seeds = [
            REWARD_MINT_SEED,
            config.key().as_ref()
        ],
        bump,
        mint::authority = config
    )]
    pub reward_mint: Box<Account<'info, Mint>>,

    #[account(
        init_if_needed,
        payer = owner,
        associated_token::mint = reward_mint,
        associated_token::authority = owner
    )]
    pub reward_ata: Box<Account<'info, TokenAccount>>,

    /// CHECK: Fixed executable Core program.
    #[account(address = mpl_core::ID, executable)]
    pub core_program: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,

    pub associated_token_program: Program<'info, AssociatedToken>,

    pub system_program: Program<'info, System>,
}

pub fn handle_burn_staked_nft(ctx: Context<BurnStakedNft>) -> Result<()> {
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

    let expected_authority = PluginAuthority::Address {
        address: ctx.accounts.config.key(),
    };

    // Verify the NFT is still frozen.
    let (freeze_authority, freeze, _) =
        fetch_plugin::<BaseAssetV1, FreezeDelegate>(&asset_info, PluginType::FreezeDelegate)
            .map_err(|_| error!(StakingError::NotStaked))?;

    require!(freeze.frozen, StakingError::NotStaked);

    require!(
        freeze_authority == expected_authority,
        StakingError::InvalidPluginAuthority
    );

    // Verify the staking PDA controls BurnDelegate.
    let (burn_authority, _, _) =
        fetch_plugin::<BaseAssetV1, BurnDelegate>(&asset_info, PluginType::BurnDelegate)
            .map_err(|_| error!(StakingError::InvalidPluginAuthority))?;

    require!(
        burn_authority == expected_authority,
        StakingError::InvalidPluginAuthority
    );

    let now = Clock::get()?.unix_timestamp;

    let (pending_reward, _) = ctx
        .accounts
        .stake_account
        .calculate_rewards(now, ctx.accounts.config.daily_reward)?;

    let total_reward = pending_reward
        .checked_add(ctx.accounts.config.burn_bonus)
        .ok_or(StakingError::ArithmeticOverflow)?;

    let new_total = ctx
        .accounts
        .config
        .total_staked
        .checked_sub(1)
        .ok_or(StakingError::ArithmeticOverflow)?;

    let collection_key = ctx.accounts.collection.key();
    let bump = [ctx.accounts.config.bump];

    let seeds: &[&[u8]] = &[CONFIG_SEED, collection_key.as_ref(), &bump];

    let signer_seeds = &[seeds];

    let core_program = ctx.accounts.core_program.to_account_info();

    let collection = ctx.accounts.collection.to_account_info();

    let owner = ctx.accounts.owner.to_account_info();

    let config = ctx.accounts.config.to_account_info();

    let system_program = ctx.accounts.system_program.to_account_info();

    // Unfreeze immediately before burning.
    UpdatePluginV1CpiBuilder::new(&core_program)
        .asset(&asset_info)
        .collection(Some(&collection))
        .payer(&owner)
        .authority(Some(&config))
        .system_program(&system_program)
        .plugin(Plugin::FreezeDelegate(FreezeDelegate { frozen: false }))
        .invoke_signed(signer_seeds)?;

    // Permanently destroy the NFT using BurnDelegate.
    BurnV1CpiBuilder::new(&core_program)
        .asset(&asset_info)
        .collection(Some(&collection))
        .payer(&owner)
        .authority(Some(&config))
        .system_program(Some(&system_program))
        .invoke_signed(signer_seeds)?;

    // Mint pending rewards plus the burn bonus.
    let cpi_accounts = MintTo {
        mint: ctx.accounts.reward_mint.to_account_info(),
        to: ctx.accounts.reward_ata.to_account_info(),
        authority: config.clone(),
    };

    token::mint_to(
        CpiContext::new(ctx.accounts.token_program.key(), cpi_accounts).with_signer(signer_seeds),
        total_reward,
    )?;

    // Update collection-level staking statistics.
    update_collection_stats(
        &core_program,
        &collection,
        &owner,
        &config,
        &system_program,
        new_total,
        signer_seeds,
    )?;

    ctx.accounts.config.total_staked = new_total;

    msg!("NFT permanently burned successfully");
    msg!("Pending rewards: {}", pending_reward);
    msg!("Burn bonus: {}", ctx.accounts.config.burn_bonus);
    msg!("Total reward: {}", total_reward);
    msg!("Collection total_staked: {}", new_total);

    Ok(())
}
