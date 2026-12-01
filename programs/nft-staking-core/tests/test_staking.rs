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
    println!("NFT staking integration test completed");
}
