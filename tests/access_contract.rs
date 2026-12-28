mod common;
use common::*;
use poster_api_sdk::{
    AccessStorage, GetAccessSpotsParams, GetEmployeesParams, GetTabletsParams, PosterError,
};
use std::sync::Arc;

fn assert_get_request(mock: &MockServer, index: usize, path: &str, wants: &[&str]) {
    let recorded = &mock.recorded()[index];
    assert_eq!(recorded.method, "GET", "{path}");
    assert_eq!(recorded.path, path);
    for want in wants
        .iter()
        .chain(["format=json", "token=FAKE-TOKEN"].iter())
    {
        assert!(
            recorded.query.contains(want),
            "query {} missing {want}",
            recorded.query
        );
    }
}

async fn mock_with_body(body: &str) -> MockServer {
    let body = body.to_string();
    MockServer::start(Arc::new(move |_| {
        let body = body.clone();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await
}

#[tokio::test]
async fn get_employees_parses_live_numeric_shape_with_login() {
    let mock = mock_with_body(r#"{"response":[{"user_id":11,"name":"Probe Person","role_id":2,"role_name":"Waiter","phone":"+380000000000","login":"probe@example.com","access_mask":255,"user_type":0,"last_in":"2026-12-24 19:44:08"}]}"#).await;
    let client = test_client(&mock, 2000);
    let rows = client
        .access_get_employees(&GetEmployeesParams)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].user_id, 11);
    assert_eq!(rows[0].login.as_deref(), Some("probe@example.com"));
    assert_eq!(rows[0].access_mask, Some(255));
    assert!(rows[0].extra.is_empty());
    assert_get_request(&mock, 0, "/api/access.getEmployees", &[]);
}

#[tokio::test]
async fn get_employees_tolerates_string_shaped_fields_and_unknown_fields() {
    let mock = mock_with_body(r#"{"response":[{"user_id":"12","name":"Second Person","role_id":"3","access_mask":"7","user_type":"2","future_field":true}]}"#).await;
    let client = test_client(&mock, 2000);
    let rows = client
        .access_get_employees(&GetEmployeesParams)
        .await
        .unwrap();
    assert_eq!(rows[0].user_id, 12);
    assert_eq!(rows[0].role_id, Some(3));
    assert_eq!(rows[0].extra["future_field"], serde_json::json!(true));
    assert_get_request(&mock, 0, "/api/access.getEmployees", &[]);
}

#[tokio::test]
async fn get_tablets_parses_live_string_shape() {
    let mock = mock_with_body(r#"{"response":[{"tablet_id":"2","tablet_name":"Probe register","spot_id":"1","type":"mobile"}]}"#).await;
    let client = test_client(&mock, 2000);
    let rows = client.access_get_tablets(&GetTabletsParams).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].tablet_id.as_deref(), Some("2"));
    assert_eq!(rows[0].type_.as_deref(), Some("mobile"));
    assert_get_request(&mock, 0, "/api/access.getTablets", &[]);
}

#[tokio::test]
async fn get_tablets_tolerates_numeric_ids() {
    let mock = mock_with_body(r#"{"response":[{"tablet_id":2,"tablet_name":"Probe register","spot_id":1,"type":"default"}]}"#).await;
    let client = test_client(&mock, 2000);
    let rows = client.access_get_tablets(&GetTabletsParams).await.unwrap();
    assert_eq!(rows[0].tablet_id.as_deref(), Some("2"));
    assert_eq!(rows[0].spot_id.as_deref(), Some("1"));
    assert_get_request(&mock, 0, "/api/access.getTablets", &[]);
}

#[tokio::test]
async fn get_spots_parses_live_shape_with_nested_storages_and_null_undocumented_fields() {
    let mock = mock_with_body(r#"{"response":[{"spot_id":"1","spot_name":"Probe spot","spot_adress":"Some street","storages":[{"storage_id":5,"storage_name":"Main","storage_adress":"Some street"}],"id_1c":null,"lat":null,"lng":null,"name":null,"region_id":null}]}"#).await;
    let client = test_client(&mock, 2000);
    let rows = client
        .access_get_spots(&GetAccessSpotsParams::default())
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].storages,
        vec![AccessStorage {
            storage_id: Some(5),
            storage_name: Some("Main".into()),
            storage_adress: Some("Some street".into()),
            extra: Default::default()
        }]
    );
    assert_eq!(rows[0].lat, None);
    assert_eq!(rows[0].region_id, None);
    assert!(!mock.recorded()[0].query.contains("1c="));
    assert_get_request(&mock, 0, "/api/access.getSpots", &[]);
}

#[tokio::test]
async fn get_spots_with_1c_encodes_param_and_parses_id_1c() {
    let mock = mock_with_body(r#"{"response":[{"spot_id":"1","spot_name":"Probe spot","spot_adress":"Some street","storages":[],"id_1c":"1c-42","lat":50.45,"lng":"30.52","name":"Probe spot","region_id":"3"}]}"#).await;
    let client = test_client(&mock, 2000);
    let rows = client
        .access_get_spots(&GetAccessSpotsParams { one_c: Some(true) })
        .await
        .unwrap();
    assert_eq!(rows[0].id_1c.as_deref(), Some("1c-42"));
    assert_eq!(rows[0].region_id, Some(3));
    assert_eq!(rows[0].lat, Some(serde_json::json!(50.45)));
    assert_get_request(&mock, 0, "/api/access.getSpots", &["1c=true"]);
}

#[tokio::test]
async fn get_spots_flat_http200_error_envelope_maps_to_http_error() {
    let mock = mock_with_body(r#"{"error":32,"message":"spot is undefined"}"#).await;
    let client = test_client(&mock, 2000);
    let err = client
        .access_get_spots(&GetAccessSpotsParams::default())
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
    assert_get_request(&mock, 0, "/api/access.getSpots", &[]);
}

#[tokio::test]
async fn get_employees_missing_response_array_is_invalid() {
    let mock = mock_with_body(r#"{"response":{}}"#).await;
    let client = test_client(&mock, 2000);
    let err = client
        .access_get_employees(&GetEmployeesParams)
        .await
        .unwrap_err();
    assert!(
        matches!(err, PosterError::InvalidResponse { .. }),
        "{err:?}"
    );
}
