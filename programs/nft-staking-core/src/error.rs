use anchor_lang::prelude::*;

#[error_code]
pub enum StakingError {
    #[msg("Unauthorized operation")]
    Unauthorized,

    #[msg("Invalid NFT owner")]
    InvalidOwner,

    #[msg("Invalid NFT collection")]
    InvalidCollection,

    #[msg("NFT is already staked")]
    AlreadyStaked,

    #[msg("NFT is not staked")]
    NotStaked,

    #[msg("No rewards available")]
    NoRewards,

    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,

    #[msg("Invalid timestamp")]
    InvalidTimestamp,

    #[msg("Invalid reward mint")]
    InvalidRewardMint,

    #[msg("Invalid Metaplex Core program")]
    InvalidCoreProgram,

    #[msg("Invalid collection staking statistics")]
    InvalidCollectionStats,

    #[msg("NFT transfer is outside permitted hours")]
    TransferNotAllowed,

    #[msg("Oracle state has already been updated")]
    OracleAlreadyUpdated,

    #[msg("Insufficient vault balance")]
    InsufficientVaultBalance,

    #[msg("Invalid plugin authority")]
    InvalidPluginAuthority,
}

// Temporary Counter program compatibility.
#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized operation")]
    Unauthorized,

    #[msg("Counter overflow")]
    CounterOverflow,
}
