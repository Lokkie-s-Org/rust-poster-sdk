mod common;

use common::*;
use poster_api_sdk::{
    CreateButcheryParams, DeleteButcheryParams, GetButcheriesParams, GetButcheryParams,
    PosterError, UpdateButcheryParams,
};
use std::sync::Arc;

const BLOCKED_REASON: &str = "HTTP 200 flat error 512 'Pricing plan restriction' - the test account's tariff plan does not include this feature.";

fn assert_blocked(err: PosterError) {
    match err {
        PosterError::Blocked { reason } => assert_eq!(reason, BLOCKED_REASON),
        other => panic!("expected Blocked, got {other:?}"),
    }
}

async fn mock_client() -> (MockServer, poster_api_sdk::Client) {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    (mock, client)
}

#[tokio::test]
async fn get_butcheries_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .storage_get_butcheries(&GetButcheriesParams::default())
        .await
        .unwrap_err();
    assert_blocked(err);
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn get_butchery_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .storage_get_butchery(&GetButcheryParams { id: 1 })
        .await
        .unwrap_err();
    assert_blocked(err);
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn create_butchery_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let params = CreateButcheryParams {
        date: "2026-12-24".to_string(),
        comment: None,
        from_ingredients: Vec::new(),
        to_ingredients: Vec::new(),
    };
    let err = client.storage_create_butchery(&params).await.unwrap_err();
    assert_blocked(err);
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn update_butchery_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let params = UpdateButcheryParams {
        id: 1,
        date: "2026-12-24".to_string(),
        comment: None,
        from_ingredients: Vec::new(),
        to_ingredients: Vec::new(),
    };
    let err = client.storage_update_butchery(&params).await.unwrap_err();
    assert_blocked(err);
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn delete_butchery_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .storage_delete_butchery(&DeleteButcheryParams { id: 1 })
        .await
        .unwrap_err();
    assert_blocked(err);
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}
