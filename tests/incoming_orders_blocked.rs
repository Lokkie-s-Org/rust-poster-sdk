mod common;
use common::*;
use poster_api_sdk::{
    CreateReservationParams, GetOwnReservationParams, GetReservationParams, PosterError,
};
use std::sync::Arc;

async fn mock_client() -> (MockServer, poster_api_sdk::Client) {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    (mock, client)
}

fn assert_blocked(err: PosterError, reason: &str) {
    match err {
        PosterError::Blocked { reason: actual } => assert_eq!(actual, reason),
        other => panic!("expected Blocked, got {other:?}"),
    }
}

#[tokio::test]
async fn create_reservation_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .incoming_orders_create_reservation(&CreateReservationParams {
            spot_id: Some(1),
            table_id: Some(5),
            date_reservation: Some("2026-12-26 19:39:00".into()),
            duration: Some(3600),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Account pricing plan returns error 512 'Pricing plan restriction' even with a valid free table, future date and duration 3600.",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn get_reservation_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .incoming_orders_get_reservation(&GetReservationParams {
            incoming_order_id: Some(3),
            timezone: None,
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Only invalid-id probes were possible (error 42); no reservation could be created due to the error 512 pricing-plan restriction on createReservation.",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn get_own_reservation_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .incoming_orders_get_own_reservation(&GetOwnReservationParams {
            incoming_order_id: Some(3),
            timezone: None,
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Only invalid-id probes were possible (error 42); no reservation could be created due to the error 512 pricing-plan restriction on createReservation.",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}
