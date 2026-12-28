mod common;
use common::*;
use poster_api_sdk::{
    CreateEmployeeParams, PosterError, UpdateEmployeeParams, UpdateSpotParams, UpdateTabletParams,
};
use std::sync::Arc;

fn assert_blocked(err: &PosterError, reason: &str) {
    match err {
        PosterError::Blocked { reason: actual } => assert_eq!(actual, reason),
        other => panic!("expected Blocked, got {other:?}"),
    }
}

#[tokio::test]
async fn access_create_employee_blocked_verbatim_and_zero_requests() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    let err = client
        .access_create_employee(&CreateEmployeeParams {
            name: "Probe Person".into(),
            user_type: 2,
            pos_pass: None,
            login: None,
            pass: None,
        })
        .await
        .unwrap_err();
    assert_blocked(&err, "No deleteEmployee method exists, so a created employee cannot be cleaned up; validation probing was stopped before completion because a successful create would be permanent.");
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn access_update_employee_blocked_verbatim_and_zero_requests() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    let err = client
        .access_update_employee(&UpdateEmployeeParams {
            user_id: 15,
            name: Some("Probe Person".into()),
            user_type: Some(2),
            pos_pass: None,
            login: None,
            pass: None,
        })
        .await
        .unwrap_err();
    assert_blocked(&err, "No disposable employee can be created (no deleteEmployee) and pre-existing employees must never be edited; only unknown-id error 32 probes were possible.");
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn access_update_tablet_blocked_verbatim_and_zero_requests() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    let err = client
        .access_update_tablet(&UpdateTabletParams {
            spot_tablet_id: 2,
            spot_id: 1,
            spot_tablet_name: Some("Probe register".into()),
            spot_code: None,
        })
        .await
        .unwrap_err();
    assert_blocked(&err, "No createTablet method exists, so no disposable register can be created for a valid update; only unknown-id error 32 probes were possible.");
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn access_update_spot_blocked_verbatim_and_zero_requests() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    let err = client
        .access_update_spot(&UpdateSpotParams {
            spot_id: 2,
            spot_name: Some("Probe spot".into()),
        })
        .await
        .unwrap_err();
    assert_blocked(&err, "No createSpot method exists, so no disposable location can be created for a valid update; only unknown-id error 32 probes were possible.");
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}
