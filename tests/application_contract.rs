mod common;
use std::collections::BTreeMap;

use common::*;
use poster_api_sdk::{
    ApplicationInfo, ChangeTariffParams, DeleteEntityExtrasParams, GetInfoParams, PosterError,
    SetEntityExtrasParams,
};
use serde_json::{json, Value};
use std::sync::Arc;

fn recorded_body(mock: &MockServer, index: usize) -> Value {
    serde_json::from_slice(&mock.recorded()[index].body).expect("recorded JSON body")
}

fn assert_post_request(mock: &MockServer, index: usize, path: &str) {
    let recorded = &mock.recorded()[index];
    assert_eq!(recorded.method, "POST", "{path}");
    assert_eq!(recorded.path, path);
    for want in ["format=json", "token=FAKE-TOKEN"] {
        assert!(
            recorded.query.contains(want),
            "query {} missing {want}",
            recorded.query
        );
    }
}

fn set_params() -> SetEntityExtrasParams {
    SetEntityExtrasParams {
        entity_type: "product".to_string(),
        entity_id: Some(10),
        extras: BTreeMap::from([
            ("probeMarker".to_string(), json!("PROBE-HCA165")),
            ("count".to_string(), json!(3)),
        ]),
    }
}

#[tokio::test]
async fn set_entity_extras_posts_json_body_and_returns_true() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":true}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .application_set_entity_extras(&set_params())
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/application.setEntityExtras");
    assert_eq!(
        recorded_body(&mock, 0),
        json!({"entity_type": "product", "entity_id": 10, "extras": {"probeMarker": "PROBE-HCA165", "count": 3}})
    );
}

#[tokio::test]
async fn set_entity_extras_empty_extras_is_rejected_without_request() {
    // Poster answers {"response":true} to an empty extras map while
    // writing nothing, so the SDK must not send it.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":true}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let err = client
        .application_set_entity_extras(&SetEntityExtrasParams {
            entity_type: "settings".to_string(),
            entity_id: None,
            extras: BTreeMap::new(),
        })
        .await
        .unwrap_err();
    assert!(matches!(err, PosterError::Blocked { .. }), "{err:?}");
    assert_eq!(mock.recorded().len(), 0);
}

#[tokio::test]
async fn delete_entity_extras_posts_json_body_and_returns_true() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":true}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let params = DeleteEntityExtrasParams {
        entity_type: "product".to_string(),
        entity_id: Some(10),
        extras: Some(BTreeMap::from([("probeMarker".to_string(), json!(""))])),
    };
    assert!(client
        .application_delete_entity_extras(&params)
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/application.deleteEntityExtras");
    assert_eq!(
        recorded_body(&mock, 0),
        json!({"entity_type": "product", "entity_id": 10, "extras": {"probeMarker": ""}})
    );
}

#[tokio::test]
async fn delete_entity_extras_without_extras_omits_the_key() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":true}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let params = DeleteEntityExtrasParams {
        entity_type: "product".to_string(),
        entity_id: Some(10),
        extras: None,
    };
    assert!(client
        .application_delete_entity_extras(&params)
        .await
        .unwrap());
    let body = recorded_body(&mock, 0);
    assert_eq!(body, json!({"entity_type": "product", "entity_id": 10}));
}

#[tokio::test]
async fn malformed_acks_are_outcome_unknown_for_both_mutations() {
    for body in [
        r#"{"response":"yes"}"#,
        r#"{"response":1}"#,
        r#"{}"#,
        r#"{"response":null}"#,
    ] {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        assert!(
            matches!(
                client.application_set_entity_extras(&set_params()).await,
                Err(PosterError::OutcomeUnknown { operation })
                    if operation == "application.setEntityExtras"
            ),
            "set body {body}"
        );
        let params = DeleteEntityExtrasParams {
            entity_type: "product".to_string(),
            entity_id: Some(10),
            extras: None,
        };
        assert!(
            matches!(
                client.application_delete_entity_extras(&params).await,
                Err(PosterError::OutcomeUnknown { operation })
                    if operation == "application.deleteEntityExtras"
            ),
            "delete body {body}"
        );
    }
}

#[tokio::test]
async fn http200_flat_error_envelope_is_outcome_unknown_for_both_mutations() {
    for (body, is_set) in [
        (r#"{"error":32,"message":"entity_type is undefined"}"#, true),
        (r#"{"error":34,"message":"entity_id is empty"}"#, false),
    ] {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let result = if is_set {
            client.application_set_entity_extras(&set_params()).await
        } else {
            client
                .application_delete_entity_extras(&DeleteEntityExtrasParams {
                    entity_type: "product".to_string(),
                    entity_id: Some(10),
                    extras: None,
                })
                .await
        };
        assert!(
            matches!(result, Err(PosterError::OutcomeUnknown { .. })),
            "{body}"
        );
        assert_eq!(mock.recorded().len(), 1);
    }
}

#[tokio::test]
async fn get_info_blocked_stub_returns_mapped_error_with_zero_requests() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    let err = client
        .application_get_info(&GetInfoParams)
        .await
        .unwrap_err();
    let PosterError::Blocked { reason } = err else {
        panic!("expected Blocked, got {err:?}")
    };
    assert_eq!(
        reason,
        "Test token/account lacks rights (nested error code 20); the docs response shape therefore could not be observed live."
    );
    let _: Option<ApplicationInfo> = None;
    assert_eq!(mock.recorded().len(), 0);
}

#[tokio::test]
async fn change_tariff_blocked_stub_returns_mapped_error_with_zero_requests() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    let err = client
        .application_change_tariff(&ChangeTariffParams {
            tariff_key: Some("shop".to_string()),
        })
        .await
        .unwrap_err();
    let PosterError::Blocked { reason } = err else {
        panic!("expected Blocked, got {err:?}")
    };
    assert_eq!(
        reason,
        "Rights gate (nested error code 20) fires before tariff_key validation with this token, and the correctly-spelled application.changeTariff route returns HTTP 404."
    );
    assert_eq!(mock.recorded().len(), 0);
}
