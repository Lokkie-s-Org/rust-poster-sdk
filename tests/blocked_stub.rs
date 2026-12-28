mod common;
use common::*;
use poster_api_sdk::{CreateEmployeeParams, PosterError};
use std::sync::Arc;

#[tokio::test]
async fn blocked_stub_returns_blocked_and_makes_zero_requests() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    let params = CreateEmployeeParams {
        name: "John Doe".to_string(),
        user_type: 2,
        pos_pass: None,
        login: None,
        pass: None,
    };
    let err = client.access_create_employee(&params).await.unwrap_err();
    assert!(matches!(err, PosterError::Blocked { .. }), "{err:?}");
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}
