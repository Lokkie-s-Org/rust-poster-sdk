mod common;
use common::*;
use poster_api_sdk::{GetFranchiseSpotsParams, PosterError};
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
async fn get_spots_empty_array_envelope_as_probed() {
    let mock = mock_with_body("{\"response\":[]}").await;
    let client = test_client(&mock, 2000);
    let rows = client
        .franchise_get_spots(&GetFranchiseSpotsParams)
        .await
        .unwrap();
    assert!(rows.is_empty());
    let recorded = &mock.recorded()[0];
    assert_eq!(recorded.method, "GET");
    assert_eq!(recorded.path, "/api/franchise.getSpots");
    assert!(recorded.query.contains("format=json"));
    assert!(recorded.query.contains("token=FAKE-TOKEN"));
}

#[tokio::test]
async fn get_spots_parses_array_rows_tolerating_string_ids() {
    let mock = mock_with_body(
        "{\"response\":[{\"spot_id\":\"9\",\"name\":\"Franchise spot\",\"address\":\"Some street\"}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .franchise_get_spots(&GetFranchiseSpotsParams)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].spot_id, Some(9));
}

#[tokio::test]
async fn get_spots_rejects_object_envelope() {
    let mock = mock_with_body("{\"response\":{\"Franchisee\":[]}}").await;
    let client = test_client(&mock, 2000);
    let err = client
        .franchise_get_spots(&GetFranchiseSpotsParams)
        .await
        .unwrap_err();
    assert!(
        matches!(err, PosterError::InvalidResponse { .. }),
        "{err:?}"
    );
}

#[tokio::test]
async fn get_spots_flat_http200_error_envelope_maps_to_http_error() {
    let mock = mock_with_body("{\"error\":10,\"message\":\"auth failed\"}").await;
    let client = test_client(&mock, 2000);
    let err = client
        .franchise_get_spots(&GetFranchiseSpotsParams)
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            PosterError::Http {
                status: 200,
                code: Some(10),
                ..
            }
        ),
        "{err:?}"
    );
}
