use nft_staking_core::{
    constants::*,
    oracle_state::{eligible_crank_boundary, is_transfer_allowed, seconds_since_midnight},
};

#[test]
fn test_transfer_before_opening() {
    assert!(!is_transfer_allowed(ORACLE_OPEN_TIME as i64 - 1).unwrap());
}

#[test]
fn test_transfer_at_opening() {
    assert!(is_transfer_allowed(ORACLE_OPEN_TIME as i64).unwrap());
}

#[test]
fn test_transfer_at_midday() {
    assert!(is_transfer_allowed(12 * 3600).unwrap());
}

#[test]
fn test_transfer_before_closing() {
    assert!(is_transfer_allowed(ORACLE_CLOSE_TIME as i64 - 1).unwrap());
}

#[test]
fn test_transfer_at_closing() {
    assert!(!is_transfer_allowed(ORACLE_CLOSE_TIME as i64).unwrap());
}

#[test]
fn test_transfer_at_midnight() {
    assert!(!is_transfer_allowed(0).unwrap());
}

#[test]
fn test_next_day_transfer() {
    let timestamp = SECONDS_PER_DAY as i64 + 12 * 3600;

    assert!(is_transfer_allowed(timestamp).unwrap());
}

#[test]
fn test_invalid_oracle_timestamp() {
    assert!(is_transfer_allowed(-1).is_err());
}

#[test]
fn test_seconds_since_midnight() {
    let timestamp = SECONDS_PER_DAY as i64 + 3600;

    assert_eq!(seconds_since_midnight(timestamp).unwrap(), 3600);
}

#[test]
fn test_opening_crank_reward_window() {
    let opening = ORACLE_OPEN_TIME as i64;

    assert_eq!(eligible_crank_boundary(opening).unwrap(), Some(opening));

    assert_eq!(
        eligible_crank_boundary(opening + 299).unwrap(),
        Some(opening)
    );

    assert_eq!(eligible_crank_boundary(opening + 300).unwrap(), None);
}

#[test]
fn test_closing_crank_reward_window() {
    let closing = ORACLE_CLOSE_TIME as i64;

    assert_eq!(eligible_crank_boundary(closing).unwrap(), Some(closing));

    assert_eq!(
        eligible_crank_boundary(closing + 299).unwrap(),
        Some(closing)
    );

    assert_eq!(eligible_crank_boundary(closing + 300).unwrap(), None);
}

#[test]
fn test_crank_outside_reward_window() {
    assert_eq!(eligible_crank_boundary(12 * 3600).unwrap(), None);
}

#[test]
fn test_next_day_crank_boundary() {
    let opening = SECONDS_PER_DAY as i64 + ORACLE_OPEN_TIME as i64;

    assert_eq!(
        eligible_crank_boundary(opening + 60).unwrap(),
        Some(opening)
    );
}
