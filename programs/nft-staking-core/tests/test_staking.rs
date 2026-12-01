use anchor_lang::{
    prelude::Pubkey,
    solana_program::{account_info::AccountInfo, instruction::Instruction, system_program},
    AccountDeserialize, InstructionData, ToAccountMetas,
};

use litesvm::LiteSVM;

use mpl_core::{
    fetch_collection_plugin, fetch_plugin,
    instructions::{CreateCollectionV2Builder, CreateV2Builder},
    types::{Attributes, BurnDelegate, FreezeDelegate, PluginAuthority, PluginType},
};

use solana_keypair::Keypair;
use solana_message::{Message, VersionedMessage};
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;

use nft_staking_core::{
    constants::*,
    state::{StakeAccount, StakingConfig},
};

fn send_instruction(
    svm: &mut LiteSVM,
    payer: &Keypair,
    instruction: Instruction,
    extra_signers: &[&Keypair],
    description: &str,
) {
    let blockhash = svm.latest_blockhash();

    let message = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);

    let mut signers = vec![payer];
    signers.extend_from_slice(extra_signers);

    let transaction =
        VersionedTransaction::try_new(VersionedMessage::Legacy(message), &signers).unwrap();

    match svm.send_transaction(transaction) {
        Ok(_) => {
            println!("SUCCESS: {}", description);
        }
        Err(error) => {
            panic!("FAILED: {}: {:#?}", description, error);
        }
    }
}

#[test]
fn test_initialize_and_stake_nft() {
    let program_id = nft_staking_core::id();

    let mut svm = LiteSVM::new();

    let payer = Keypair::new();
    let collection = Keypair::new();
    let asset = Keypair::new();

    // Load the NFT staking program.
    let staking_bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/nft_staking_core.so"
    ));

    svm.add_program(program_id, staking_bytes).unwrap();

    // Load the real Metaplex Core program.
    let core_bytes = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/mpl_core.so"
    ));

    svm.add_program(mpl_core::ID, core_bytes).unwrap();

    svm.airdrop(&payer.pubkey(), 20_000_000_000).unwrap();

    let collection_key = collection.pubkey();
    let asset_key = asset.pubkey();
    let owner_key = payer.pubkey();

    // Derive the staking configuration PDA.
    let (config, _) =
        Pubkey::find_program_address(&[CONFIG_SEED, collection_key.as_ref()], &program_id);

    // Derive the reward mint PDA.
    let (reward_mint, _) =
        Pubkey::find_program_address(&[REWARD_MINT_SEED, config.as_ref()], &program_id);

    // Derive the individual NFT stake PDA.
    let (stake_account, _) = Pubkey::find_program_address(
        &[STAKE_SEED, config.as_ref(), asset_key.as_ref()],
        &program_id,
    );

    // STEP 1: Create a Metaplex Core collection.
    let create_collection = CreateCollectionV2Builder::new()
        .collection(collection_key)
        .update_authority(Some(owner_key))
        .payer(owner_key)
        .name("NFT Staking Collection".to_string())
        .uri("https://example.com/collection.json".to_string())
        .instruction();

    send_instruction(
        &mut svm,
        &payer,
        create_collection,
        &[&collection],
        "Create Core collection",
    );

    // STEP 2: Initialize staking.
    let initialize_staking = Instruction::new_with_bytes(
        program_id,
        &nft_staking_core::instruction::InitializeStaking {}.data(),
        nft_staking_core::accounts::InitializeStaking {
            authority: owner_key,
            collection: collection_key,
            config,
            reward_mint,
            core_program: mpl_core::ID,
            token_program: anchor_spl::token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    send_instruction(
        &mut svm,
        &payer,
        initialize_staking,
        &[],
        "Initialize NFT staking",
    );

    // Verify initial configuration.
    let config_data = svm.get_account(&config).unwrap();

    let config_state = StakingConfig::try_deserialize(&mut config_data.data.as_slice()).unwrap();

    assert_eq!(config_state.total_staked, 0);
    assert_eq!(config_state.collection, collection_key);
    assert_eq!(config_state.reward_mint, reward_mint);

    assert!(svm.get_account(&reward_mint).is_some());

    println!("Initial total_staked: 0");

    // STEP 3: Create a Core NFT.
    let create_asset = CreateV2Builder::new()
        .asset(asset_key)
        .collection(Some(collection_key))
        .authority(Some(owner_key))
        .payer(owner_key)
        .owner(Some(owner_key))
        .name("Staking NFT #001".to_string())
        .uri("https://example.com/nft.json".to_string())
        .instruction();

    send_instruction(&mut svm, &payer, create_asset, &[&asset], "Create Core NFT");

    // STEP 4: Stake the NFT.
    let stake_instruction = Instruction::new_with_bytes(
        program_id,
        &nft_staking_core::instruction::Stake {}.data(),
        nft_staking_core::accounts::Stake {
            owner: owner_key,
            asset: asset_key,
            collection: collection_key,
            config,
            stake_account,
            core_program: mpl_core::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    send_instruction(&mut svm, &payer, stake_instruction, &[], "Stake Core NFT");

    // STEP 5: Verify the stake PDA.
    let stake_data = svm.get_account(&stake_account).unwrap();

    let stake_state = StakeAccount::try_deserialize(&mut stake_data.data.as_slice()).unwrap();

    assert_eq!(stake_state.owner, owner_key);
    assert_eq!(stake_state.asset, asset_key);
    assert_eq!(stake_state.config, config);
    assert_eq!(stake_state.total_claimed, 0);

    println!("Stake account verified");

    // STEP 6: Verify the updated configuration.
    let config_data = svm.get_account(&config).unwrap();

    let config_state = StakingConfig::try_deserialize(&mut config_data.data.as_slice()).unwrap();

    assert_eq!(config_state.total_staked, 1);

    // STEP 7: Verify the actual NFT plugins.
    let mut asset_data = svm.get_account(&asset_key).unwrap();

    let asset_info = AccountInfo::new(
        &asset_key,
        false,
        false,
        &mut asset_data.lamports,
        &mut asset_data.data,
        &asset_data.owner,
        false,
    );

    let (freeze_authority, freeze_delegate, _) = fetch_plugin::<
        mpl_core::accounts::BaseAssetV1,
        FreezeDelegate,
    >(&asset_info, PluginType::FreezeDelegate)
    .unwrap();

    assert!(freeze_delegate.frozen);

    assert_eq!(
        freeze_authority,
        PluginAuthority::Address { address: config }
    );

    let (burn_authority, _, _) = fetch_plugin::<mpl_core::accounts::BaseAssetV1, BurnDelegate>(
        &asset_info,
        PluginType::BurnDelegate,
    )
    .unwrap();

    assert_eq!(burn_authority, PluginAuthority::Address { address: config });

    println!("FreezeDelegate verified");
    println!("BurnDelegate verified");

    // STEP 8: Verify collection Attributes.
    let mut collection_data = svm.get_account(&collection_key).unwrap();

    let collection_info = AccountInfo::new(
        &collection_key,
        false,
        false,
        &mut collection_data.lamports,
        &mut collection_data.data,
        &collection_data.owner,
        false,
    );

    let (_, attributes, _) =
        fetch_collection_plugin::<Attributes>(&collection_info, PluginType::Attributes).unwrap();

    let total_staked = attributes
        .attribute_list
        .iter()
        .find(|attribute| attribute.key == TOTAL_STAKED_ATTRIBUTE)
        .unwrap();

    assert_eq!(total_staked.value, "1");

    println!("Collection total_staked: 1");

    // Advance the simulated clock by one day.
    let mut clock = svm.get_sysvar::<anchor_lang::prelude::Clock>();

    clock.unix_timestamp = stake_state.last_claimed_at + 86_400;

    svm.set_sysvar(&clock);

    let reward_ata =
        anchor_spl::associated_token::get_associated_token_address(&owner_key, &reward_mint);

    let claim_instruction = Instruction::new_with_bytes(
        program_id,
        &nft_staking_core::instruction::ClaimRewards {}.data(),
        nft_staking_core::accounts::ClaimRewards {
            owner: owner_key,
            asset: asset_key,
            collection: collection_key,
            config,
            stake_account,
            reward_mint,
            reward_ata,
            token_program: anchor_spl::token::ID,
            associated_token_program: anchor_spl::associated_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    send_instruction(
        &mut svm,
        &payer,
        claim_instruction,
        &[],
        "Claim rewards without unstaking",
    );

    // Verify the user's SPL reward balance.
    let reward_data = svm.get_account(&reward_ata).unwrap();

    let reward_state =
        anchor_spl::token::TokenAccount::try_deserialize(&mut reward_data.data.as_slice()).unwrap();

    assert_eq!(reward_state.amount, DAILY_REWARD);

    println!("Reward balance verified: 10 tokens");

    // Verify that the staking account remains active.
    let updated_stake = svm.get_account(&stake_account).unwrap();

    let updated_state = StakeAccount::try_deserialize(&mut updated_stake.data.as_slice()).unwrap();

    assert_eq!(updated_state.total_claimed, DAILY_REWARD);

    assert_eq!(updated_state.last_claimed_at, clock.unix_timestamp);

    // Verify that the NFT is still frozen.
    let mut updated_asset = svm.get_account(&asset_key).unwrap();

    let updated_asset_info = AccountInfo::new(
        &asset_key,
        false,
        false,
        &mut updated_asset.lamports,
        &mut updated_asset.data,
        &updated_asset.owner,
        false,
    );

    let (_, freeze, _) = fetch_plugin::<mpl_core::accounts::BaseAssetV1, FreezeDelegate>(
        &updated_asset_info,
        PluginType::FreezeDelegate,
    )
    .unwrap();

    assert!(freeze.frozen);

    let updated_config = svm.get_account(&config).unwrap();

    let updated_config_state =
        StakingConfig::try_deserialize(&mut updated_config.data.as_slice()).unwrap();

    assert_eq!(updated_config_state.total_staked, 1);

    println!("NFT remains frozen after claiming");
    println!("Collection total_staked remains 1");

    // STEP 9: Advance time by another day.
    clock.unix_timestamp += 86_400;
    svm.set_sysvar(&clock);

    // Unstake the NFT and receive pending rewards.
    let unstake_instruction = Instruction::new_with_bytes(
        program_id,
        &nft_staking_core::instruction::Unstake {}.data(),
        nft_staking_core::accounts::Unstake {
            owner: owner_key,
            asset: asset_key,
            collection: collection_key,
            config,
            stake_account,
            reward_mint,
            reward_ata,
            core_program: mpl_core::ID,
            token_program: anchor_spl::token::ID,
            associated_token_program: anchor_spl::associated_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    send_instruction(
        &mut svm,
        &payer,
        unstake_instruction,
        &[],
        "Unstake Core NFT",
    );

    // Verify that the stake PDA is closed.
    assert!(svm
        .get_account(&stake_account)
        .map_or(true, |account| account.lamports == 0));

    println!("Stake account closed");

    // Verify the NFT still exists.
    let mut unstaked_asset = svm.get_account(&asset_key).unwrap();

    let unstaked_asset_info = AccountInfo::new(
        &asset_key,
        false,
        false,
        &mut unstaked_asset.lamports,
        &mut unstaked_asset.data,
        &unstaked_asset.owner,
        false,
    );

    let asset_state = mpl_core::accounts::BaseAssetV1::try_from(&unstaked_asset_info).unwrap();

    assert_eq!(asset_state.owner, owner_key);

    // Verify that both staking plugins were removed.
    assert!(
        fetch_plugin::<mpl_core::accounts::BaseAssetV1, FreezeDelegate>(
            &unstaked_asset_info,
            PluginType::FreezeDelegate,
        )
        .is_err()
    );

    assert!(
        fetch_plugin::<mpl_core::accounts::BaseAssetV1, BurnDelegate>(
            &unstaked_asset_info,
            PluginType::BurnDelegate,
        )
        .is_err()
    );

    println!("NFT ownership preserved");
    println!("Staking delegates removed");

    // Verify the reward balance is now 20 tokens.
    let reward_data = svm.get_account(&reward_ata).unwrap();

    let reward_state =
        anchor_spl::token::TokenAccount::try_deserialize(&mut reward_data.data.as_slice()).unwrap();

    assert_eq!(reward_state.amount, 2 * DAILY_REWARD);

    println!("Reward balance verified: 20 tokens");

    // Helper: verify both staking counters.
    let verify_total = |svm: &LiteSVM, expected: u64| {
        let config_data = svm.get_account(&config).unwrap();

        let config_state =
            StakingConfig::try_deserialize(&mut config_data.data.as_slice()).unwrap();

        assert_eq!(config_state.total_staked, expected);

        let mut collection_data = svm.get_account(&collection_key).unwrap();

        let collection_info = AccountInfo::new(
            &collection_key,
            false,
            false,
            &mut collection_data.lamports,
            &mut collection_data.data,
            &collection_data.owner,
            false,
        );

        let (_, attributes, _) =
            fetch_collection_plugin::<Attributes>(&collection_info, PluginType::Attributes)
                .unwrap();

        let total = attributes
            .attribute_list
            .iter()
            .find(|attribute| attribute.key == TOTAL_STAKED_ATTRIBUTE)
            .unwrap();

        assert_eq!(total.value, expected.to_string());

        println!("Collection total_staked: {}", expected);
    };

    verify_total(&svm, 0);

    // STEP 10: Restake the same NFT.
    // Refresh the blockhash to avoid duplicate transactions.
    svm.expire_blockhash();

    let restake_instruction = Instruction::new_with_bytes(
        program_id,
        &nft_staking_core::instruction::Stake {}.data(),
        nft_staking_core::accounts::Stake {
            owner: owner_key,
            asset: asset_key,
            collection: collection_key,
            config,
            stake_account,
            core_program: mpl_core::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    send_instruction(
        &mut svm,
        &payer,
        restake_instruction,
        &[],
        "Restake Core NFT",
    );

    verify_total(&svm, 1);

    // Verify a fresh staking account was created.
    let restaked_data = svm.get_account(&stake_account).unwrap();

    let restaked_state = StakeAccount::try_deserialize(&mut restaked_data.data.as_slice()).unwrap();

    assert_eq!(restaked_state.total_claimed, 0);

    // STEP 11: Advance time by another day.
    clock.unix_timestamp = restaked_state.last_claimed_at + 86_400;

    svm.set_sysvar(&clock);

    // Burn the staked NFT.
    let burn_instruction = Instruction::new_with_bytes(
        program_id,
        &nft_staking_core::instruction::BurnStakedNft {}.data(),
        nft_staking_core::accounts::BurnStakedNft {
            owner: owner_key,
            asset: asset_key,
            collection: collection_key,
            config,
            stake_account,
            reward_mint,
            reward_ata,
            core_program: mpl_core::ID,
            token_program: anchor_spl::token::ID,
            associated_token_program: anchor_spl::associated_token::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    send_instruction(
        &mut svm,
        &payer,
        burn_instruction.clone(),
        &[],
        "Burn staked Core NFT",
    );

    // Verify the stake account is closed.
    assert!(svm
        .get_account(&stake_account)
        .map_or(true, |account| account.lamports == 0));

    // Verify the NFT no longer exists as a valid Core asset.
    if let Some(burned_asset) = svm.get_account(&asset_key) {
        if burned_asset.lamports > 0 {
            let is_live_asset = mpl_core::accounts::BaseAssetV1::from_bytes(&burned_asset.data)
                .map(|asset| asset.key == mpl_core::types::Key::AssetV1)
                .unwrap_or(false);

            assert!(!is_live_asset);
        }
    }

    println!("NFT permanently burned");
    println!("Stake account closed after burning");

    // Verify the final reward balance.
    let reward_data = svm.get_account(&reward_ata).unwrap();

    let reward_state =
        anchor_spl::token::TokenAccount::try_deserialize(&mut reward_data.data.as_slice()).unwrap();

    let expected_reward = 3 * DAILY_REWARD + BURN_BONUS;

    assert_eq!(reward_state.amount, expected_reward);

    println!("Final reward balance: 1030 tokens");

    verify_total(&svm, 0);

    // STEP 12: Reject a second burn attempt.
    svm.expire_blockhash();

    let message = Message::new_with_blockhash(
        &[burn_instruction],
        Some(&payer.pubkey()),
        &svm.latest_blockhash(),
    );

    let transaction =
        VersionedTransaction::try_new(VersionedMessage::Legacy(message), &[&payer]).unwrap();

    assert!(svm.send_transaction(transaction).is_err());

    // Verify that the failed burn minted no additional rewards.
    let reward_data = svm.get_account(&reward_ata).unwrap();

    let reward_state =
        anchor_spl::token::TokenAccount::try_deserialize(&mut reward_data.data.as_slice()).unwrap();

    assert_eq!(reward_state.amount, expected_reward);

    verify_total(&svm, 0);

    println!("Duplicate burn correctly rejected");
    println!("ALL MANDATORY STAKING SCENARIOS PASSED");

    println!("NFT staking integration test completed");
}
