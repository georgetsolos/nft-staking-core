# NFT Staking Core

A Solana NFT staking program built with Rust,
Anchor, Metaplex Core and SPL Token.

The project implements NFT staking, reward
distribution, burn-to-earn mechanics, collection
statistics and an optional time-based Oracle.

## Project Status

- Mandatory assignment: Implemented
- Optional Oracle challenge: Implemented
- Automated tests: 23 passed, 0 failed
- Testing environment: LiteSVM

## Mandatory Features

### 1. Claim Rewards Without Unstaking

Users can claim accumulated SPL token rewards
without unstaking their NFTs.

The NFT remains frozen through the Metaplex
Core FreezeDelegate plugin.

### 2. Burn-to-Earn

Users can permanently burn their staked NFTs
using the BurnDelegate plugin.

The program distributes accumulated rewards
plus a one-time burn bonus.

The stake account is closed after burning.

### 3. Collection-Level Staking Statistics

The collection Attributes plugin stores the
total_staked attribute.

The counter increases when an NFT is staked
and decreases when an NFT is unstaked or burned.

Claiming rewards does not change the counter.

## Optional Oracle Challenge

The collection uses an external Metaplex
Core Oracle plugin to restrict NFT transfers.

Transfer policy:

- Opening time: 09:00 UTC
- Closing time: 17:00 UTC
- Transfers are permitted during opening hours
  when the Oracle is synchronized.
- Transfers outside opening hours are rejected
  by the program's transfer instruction.

The Oracle can be updated by any caller.

Eligible callers receive a SOL reward from
the Oracle reward vault.

Duplicate payments for the same boundary
are prevented.

Oracle updates remain possible when the vault
has insufficient funds to pay rewards.

## Reward Configuration

| Parameter | Value |
|---|---|
| Daily staking reward | 10 tokens |
| Burn bonus | 1000 tokens |
| Reward token decimals | 9 |
| Oracle opening time | 09:00 UTC |
| Oracle closing time | 17:00 UTC |
| Crank reward | 0.001 SOL |
| Crank reward window | 5 minutes |

These values are educational demonstration
parameters, not production tokenomics.

## Technology Stack

- Solana
- Rust
- Anchor
- Metaplex Core
- SPL Token
- LiteSVM
- Program Derived Addresses (PDAs)
- Cross Program Invocations (CPIs)

## Program Instructions

| Instruction | Description |
|---|---|
| initialize_staking | Initialize staking configuration |
| stake | Stake and freeze a Core NFT |
| claim_rewards | Claim rewards without unstaking |
| unstake | Release an NFT and distribute pending rewards |
| burn_staked_nft | Burn an NFT and distribute bonus rewards |
| initialize_oracle | Configure the collection Oracle |
| update_oracle | Refresh the Oracle validation state |
| transfer_nft | Transfer an NFT subject to the time policy |

## Architecture

```mermaid
flowchart TD
    U[User] --> P[Anchor Staking Program]
    P --> C[Staking Configuration PDA]
    P --> S[Stake Account PDA]
    P --> M[Reward Mint PDA]
    P --> MC[Metaplex Core Program]
    M --> ATA[User Reward Token Account]
    MC --> NFT[Core NFT]
    NFT --> F[FreezeDelegate]
    NFT --> B[BurnDelegate]
    MC --> COL[Core Collection]
    COL --> A[Attributes: total_staked]
    COL --> O[Oracle Plugin]
    P --> OS[Oracle State PDA]
    OS --> O
    P --> V[SOL Reward Vault PDA]
    V --> CR[Permissionless Crank Caller]
```

## Installation

Required tools:

- Rust and Cargo
- Solana CLI
- Anchor CLI
- Solana SBF build tools

Development environment:

- Anchor CLI 1.2.1
- Solana CLI 4.1.2
- Metaplex Core SDK 0.12.1
- LiteSVM 0.10.0

## Build

```bash
chmod +x scripts/build.sh
./scripts/build.sh
```

The build script targets SBF v2 for compatibility
with the LiteSVM testing environment.

## Run Tests

```bash
./scripts/build.sh
cargo test -- --nocapture
```

The Metaplex Core binary fixture is located at:

```text
tests/fixtures/mpl_core.so
```

It allows the integration tests to execute
actual Metaplex Core instructions locally.

No funded Devnet wallet is required for testing.

## Test Results

| Test suite | Passed | Failed |
|---|---:|---:|
| Metaplex Core loading | 1 | 0 |
| Initialization | 1 | 0 |
| Reward calculations | 6 | 0 |
| Oracle time policy | 13 | 0 |
| Staking integration | 1 | 0 |
| Oracle integration | 1 | 0 |
| Total | 23 | 0 |

The complete test output is available in
final-test-results.txt.

## Security Checks

The integration tests verify:

- NFT ownership validation
- Frozen NFT transfer rejection
- Reward claims without unstaking
- Duplicate burn rejection
- Collection counter consistency
- Oracle transfer rejection
- Unauthorized previous-owner rejection
- Duplicate crank reward prevention
- Stale Oracle protection in transfer_nft
- Oracle updates with insufficient vault funds
- Vault rent reserve preservation

## Known Limitations

The transfer_nft instruction checks the actual
on-chain clock and stored Oracle validation state.

Direct Metaplex Core transfers depend on the
stored Oracle result. If the Oracle is not updated
at closing time, direct transfers may remain
possible until the next successful update.

The Oracle therefore requires reliable cranking.

The collection administrator is trusted.
The demonstration reward parameters are not
designed to prevent economic abuse from unlimited
NFT issuance.

This project is educational, locally tested
and has not undergone an independent security audit.

It is not intended for production use.

## Author

George Tsolos

Solana Development Cohort
NFT Staking Core Assignment
