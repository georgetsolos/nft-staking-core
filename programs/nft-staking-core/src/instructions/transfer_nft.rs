use anchor_lang::prelude::*;

use mpl_core::{accounts::BaseAssetV1, instructions::TransferV1CpiBuilder, types::UpdateAuthority};

use crate::{
    constants::*,
    error::StakingError,
    oracle_state::{is_transfer_allowed, OracleState},
    state::StakingConfig,
};

#[derive(Accounts)]
pub struct TransferNft<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    /// CHECK: Validated in the handler.
    #[account(mut, owner = mpl_core::ID)]
    pub asset: UncheckedAccount<'info>,

    /// CHECK: Validated against config.
    #[account(owner = mpl_core::ID)]
    pub collection: UncheckedAccount<'info>,

    /// CHECK: Recipient of the NFT.
    pub new_owner: UncheckedAccount<'info>,

    #[account(
        seeds = [
            CONFIG_SEED,
            collection.key().as_ref()
        ],
        bump = config.bump,
        has_one = collection
    )]
    pub config: Account<'info, StakingConfig>,

    #[account(
        seeds = [
            ORACLE_SEED,
            config.key().as_ref()
        ],
        bump = oracle.bump,
        has_one = config,
        has_one = collection
    )]
    pub oracle: Account<'info, OracleState>,

    /// CHECK: Fixed executable Core program.
    #[account(address = mpl_core::ID, executable)]
    pub core_program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handle_transfer_nft(ctx: Context<TransferNft>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;

    // Enforce actual blockchain time.
    require!(is_transfer_allowed(now)?, StakingError::TransferNotAllowed);

    // Oracle must contain a Pass result.
    require!(
        ctx.accounts.oracle.transfer_result == 2,
        StakingError::TransferNotAllowed
    );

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

    let core_program = ctx.accounts.core_program.to_account_info();

    let collection = ctx.accounts.collection.to_account_info();

    let owner = ctx.accounts.owner.to_account_info();

    let new_owner = ctx.accounts.new_owner.to_account_info();

    let oracle = ctx.accounts.oracle.to_account_info();

    let system_program = ctx.accounts.system_program.to_account_info();

    // Core also enforces its normal plugin checks.
    TransferV1CpiBuilder::new(&core_program)
        .asset(&asset_info)
        .collection(Some(&collection))
        .payer(&owner)
        .authority(Some(&owner))
        .new_owner(&new_owner)
        .system_program(Some(&system_program))
        .add_remaining_account(&oracle, false, false)
        .invoke()?;

    msg!("NFT transferred successfully");
    msg!("Previous owner: {}", owner.key);
    msg!("New owner: {}", new_owner.key);
    msg!("Oracle validation: Pass");

    Ok(())
}
