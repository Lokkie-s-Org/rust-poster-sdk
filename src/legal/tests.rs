use std::collections::VecDeque;
use std::time::Duration;

use serde_json::json;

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
fn legal_entity_paths_match_rest_v2_map() {
    assert_eq!(legal_entities_path(), "/api/v2/legal-entities");
    assert_eq!(
        legal_entity_by_code_path("3074320258"),
        "/api/v2/legal-entities/code/3074320258"
    );
    assert_eq!(
        legal_entity_spot_taxes_path("3074320258", 1),
        "/api/v2/legal-entities/code/3074320258/spots/1"
    );
}

#[test]
fn get_legal_entities_query_pairs_use_camel_case_per_page() {
    assert!(GetLegalEntitiesParams::default().query_pairs().is_empty());
    assert_eq!(
        GetLegalEntitiesParams {
            page: Some(2),
            per_page: Some(10),
        }
        .query_pairs(),
        vec![("page".into(), "2".into()), ("perPage".into(), "10".into())]
    );
}

#[test]
fn create_and_update_legal_entity_json_bodies() {
    assert_eq!(
        CreateLegalEntityParams {
            code: "4455667788".into(),
            name: "TOV New company".into(),
        }
        .json_body(),
        json!({"code": "4455667788", "name": "TOV New company"})
    );
    assert_eq!(
        UpdateLegalEntityParams {
            code: "3074320258".into(),
            name: "TOV New name".into(),
        }
        .json_body(),
        json!({"name": "TOV New name"})
    );
}

#[test]
fn update_legal_entity_spot_taxes_json_body() {
    assert_eq!(
        UpdateLegalEntitySpotTaxesParams {
            code: "3074320258".into(),
            spot_id: 1,
            taxes: vec![1, 5],
        }
        .json_body(),
        json!({"taxes": [1, 5]})
    );
    assert_eq!(
        UpdateLegalEntitySpotTaxesParams {
            code: "3074320258".into(),
            spot_id: 1,
            taxes: Vec::new(),
        }
        .json_body(),
        json!({"taxes": []})
    );
}

#[tokio::test]
async fn get_legal_entities_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client();
    let err = client
        .legal_get_legal_entities(&GetLegalEntitiesParams::default())
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Test token lacks legal_entities permission (nested error code 20 pre-empts validation); response and pagination shape are docs-only.",
    );
    assert_eq!(mock.recorded().len(), 0);
}

#[tokio::test]
async fn create_legal_entity_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client();
    let err = client
        .legal_create_legal_entity(&CreateLegalEntityParams {
            code: "4455667788".into(),
            name: "TOV New company".into(),
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Test token lacks rights (nested error code 20 pre-empts all validation), and no deleteLegalEntity exists, so a created entity would be an unavoidable leftover.",
    );
    assert_eq!(mock.recorded().len(), 0);
}

#[tokio::test]
async fn update_legal_entity_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client();
    let err = client
        .legal_update_legal_entity(&UpdateLegalEntityParams {
            code: "3074320258".into(),
            name: "TOV New name".into(),
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Test token lacks rights (nested error code 20 pre-empts not-found/validation handling).",
    );
    assert_eq!(mock.recorded().len(), 0);
}

#[tokio::test]
async fn get_legal_entity_spot_taxes_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client();
    let err = client
        .legal_get_legal_entity_spot_taxes(&GetLegalEntitySpotTaxesParams {
            code: "3074320258".into(),
            spot_id: 1,
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Test token lacks rights (nested error code 20 pre-empts the documented 404 handling).",
    );
    assert_eq!(mock.recorded().len(), 0);
}

#[tokio::test]
async fn update_legal_entity_spot_taxes_returns_blocked_and_makes_zero_requests() {
    let (mock, client) = mock_client();
    let err = client
        .legal_update_legal_entity_spot_taxes(&UpdateLegalEntitySpotTaxesParams {
            code: "3074320258".into(),
            spot_id: 1,
            taxes: vec![1, 5],
        })
        .await
        .unwrap_err();
    assert_blocked(
        err,
        "Test token lacks rights (nested error code 20 pre-empts validation, including the 409 conflict case).",
    );
    assert_eq!(mock.recorded().len(), 0);
}
