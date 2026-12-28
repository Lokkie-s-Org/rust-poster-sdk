mod common;

use common::*;
use poster_api_sdk::{CreateFiscalPrinterParams, PosterError, UpdateFiscalPrinterParams};
use serde_json::json;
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
async fn create_fiscal_printer_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .devices_create_fiscal_printer(&CreateFiscalPrinterParams {
            tablet_id: 1,
            assigned: true,
            extras: json!({"serial": "FP-100"}),
            custom_name: None,
            legal_entity_code: None,
            online: None,
            hidden: None,
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Test token lacks rights (nested error code 20 pre-empts all validation), and no list/get fiscal-printers method exists to discover or verify a disposable printer.",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}

#[tokio::test]
async fn update_fiscal_printer_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client().await;
    let err = client
        .devices_update_fiscal_printer(&UpdateFiscalPrinterParams {
            device_uid: "8_Ab3xY".to_string(),
            custom_name: Some("Hall register".to_string()),
            online: None,
            hidden: None,
            assigned: None,
            extras: None,
            tablet_id: None,
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Test token lacks rights (nested error code 20 pre-empts validation/not-found handling for unknown deviceUid).",
    );
    assert_eq!(
        mock.recorded().len(),
        0,
        "blocked stub must not issue any HTTP request"
    );
}
