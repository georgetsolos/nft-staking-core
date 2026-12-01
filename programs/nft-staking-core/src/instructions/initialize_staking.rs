use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token};

use mpl_core::{
    instructions::AddCollectionPluginV1CpiBuilder,
    types::{Attribute, Attributes, Plugin, PluginAuthority},
};

use crate::{constants::*, state::StakingConfig};

#[derive(Accounts)]
pub struct InitializeStaking<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    /// CHECK: Ownership is checked here and collection
    /// authority is validated by the Metaplex Core CPI.
    #[account(mut, owner = mpl_core::ID)]
    pub collection: UncheckedAccount<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + StakingConfig::INIT_SPACE,
        seeds = [
            CONFIG_SEED,
            collection.key().as_ref()
        ],
        bump
    )]
    pub config: Account<'info, StakingConfig>,

    #[account(
        init,
        payer = authority,
        seeds = [
            REWARD_MINT_SEED,
            config.key().as_ref()
        ],
        bump,
        mint::decimals = REWARD_DECIMALS,
        mint::authority = config
    )]
    pub reward_mint: Account<'info, Mint>,

    /// CHECK: Fixed executable Metaplex Core program.
    #[account(address = mpl_core::ID, executable)]
    pub core_program: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,

    pub system_program: Program<'info, System>,
}

pub fn handle_initialize_staking(ctx: Context<InitializeStaking>) -> Result<()> {
    let config_key = ctx.accounts.config.key();

    let config = &mut ctx.accounts.config;

    config.authority = ctx.accounts.authority.key();
    config.collection = ctx.accounts.collection.key();
    config.reward_mint = ctx.accounts.reward_mint.key();
    config.daily_reward = DAILY_REWARD;
    config.burn_bonus = BURN_BONUS;
    config.total_staked = 0;
    config.bump = ctx.bumps.config;

    let attributes = Attributes {
        attribute_list: vec![Attribute {
            key: TOTAL_STAKED_ATTRIBUTE.to_string(),
            value: "0".to_string(),
        }],
    };

    let core_program = ctx.accounts.core_program.to_account_info();

    let collection = ctx.accounts.collection.to_account_info();

    let authority = ctx.accounts.authority.to_account_info();

    let system_program = ctx.accounts.system_program.to_account_info();

    AddCollectionPluginV1CpiBuilder::new(&core_program)
        .collection(&collection)
        .payer(&authority)
        .authority(Some(&authority))
        .system_program(&system_program)
        .plugin(Plugin::Attributes(attributes))
        .init_authority(PluginAuthority::Address {
            address: config_key,
        })
        .invoke()?;

    msg!("NFT staking initialized");
    msg!("Collection: {}", config.collection);
    msg!("Reward mint: {}", config.reward_mint);
    msg!("Total staked: {}", config.total_staked);

    Ok(())
}
