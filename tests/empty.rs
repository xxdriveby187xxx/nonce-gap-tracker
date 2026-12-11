use nonce_tracker::{nonce_gaps, AppError, TxRecord};

#[test]
fn empty_log_reports_missing_address() {
    let records: Vec<TxRecord> = Vec::new();
    match nonce_gaps(&records, "0xabc") {
        Err(AppError::NoMatchingAddress(address)) => assert_eq!(address, "0xabc"),
        other => panic!("unexpected result: {other:?}"),
    }
}
