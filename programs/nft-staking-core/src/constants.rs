pub const COUNTER_SEED: &[u8] = b"counter";

pub const CONFIG_SEED: &[u8] = b"staking_config";
pub const STAKE_SEED: &[u8] = b"stake";
pub const REWARD_MINT_SEED: &[u8] = b"reward_mint";
pub const ORACLE_SEED: &[u8] = b"oracle";
pub const VAULT_SEED: &[u8] = b"vault";

pub const REWARD_DECIMALS: u8 = 9;
pub const TOKEN_UNIT: u64 = 1_000_000_000;

pub const SECONDS_PER_DAY: u64 = 86_400;

pub const DAILY_REWARD: u64 = 10 * TOKEN_UNIT;
pub const BURN_BONUS: u64 = 1_000 * TOKEN_UNIT;

pub const TOTAL_STAKED_ATTRIBUTE: &str = "total_staked";

pub const ORACLE_OPEN_TIME: u64 = 9 * 3600;
pub const ORACLE_CLOSE_TIME: u64 = 17 * 3600;

pub const CRANK_REWARD: u64 = 1_000_000;
pub const CRANK_WINDOW: u64 = 300;

// Temporary Counter program compatibility.
pub const MAX_COUNT: u64 = 100;
pub const HELLO_WORLD_LAMPORTS: u64 = 1_000_000;
