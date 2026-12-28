use std::collections::VecDeque;
use std::time::Duration;

use serde_json::{json, Value};

use super::*;
use crate::config::ClientConfig;
use crate::error::PosterError;
use crate::test_support::MockServer;
use crate::Client;

fn mock_client() -> (MockServer, Client) {
    let mock = MockServer::start(VecDeque::new());
    let config = ClientConfig {
        base_url: mock.base_url.clone(),
        request_timeout: Duration::from_millis(2000),
        total_deadline: Duration::from_secs(10),
        max_read_retries: 2,
        allow_insecure_loopback: true,
    };
    let client = Client::new("FAKE-TOKEN", config).unwrap();
    (mock, client)
}

fn assert_blocked(err: PosterError, reason: &str) {
    match err {
        PosterError::Blocked { reason: actual } => assert_eq!(actual, reason),
        other => panic!("expected Blocked, got {other:?}"),
    }
}

#[test]
fn fiscal_printer_paths_match_rest_v2_map() {
    assert_eq!(fiscal_printers_path(), "/api/v2/devices/fiscal-printers");
    assert_eq!(
        fiscal_printer_by_uid_path("8_Ab3xY"),
        "/api/v2/devices/fiscal-printers/8_Ab3xY"
    );
}

#[test]
fn create_fiscal_printer_json_body() {
    assert_eq!(
        CreateFiscalPrinterParams {
            tablet_id: 1,
            assigned: true,
            extras: json!({"serial": "FP-100"}),
            custom_name: None,
            legal_entity_code: None,
            online: None,
            hidden: None,
        }
        .json_body(),
        json!({"tabletId": 1, "assigned": true, "extras": {"serial": "FP-100"}})
    );
    assert_eq!(
        CreateFiscalPrinterParams {
            tablet_id: 2,
            assigned: false,
            extras: Value::Object(Default::default()),
            custom_name: Some("Register 1".to_string()),
            legal_entity_code: Some("3074320258".to_string()),
            online: Some(false),
            hidden: Some(false),
        }
        .json_body(),
        json!({
            "tabletId": 2,
            "assigned": false,
            "extras": {},
            "customName": "Register 1",
            "legalEntityCode": "3074320258",
            "online": false,
            "hidden": false
        })
    );
}

#[test]
fn update_fiscal_printer_json_body_sends_only_present_fields() {
    assert_eq!(
        UpdateFiscalPrinterParams {
            device_uid: "8_Ab3xY".to_string(),
            custom_name: Some("Hall register".to_string()),
            online: None,
            hidden: None,
            assigned: None,
            extras: None,
            tablet_id: None,
        }
        .json_body(),
        json!({"customName": "Hall register"})
    );
    assert_eq!(
        UpdateFiscalPrinterParams {
            device_uid: "8_Ab3xY".to_string(),
            custom_name: None,
            online: Some(true),
            hidden: Some(false),
            assigned: Some(true),
            extras: Some(json!({"serial": "FP-100"})),
            tablet_id: Some(2),
        }
        .json_body(),
        json!({
            "online": true,
            "hidden": false,
            "assigned": true,
            "extras": {"serial": "FP-100"},
            "tabletId": 2
        })
    );
}

#[test]
fn fiscal_printer_defaults_are_empty() {
    let printer = FiscalPrinter::default();
    assert_eq!(printer.id, None);
    assert_eq!(printer.device_uid, None);
    assert_eq!(printer.extras, None);
}

#[tokio::test]
async fn create_fiscal_printer_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client();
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
    assert_eq!(mock.recorded().len(), 0);
}

#[tokio::test]
async fn update_fiscal_printer_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client();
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
    assert_eq!(mock.recorded().len(), 0);
}
