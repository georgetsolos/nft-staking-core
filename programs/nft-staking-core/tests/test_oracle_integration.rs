use anchor_lang::{
    prelude::{Clock, Pubkey},
    solana_program::{instruction::Instruction, system_program},
    AccountDeserialize, InstructionData, ToAccountMetas,
};

use litesvm::LiteSVM;

use mpl_core::instructions::CreateCollectionV2Builder;

use solana_keypair::Keypair;
use solana_message::{Message, VersionedMessage};
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;

use nft_staking_core::{constants::*, oracle_state::OracleState};

fn send_instruction(
    svm: &mut LiteSVM,
    payer: &Keypair,
    instruction: Instruction,
    extra_signers: &[&Keypair],
    description: &str,
) {
    svm.expire_blockhash();

    let message = Message::new_with_blockhash(
        &[instruction],
        Some(&payer.pubkey()),
        &svm.latest_blockhash(),
    );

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
fn test_oracle_initialization_and_crank() {
    let program_id = nft_staking_core::id();

    let mut svm = LiteSVM::new();

    let payer = Keypair::new();
    let collection = Keypair::new();
    let caller = Keypair::new();

    let staking_bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/nft_staking_core.so"
    ));

    let core_bytes = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/mpl_core.so"
    ));

    svm.add_program(program_id, staking_bytes).unwrap();

    svm.add_program(mpl_core::ID, core_bytes).unwrap();

    svm.airdrop(&payer.pubkey(), 20_000_000_000).unwrap();

    svm.airdrop(&caller.pubkey(), 1_000_000_000).unwrap();

    let owner_key = payer.pubkey();
    let collection_key = collection.pubkey();

    let (config, _) =
        Pubkey::find_program_address(&[CONFIG_SEED, collection_key.as_ref()], &program_id);

    let (reward_mint, _) =
        Pubkey::find_program_address(&[REWARD_MINT_SEED, config.as_ref()], &program_id);

    let (oracle, _) = Pubkey::find_program_address(&[ORACLE_SEED, config.as_ref()], &program_id);

    let (vault, _) = Pubkey::find_program_address(&[VAULT_SEED, config.as_ref()], &program_id);

    // Start at 08:00 UTC.
    let mut clock = svm.get_sysvar::<Clock>();

    clock.unix_timestamp = 8 * 3600;

    svm.set_sysvar(&clock);

    let create_collection = CreateCollectionV2Builder::new()
        .collection(collection_key)
        .update_authority(Some(owner_key))
        .payer(owner_key)
        .name("Oracle NFT Collection".to_string())
        .uri("https://example.com/collection.json".to_string())
        .instruction();

    send_instruction(
        &mut svm,
        &payer,
        create_collection,
        &[&collection],
        "Create Oracle collection",
    );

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
        "Initialize staking configuration",
    );

    let initialize_oracle = Instruction::new_with_bytes(
        program_id,
        &nft_staking_core::instruction::InitializeOracle {}.data(),
        nft_staking_core::accounts::InitializeOracle {
            authority: owner_key,
            collection: collection_key,
            config,
            oracle,
            core_program: mpl_core::ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    send_instruction(
        &mut svm,
        &payer,
        initialize_oracle,
        &[],
        "Initialize collection Oracle",
    );

    let oracle_data = svm.get_account(&oracle).unwrap();

    let oracle_state = OracleState::try_deserialize(&mut oracle_data.data.as_slice()).unwrap();

    assert_eq!(oracle_state.transfer_result, 1);

    assert_eq!(oracle_state.collection, collection_key);

    assert_eq!(&oracle_data.data[8..13], &[1, 2, 1, 2, 2]);

    println!("Oracle initialized at 08:00 UTC");
    println!("Transfer validation: Rejected");
    println!("Oracle validation bytes verified");

    // Fund the reward vault with 0.1 SOL.
    let funding_amount = 100_000_000;

    let fund_vault = Instruction::new_with_bytes(
        program_id,
        &nft_staking_core::instruction::FundVault {
            amount: funding_amount,
        }
        .data(),
        nft_staking_core::accounts::FundVault {
            funder: owner_key,
            config,
            vault,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    send_instruction(
        &mut svm,
        &payer,
        fund_vault,
        &[],
        "Fund Oracle reward vault",
    );

    assert_eq!(svm.get_account(&vault).unwrap().lamports, funding_amount);

    // Construct a permissionless crank.
    let update_oracle = Instruction::new_with_bytes(
        program_id,
        &nft_staking_core::instruction::UpdateOracle {}.data(),
        nft_staking_core::accounts::UpdateOracle {
            caller: caller.pubkey(),
            config,
            oracle,
            vault,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    // Advance to 09:00 UTC.
    clock.unix_timestamp = ORACLE_OPEN_TIME as i64;

    svm.set_sysvar(&clock);

    send_instruction(
        &mut svm,
        &payer,
        update_oracle.clone(),
        &[&caller],
        "Permissionless opening crank",
    );

    let data = svm.get_account(&oracle).unwrap();

    let state = OracleState::try_deserialize(&mut data.data.as_slice()).unwrap();

    assert_eq!(state.transfer_result, 2);

    assert_eq!(state.last_rewarded_boundary, ORACLE_OPEN_TIME as i64);

    assert_eq!(&data.data[8..13], &[1, 2, 2, 2, 2]);

    let expected_balance = funding_amount - CRANK_REWARD;

    assert_eq!(svm.get_account(&vault).unwrap().lamports, expected_balance);

    assert_eq!(
        svm.get_account(&caller.pubkey()).unwrap().lamports,
        1_000_000_000 + CRANK_REWARD
    );

    println!("Opening crank reward verified");

    // Repeat the same boundary.
    send_instruction(
        &mut svm,
        &payer,
        update_oracle.clone(),
        &[&caller],
        "Repeated opening crank",
    );

    assert_eq!(svm.get_account(&vault).unwrap().lamports, expected_balance);

    println!("Duplicate crank payment prevented");

    // Advance to 17:00 UTC.
    clock.unix_timestamp = ORACLE_CLOSE_TIME as i64;

    svm.set_sysvar(&clock);

    send_instruction(
        &mut svm,
        &payer,
        update_oracle,
        &[&caller],
        "Permissionless closing crank",
    );

    let data = svm.get_account(&oracle).unwrap();

    let state = OracleState::try_deserialize(&mut data.data.as_slice()).unwrap();

    assert_eq!(state.transfer_result, 1);

    assert_eq!(state.last_rewarded_boundary, ORACLE_CLOSE_TIME as i64);

    assert_eq!(
        svm.get_account(&vault).unwrap().lamports,
        funding_amount - 2 * CRANK_REWARD
    );

    assert_eq!(
        svm.get_account(&caller.pubkey()).unwrap().lamports,
        1_000_000_000 + 2 * CRANK_REWARD
    );

    println!("Closing crank reward verified");
    println!("Final vault balance: 0.098 SOL");
    println!("ORACLE INITIALIZATION AND CRANK TEST PASSED");
}
