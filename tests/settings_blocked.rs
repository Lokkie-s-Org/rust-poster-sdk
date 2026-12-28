mod common;
use common::*;
use poster_api_sdk::{ChangeSettingsParams, PosterError};
use std::sync::Arc;

#[tokio::test]
async fn blocked_change_settings_returns_blocked_and_makes_zero_requests() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    let err = client
        .settings_change_settings(&ChangeSettingsParams::default())
        .await
        .unwrap_err();
    match err {
        PosterError::Blocked { reason } => assert!(reason.contains("empty-body probe"), "{reason}"),
        other => panic!("expected Blocked, got {other:?}"),
    }
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}
