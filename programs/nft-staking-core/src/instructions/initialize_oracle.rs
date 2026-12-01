use anchor_lang::prelude::*;

use mpl_core::{
    instructions::AddCollectionExternalPluginAdapterV1CpiBuilder,
    types::{
        ExternalPluginAdapterInitInfo, HookableLifecycleEvent, OracleInitInfo, PluginAuthority,
        ValidationResultsOffset,
    },
    ExternalCheckResultBits,
};

use crate::{
    constants::*,
    oracle_state::{is_transfer_allowed, OracleState},
    state::StakingConfig,
};

#[derive(Accounts)]
pub struct InitializeOracle<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    /// CHECK: Validated against config and Core.
    #[account(mut, owner = mpl_core::ID)]
    pub collection: UncheckedAccount<'info>,

    #[account(
        seeds = [
            CONFIG_SEED,
            collection.key().as_ref()
        ],
        bump = config.bump,
        has_one = authority,
        has_one = collection
    )]
    pub config: Account<'info, StakingConfig>,

    #[account(
        init,
        payer = authority,
        space = 8 + OracleState::INIT_SPACE,
        seeds = [
            ORACLE_SEED,
            config.key().as_ref()
        ],
        bump
    )]
    pub oracle: Account<'info, OracleState>,

    /// CHECK: Fixed executable Core program.
    #[account(address = mpl_core::ID, executable)]
    pub core_program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handle_initialize_oracle(ctx: Context<InitializeOracle>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;

    let allowed = is_transfer_allowed(now)?;

    let oracle_key = ctx.accounts.oracle.key();

    let oracle = &mut ctx.accounts.oracle;

    // OracleValidation::V1.
    oracle.validation_version = 1;

    // ExternalValidationResult::Pass.
    oracle.create_result = 2;
    oracle.burn_result = 2;
    oracle.update_result = 2;

    // Pass during open hours, Rejected otherwise.
    oracle.transfer_result = if allowed { 2 } else { 1 };

    oracle.collection = ctx.accounts.collection.key();

    oracle.config = ctx.accounts.config.key();

    oracle.last_updated_at = now;

    oracle.last_rewarded_boundary = -1;

    oracle.bump = ctx.bumps.oracle;

    // Only allow the Oracle to reject transfers.
    let mut checks = ExternalCheckResultBits::new();

    checks.set_can_reject(true);

    let init_info = OracleInitInfo {
        base_address: oracle_key,

        init_plugin_authority: Some(PluginAuthority::Address {
            address: ctx.accounts.config.key(),
        }),

        lifecycle_checks: vec![(HookableLifecycleEvent::Transfer, checks.into())],

        base_address_config: None,

        // Skip the 8-byte Anchor discriminator.
        results_offset: Some(ValidationResultsOffset::Anchor),
    };

    let core_program = ctx.accounts.core_program.to_account_info();

    let collection = ctx.accounts.collection.to_account_info();

    let authority = ctx.accounts.authority.to_account_info();

    let system_program = ctx.accounts.system_program.to_account_info();

    AddCollectionExternalPluginAdapterV1CpiBuilder::new(&core_program)
        .collection(&collection)
        .payer(&authority)
        .authority(Some(&authority))
        .system_program(&system_program)
        .init_info(ExternalPluginAdapterInitInfo::Oracle(init_info))
        .invoke()?;

    msg!("Collection Oracle initialized");
    msg!("Oracle PDA: {}", oracle_key);
    msg!("Transfer allowed: {}", allowed);
    msg!("Transfer hours: 09:00-17:00 UTC");

    Ok(())
}
