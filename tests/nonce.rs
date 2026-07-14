use nonce_tracker::{nonce_gaps, parse_record, AppError, TxRecord};

fn record(address: &str, nonce: u64) -> TxRecord {
    TxRecord { address: address.to_string(), nonce }
}

#[test]
fn parses_flat_json_object() {
    let parsed = parse_record(r#"{"address":"0xabc","nonce":7}"#, 1).unwrap();
    assert_eq!(parsed, record("0xabc", 7));
}

#[test]
fn rejects_missing_address() {
    let error = parse_record(r#"{"nonce":7}"#, 2).unwrap_err();
    match error {
        AppError::MissingField { line, field } => {
            assert_eq!(line, 2);
            assert_eq!(field, "address");
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn rejects_invalid_nonce() {
    let error = parse_record(r#"{"address":"0xabc","nonce":18446744073709551616}"#, 3).unwrap_err();
    match error {
        AppError::InvalidNonce { line, value } => {
            assert_eq!(line, 3);
            assert_eq!(value, "18446744073709551616");
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn reports_gap_between_sorted_nonces() {
    let records = vec![record("0xabc", 5), record("0xabc", 4), record("0xabc", 7)];
    let gaps = nonce_gaps(&records, "0xabc").unwrap();
    assert_eq!(gaps, vec![(6, 6)]);
}

#[test]
fn ignores_duplicate_nonces() {
    let records = vec![record("0xabc", 1), record("0xabc", 1), record("0xabc", 3)];
    let gaps = nonce_gaps(&records, "0xabc").unwrap();
    assert_eq!(gaps, vec![(2, 2)]);
}

#[test]
fn reports_missing_address() {
    let records = vec![record("0xdef", 1)];
    match nonce_gaps(&records, "0xabc") {
        Err(AppError::NoMatchingAddress(address)) => assert_eq!(address, "0xabc"),
        other => panic!("unexpected result: {other:?}"),
    }
}
