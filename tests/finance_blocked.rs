mod common;
use common::*;
use poster_api_sdk::{PosterError, UpdateCashShiftTransactionParams};
use std::sync::Arc;

const BLOCKED_REASON: &str = "Real synthetic-shift transactions returned nested error 52 'The time should be in cash shift period' for both time = creation time and creation + 1 minute; update behaviour is unresolved.";

#[tokio::test]
async fn update_cash_shift_transaction_returns_blocked_and_makes_zero_requests() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    let params = UpdateCashShiftTransactionParams {
        cash_shift_transaction_id: 11,
        type_id: Some(2),
        category_id: 9,
        user_id: Some(7),
        amount: Some(poster_api_sdk::RawNumber::Integer(1)),
        time: Some("2026-12-24 10:01".into()),
        is_fiscal: None,
        comment: None,
    };
    let err = client
        .finance_update_cash_shift_transaction(&params)
        .await
        .unwrap_err();
    match err {
        PosterError::Blocked { reason } => assert_eq!(reason, BLOCKED_REASON),
        other => panic!("expected Blocked, got {other:?}"),
    }
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}
