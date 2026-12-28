mod common;

use common::*;
use poster_api_sdk::{
    CreateLegalEntityParams, GetLegalEntitiesParams, GetLegalEntitySpotTaxesParams, PosterError,
    UpdateLegalEntityParams, UpdateLegalEntitySpotTaxesParams,
};
use std::sync::Arc;

fn assert_blocked(err: PosterError, reason: &str) {
    match err {
        PosterError::Blocked { reason: actual } => assert_eq!(actual, reason),
        other => panic!("expected Blocked, got {other:?}"),
    }
}

async fn mock_client() -> (MockServer, poster_api_sdk::Client) {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    (mock, client)
}

#[tokio::test]
async fn get_legal_entities_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .legal_get_legal_entities(&GetLegalEntitiesParams::default())
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Test token lacks legal_entities permission (nested error code 20 pre-empts validation); response and pagination shape are docs-only.",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn create_legal_entity_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .legal_create_legal_entity(&CreateLegalEntityParams {
            code: "4455667788".to_string(),
            name: "TOV New company".to_string(),
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Test token lacks rights (nested error code 20 pre-empts all validation), and no deleteLegalEntity exists, so a created entity would be an unavoidable leftover.",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn update_legal_entity_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .legal_update_legal_entity(&UpdateLegalEntityParams {
            code: "3074320258".to_string(),
            name: "TOV New name".to_string(),
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Test token lacks rights (nested error code 20 pre-empts not-found/validation handling).",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn get_legal_entity_spot_taxes_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .legal_get_legal_entity_spot_taxes(&GetLegalEntitySpotTaxesParams {
            code: "3074320258".to_string(),
            spot_id: 1,
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Test token lacks rights (nested error code 20 pre-empts the documented 404 handling).",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn update_legal_entity_spot_taxes_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .legal_update_legal_entity_spot_taxes(&UpdateLegalEntitySpotTaxesParams {
            code: "3074320258".to_string(),
            spot_id: 1,
            taxes: vec![1, 5],
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Test token lacks rights (nested error code 20 pre-empts validation, including the 409 conflict case).",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}
