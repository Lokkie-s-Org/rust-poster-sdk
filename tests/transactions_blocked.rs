mod common;
use common::*;
use poster_api_sdk::{
    ChangeFiscalStatusParams, ChangeFiscalStatusProductInput, PosterError, RawNumber,
};
use std::sync::Arc;

const BLOCKED_REASON: &str = "Test-account products are non-fiscal (live error 55 'Product is not fiscal') and creating a fiscal product was out of the permitted synthetic scope; the success shape is docs-only.";

#[tokio::test]
async fn change_fiscal_status_returns_blocked_and_makes_zero_requests() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    let params = ChangeFiscalStatusParams {
        transaction_id: 5,
        fiscal_return: None,
        time: None,
        products: vec![ChangeFiscalStatusProductInput {
            product_id: 1,
            promotion_id: Some(0),
            modification_id: Some(0),
            count: RawNumber::Integer(1),
        }],
    };
    let err = client
        .transactions_change_fiscal_status(&params)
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
