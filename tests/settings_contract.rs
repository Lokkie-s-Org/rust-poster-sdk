mod common;
use common::*;
use poster_api_sdk::{
    CreatePaymentMethodParams, GetAllSettingsParams, GetOrderSourceParams, GetOrderSourcesParams,
    GetPaymentMethodParams, GetPaymentMethodsParams, PosterError, RemovePaymentMethodParams,
    UpdatePaymentMethodParams,
};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

async fn mock_with_body(body: &str) -> MockServer {
    let body = body.to_string();
    MockServer::start(Arc::new(move |_| {
        let body = body.clone();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await
}

#[tokio::test]
async fn get_all_settings_tolerates_string_scalars_and_preserves_extra() {
    let mock = mock_with_body("{\"response\":{\"uses_tables\":\"1\",\"uses_bookkeeping\":0,\"tip_amount\":\"10\",\"currency\":{\"currency_id\":\"980\"},\"future_flag\":true}}").await;
    let client = test_client(&mock, 2000);
    let settings = client
        .settings_get_all_settings(&GetAllSettingsParams)
        .await
        .unwrap();
    assert_eq!(
        settings.uses_tables,
        Some(poster_api_sdk::RawNumber::Integer(1))
    );
    assert_eq!(settings.extra["future_flag"], json!(true));
    let recorded = &mock.recorded()[0];
    assert_eq!(recorded.method, "GET");
    assert_eq!(recorded.path, "/api/settings.getAllSettings");
    assert!(recorded.query.contains("format=json"));
    assert!(recorded.query.contains("token=FAKE-TOKEN"));
}

#[tokio::test]
async fn get_order_sources_parses_array() {
    let mock = mock_with_body("{\"response\":[{\"id\":1,\"name\":\"POS\",\"visible\":1,\"type\":0},{\"id\":\"2\",\"name\":\"Web\",\"visible\":1,\"type\":1}]}").await;
    let client = test_client(&mock, 2000);
    let rows = client
        .settings_get_order_sources(&GetOrderSourcesParams)
        .await
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].id, Some(2));
    assert_eq!(mock.recorded()[0].path, "/api/settings.getOrderSources");
}

#[tokio::test]
async fn get_order_source_sends_id_and_flat_error_maps_to_http() {
    let mock =
        mock_with_body("{\"response\":{\"id\":1,\"name\":\"POS\",\"visible\":1,\"type\":0}}").await;
    let client = test_client(&mock, 2000);
    let row = client
        .settings_get_order_source(&GetOrderSourceParams { id: 1 })
        .await
        .unwrap();
    assert_eq!(row.id, Some(1));
    assert!(mock.recorded()[0].query.contains("id=1"));
    let mock2 =
        mock_with_body("{\"error\":32,\"message\":\"id is undefined\",\"item_id\":\"x\"}").await;
    let client2 = test_client(&mock2, 2000);
    let err = client2
        .settings_get_order_source(&GetOrderSourceParams { id: 999999 })
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            PosterError::Http {
                status: 200,
                code: Some(32),
                ..
            }
        ),
        "{err:?}"
    );
}

#[tokio::test]
async fn get_payment_methods_filtered_query_and_parse() {
    let mock = mock_with_body("{\"response\":[{\"payment_method_id\":3,\"title\":\"Card\",\"money_type\":2,\"payment_type\":7,\"is_active\":1,\"percents_acquiring\":[{\"spot_id\":1,\"percent_acquiring\":1.5}]}]}").await;
    let client = test_client(&mock, 2000);
    let rows = client
        .settings_get_payment_methods(&GetPaymentMethodsParams {
            money_type: Some(2),
            payment_type: Some(7),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].percents_acquiring.as_ref().unwrap()[0].percent_acquiring,
        Some(poster_api_sdk::RawNumber::Raw(json!(1.5)))
    );
    let query = &mock.recorded()[0].query;
    assert!(query.contains("money_type=2"), "{query}");
    assert!(query.contains("payment_type=7"), "{query}");
}

#[tokio::test]
async fn get_payment_method_sends_payment_method_id() {
    let mock = mock_with_body("{\"response\":{\"payment_method_id\":1,\"title\":\"Cash\",\"money_type\":1,\"payment_type\":1,\"is_active\":1}}").await;
    let client = test_client(&mock, 2000);
    let row = client
        .settings_get_payment_method(&GetPaymentMethodParams {
            payment_method_id: 1,
        })
        .await
        .unwrap();
    assert_eq!(row.title.as_deref(), Some("Cash"));
    assert!(mock.recorded()[0].query.contains("payment_method_id=1"));
}

#[tokio::test]
async fn create_payment_method_posts_json_body_and_returns_id() {
    let mock = mock_with_body("{\"response\":11}").await;
    let client = test_client(&mock, 2000);
    let mut acquiring = BTreeMap::new();
    acquiring.insert("1".to_string(), json!(0));
    let id = client
        .settings_create_payment_method(&CreatePaymentMethodParams {
            title: "PROBE-PM".to_string(),
            money_type: 2,
            color: Some("red".to_string()),
            is_active: Some(1),
            percent_acquiring: Some(acquiring),
        })
        .await
        .unwrap();
    assert_eq!(id, 11);
    let recorded = &mock.recorded()[0];
    assert_eq!(recorded.method, "POST");
    assert_eq!(recorded.path, "/api/settings.createPaymentMethod");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&recorded.body).unwrap(),
        json!({"title": "PROBE-PM", "money_type": 2, "color": "red", "is_active": 1, "percent_acquiring": {"1": 0}})
    );
}

#[tokio::test]
async fn update_payment_method_posts_body_and_returns_id() {
    let mock = mock_with_body("{\"response\":12}").await;
    let client = test_client(&mock, 2000);
    let id = client
        .settings_update_payment_method(&UpdatePaymentMethodParams {
            payment_method_id: 12,
            title: Some("PROBE-PM-UPDATED".to_string()),
            money_type: None,
            color: Some("blue".to_string()),
            is_active: Some(0),
            percent_acquiring: None,
        })
        .await
        .unwrap();
    assert_eq!(id, 12);
    assert_eq!(mock.recorded()[0].path, "/api/settings.updatePaymentMethod");
}

#[tokio::test]
async fn update_payment_method_money_type_3_flat_error_191_is_outcome_unknown() {
    let mock = mock_with_body("{\"error\":191,\"message\":\"incorrect money type\"}").await;
    let client = test_client(&mock, 2000);
    let err = client
        .settings_update_payment_method(&UpdatePaymentMethodParams {
            payment_method_id: 12,
            money_type: Some(3),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            PosterError::OutcomeUnknown {
                operation: "settings.updatePaymentMethod"
            }
        ),
        "{err:?}"
    );
}

#[tokio::test]
async fn remove_payment_method_posts_id_and_returns_bool() {
    let mock = mock_with_body("{\"response\":true}").await;
    let client = test_client(&mock, 2000);
    assert!(client
        .settings_remove_payment_method(&RemovePaymentMethodParams {
            payment_method_id: 11
        })
        .await
        .unwrap());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&mock.recorded()[0].body).unwrap(),
        json!({"payment_method_id": 11})
    );
}

#[tokio::test]
async fn create_mutation_empty_ack_is_outcome_unknown() {
    let mock = mock_with_body("{}").await;
    let client = test_client(&mock, 2000);
    let err = client
        .settings_create_payment_method(&CreatePaymentMethodParams {
            title: "PROBE".to_string(),
            money_type: 2,
            color: None,
            is_active: None,
            percent_acquiring: None,
        })
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            PosterError::OutcomeUnknown {
                operation: "settings.createPaymentMethod"
            }
        ),
        "{err:?}"
    );
}

#[tokio::test]
async fn update_mutation_null_ack_is_outcome_unknown() {
    let mock = mock_with_body("{\"response\":null}").await;
    let client = test_client(&mock, 2000);
    let err = client
        .settings_update_payment_method(&UpdatePaymentMethodParams {
            payment_method_id: 12,
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            PosterError::OutcomeUnknown {
                operation: "settings.updatePaymentMethod"
            }
        ),
        "{err:?}"
    );
}

#[tokio::test]
async fn remove_mutation_non_bool_ack_is_outcome_unknown() {
    let mock = mock_with_body("{\"response\":\"yes\"}").await;
    let client = test_client(&mock, 2000);
    let err = client
        .settings_remove_payment_method(&RemovePaymentMethodParams {
            payment_method_id: 11,
        })
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            PosterError::OutcomeUnknown {
                operation: "settings.removePaymentMethod"
            }
        ),
        "{err:?}"
    );
}

#[tokio::test]
async fn get_all_settings_missing_response_is_invalid_response() {
    let mock = mock_with_body("{\"response\":[]}").await;
    let client = test_client(&mock, 2000);
    let err = client
        .settings_get_all_settings(&GetAllSettingsParams)
        .await
        .unwrap_err();
    assert!(
        matches!(err, PosterError::InvalidResponse { .. }),
        "{err:?}"
    );
}
