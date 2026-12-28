mod common;

use common::*;
use poster_api_sdk::{
    AddClientsAccumulationsParams, AddEWalletPaymentParams, AddEWalletTransactionParams,
    FeedbacksParams, PosterError, SendSmsParams,
};
use std::sync::Arc;

async fn mock_client() -> (MockServer, poster_api_sdk::Client) {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    (mock, client)
}

fn assert_blocked_reason(err: PosterError, reason: &str) {
    match err {
        PosterError::Blocked { reason: actual } => assert_eq!(actual, reason),
        other => panic!("expected Blocked, got {other:?}"),
    }
}

#[tokio::test]
async fn add_clients_accumulations_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .clients_add_clients_accumulations(&AddClientsAccumulationsParams::default())
        .await
        .unwrap_err();
    assert_blocked_reason(
        err,
        "Success requires a real accumulation/promotion/client linkage; fabricating ids for a pre-existing client is prohibited and no synthetic accumulation exists.",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn add_ewallet_payment_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .clients_add_ewallet_payment(&AddEWalletPaymentParams {
            client_id: Some(5),
            amount: Some(1),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert_blocked_reason(
        err,
        "E-wallet appears disabled at account level: JSON, query-param and form POSTs all returned error 32 'client_id is undefined' even for a synthetic client in a use_ewallet=1 group.",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn add_ewallet_transaction_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .clients_add_ewallet_transaction(&AddEWalletTransactionParams {
            client_id: Some(5),
            amount: Some(1),
        })
        .await
        .unwrap_err();
    assert_blocked_reason(
        err,
        "E-wallet appears disabled at account level: JSON, query-param and form POSTs all returned error 32 'client_id is undefined' even for a synthetic client in a use_ewallet=1 group.",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn send_sms_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .clients_send_sms(&SendSmsParams {
            phone: Some("380000000000".into()),
            message: Some("probe".into()),
        })
        .await
        .unwrap_err();
    assert_blocked_reason(
        err,
        "Safety rule: the method was never called because it would send a real (paid) SMS.",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn feedbacks_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .clients_feedbacks(&FeedbacksParams {
            transaction_id: Some(1),
            rating: Some(5),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert_blocked_reason(
        err,
        "Success requires a real transaction_id; no safely removable synthetic feedback path was available (empty-body probe returned error 34 'rating is empty').",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}
