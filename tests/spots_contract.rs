mod common;
use common::*;
use poster_api_sdk::{
    GetSpotParams, GetSpotTablesHallsParams, GetSpotsParams, GetTableHallTablesParams, PosterError,
    RawNumber,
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
async fn get_spots_returns_numeric_rows_with_unknown_fields_preserved() {
    let mock = mock_with_body(
        "{\"response\":[{\"spot_id\":1,\"name\":\"Sample\",\"address\":\"Some street\",\"lat\":null,\"lng\":null,\"spot_delete\":0,\"future\":true}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client.spots_get_spots(&GetSpotsParams).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].spot_id, 1);
    assert_eq!(rows[0].lat, None);
    assert_eq!(rows[0].extra["future"], serde_json::json!(true));
    assert_get_request(&mock, 0, "/api/spots.getSpots", &[]);
}

#[tokio::test]
async fn get_spot_tolerates_string_id_shape() {
    let mock = mock_with_body(
        "{\"response\":{\"spot_id\":\"1\",\"name\":\"Sample\",\"address\":\"Some street\",\"region_id\":\"3\",\"lat\":null,\"lng\":null,\"spot_delete\":\"0\"}}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let spot = client
        .spots_get_spot(&GetSpotParams { spot_id: 1 })
        .await
        .unwrap();
    assert_eq!(spot.spot_id, 1);
    assert_eq!(spot.region_id, Some(3));
    assert_get_request(&mock, 0, "/api/spots.getSpot", &["spot_id=1"]);
}

#[tokio::test]
async fn get_spot_flat_http200_error_envelope_maps_to_http_error() {
    let mock = mock_with_body("{\"error\":32,\"message\":\"spot is undefined\"}").await;
    let client = test_client(&mock, 2000);
    let err = client
        .spots_get_spot(&GetSpotParams { spot_id: 999999 })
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
    assert_get_request(&mock, 0, "/api/spots.getSpot", &["spot_id=999999"]);
}

#[tokio::test]
async fn get_spot_tables_halls_parses_string_shaped_rows() {
    let mock = mock_with_body(
        "{\"response\":[{\"hall_id\":\"1\",\"hall_name\":\"Main\",\"hall_order\":\"0\",\"spot_id\":\"1\",\"delete\":\"0\",\"last_modified_time\":\"2026-12-24 19:44:08\"}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .spots_get_spot_tables_halls(&GetSpotTablesHallsParams)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].hall_id, Some(1));
    assert_eq!(rows[0].deleted, Some(0));
    assert_get_request(&mock, 0, "/api/spots.getSpotTablesHalls", &[]);
}

#[tokio::test]
async fn get_table_hall_tables_encodes_params_and_parses_numeric_rows() {
    let mock = mock_with_body(
        "{\"response\":[{\"table_id\":11,\"table_num\":\"5\",\"table_title\":\"Window\",\"spot_id\":1,\"table_shape\":\"square\",\"hall_id\":1,\"table_x\":10,\"table_y\":20,\"table_height\":30,\"table_width\":40,\"is_deleted\":0}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .spots_get_table_hall_tables(&GetTableHallTablesParams {
            spot_id: Some(1),
            hall_id: Some("1".into()),
            without_deleted: Some(1),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].table_x, Some(RawNumber::Integer(10)));
    assert_get_request(
        &mock,
        0,
        "/api/spots.getTableHallTables",
        &["spot_id=1", "hall_id=1", "without_deleted=1"],
    );
}

#[tokio::test]
async fn get_table_hall_tables_without_params_returns_all_rows() {
    let mock = mock_with_body("{\"response\":[]}").await;
    let client = test_client(&mock, 2000);
    let rows = client
        .spots_get_table_hall_tables(&GetTableHallTablesParams::default())
        .await
        .unwrap();
    assert!(rows.is_empty());
    assert!(!mock.recorded()[0].query.contains("spot_id="));
    assert!(!mock.recorded()[0].query.contains("hall_id="));
}
