mod common;
use common::*;
use poster_api_sdk::{
    CreatePackParams, CreateStorageParams, GetPackParams, GetPacksParams, GetStorageParams,
    GetStoragesParams, Pack, PosterError, RawNumber, Storage, UpdateStorageParams,
};
use std::sync::Arc;

fn recorded_body(mock: &MockServer, index: usize) -> serde_json::Value {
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

fn create_storage_params() -> CreateStorageParams {
    CreateStorageParams {
        storage_name: Some("PROBE-STORAGE-1".into()),
        storage_adress: Some("probe-scratch".into()),
    }
}

fn update_storage_params() -> UpdateStorageParams {
    UpdateStorageParams {
        storage_id: Some(4),
        storage_name: Some("PROBE-STORAGE-1-UPD".into()),
        storage_adress: Some("probe-scratch-upd".into()),
    }
}

fn create_pack_params() -> CreatePackParams {
    CreatePackParams {
        name: Some("PROBE-PACK-1".into()),
        unit: Some("kg".into()),
        count: Some(RawNumber::Raw(serde_json::json!(0.5))),
    }
}

async fn call_mutation(
    client: &poster_api_sdk::Client,
    op: &str,
) -> Result<serde_json::Value, PosterError> {
    match op {
        "createStorage" => Ok(serde_json::json!(
            client
                .storage_create_storage(&create_storage_params())
                .await?
        )),
        "updateStorage" => Ok(serde_json::json!(
            client
                .storage_update_storage(&update_storage_params())
                .await?
        )),
        "createPack" => Ok(serde_json::json!(
            client.storage_create_pack(&create_pack_params()).await?
        )),
        _ => panic!("unknown op {op}"),
    }
}

const ALL_MUTATIONS: [&str; 3] = ["createStorage", "updateStorage", "createPack"];

#[tokio::test]
async fn get_storages_returns_typed_string_rows_without_params() {
    let body = "{\"response\":[{\"storage_id\":\"4\",\"storage_name\":\"Main\",\"storage_adress\":\"scratch\",\"delete\":\"0\"},{\"storage_id\":5,\"storage_name\":\"Other\",\"storage_adress\":\"elsewhere\",\"delete\":1}]}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let rows: Vec<Storage> = client
        .storage_get_storages(&GetStoragesParams::default())
        .await
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].storage_id, 4);
    assert_eq!(rows[0].deleted, Some(0));
    assert_eq!(rows[1].storage_id, 5);
    assert_eq!(rows[1].deleted, Some(1));
    assert_get_request(&mock, 0, "/api/storage.getStorages", &[]);
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_storages_empty_and_wrong_shape() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_get_storages(&GetStoragesParams::default())
        .await
        .unwrap()
        .is_empty());
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .storage_get_storages(&GetStoragesParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_storage_returns_typed_row_and_missing_param_is_omitted() {
    let body = "{\"response\":{\"storage_id\":\"4\",\"storage_name\":\"Main\",\"storage_adress\":\"scratch\",\"delete\":\"0\"}}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let row = client
        .storage_get_storage(&GetStorageParams {
            storage_id: Some(4),
        })
        .await
        .unwrap();
    assert_eq!(row.storage_id, 4);
    assert_eq!(row.storage_adress.as_deref(), Some("scratch"));
    assert_get_request(&mock, 0, "/api/storage.getStorage", &["storage_id=4"]);
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"storage_id\":4}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let _ = client
        .storage_get_storage(&GetStorageParams::default())
        .await
        .unwrap();
    assert!(!mock.recorded()[0].query.contains("storage_id="));
}

#[tokio::test]
async fn get_storage_not_found_and_missing_param_map_to_http_codes() {
    for code in [34, 32] {
        let body = format!("{{\"error\":{code},\"message\":\"probe\"}}");
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.clone();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let err = client
            .storage_get_storage(&GetStorageParams {
                storage_id: Some(9999),
            })
            .await
            .unwrap_err();
        assert!(
            matches!(&err, PosterError::Http { status: 200, code: Some(c), .. } if *c == code),
            "{err:?}"
        );
        assert_eq!(mock.recorded().len(), 1);
    }
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .storage_get_storage(&GetStorageParams {
                storage_id: Some(4)
            })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
    // Missing param (distinct from a not-found id): no storage_id key
    // is sent and the server reports error 34.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":34,\"message\":\"storage_id is empty\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let err = client
        .storage_get_storage(&GetStorageParams::default())
        .await
        .unwrap_err();
    assert!(
        matches!(
            &err,
            PosterError::Http {
                status: 200,
                code: Some(34),
                ..
            }
        ),
        "{err:?}"
    );
    assert!(!mock.recorded()[0].query.contains("storage_id="));
}

#[tokio::test]
async fn get_packs_returns_typed_rows_with_numeric_count() {
    let body = "{\"response\":[{\"pack_id\":\"7\",\"name\":\"Box\",\"unit\":\"kg\",\"count\":0.5,\"type\":\"1\"},{\"pack_id\":8,\"name\":\"Pcs\",\"unit\":\"p\",\"count\":\"2\",\"type\":0}]}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let rows: Vec<Pack> = client
        .storage_get_packs(&GetPacksParams::default())
        .await
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].pack_id, 7);
    assert_eq!(rows[0].count, Some(RawNumber::Raw(serde_json::json!(0.5))));
    assert_eq!(rows[0].type_, Some(1));
    assert_eq!(rows[1].count, Some(RawNumber::Integer(2)));
    assert_get_request(&mock, 0, "/api/storage.getPacks", &[]);
}

#[tokio::test]
async fn get_packs_empty_and_wrong_shape() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_get_packs(&GetPacksParams::default())
        .await
        .unwrap()
        .is_empty());
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client.storage_get_packs(&GetPacksParams::default()).await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_pack_returns_typed_row() {
    let body = "{\"response\":{\"pack_id\":\"7\",\"name\":\"Box\",\"unit\":\"kg\",\"count\":0.5,\"type\":\"1\"}}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let row = client
        .storage_get_pack(&GetPackParams { pack_id: Some(7) })
        .await
        .unwrap();
    assert_eq!(row.pack_id, 7);
    assert_eq!(row.unit.as_deref(), Some("kg"));
    assert_get_request(&mock, 0, "/api/storage.getPack", &["pack_id=7"]);
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"pack_id\":7}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let _ = client
        .storage_get_pack(&GetPackParams::default())
        .await
        .unwrap();
    assert!(!mock.recorded()[0].query.contains("pack_id="));
}

#[tokio::test]
async fn get_pack_not_found_and_missing_param_map_to_http_codes() {
    for code in [34, 32] {
        let body = format!("{{\"error\":{code},\"message\":\"probe\"}}");
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.clone();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let err = client
            .storage_get_pack(&GetPackParams {
                pack_id: Some(9999),
            })
            .await
            .unwrap_err();
        assert!(
            matches!(&err, PosterError::Http { status: 200, code: Some(c), .. } if *c == code),
            "{err:?}"
        );
        assert_eq!(mock.recorded().len(), 1);
    }
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .storage_get_pack(&GetPackParams { pack_id: Some(7) })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn create_storage_posts_flat_body_and_returns_numeric_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":4}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .storage_create_storage(&create_storage_params())
            .await
            .unwrap(),
        4
    );
    assert_post_request(&mock, 0, "/api/storage.createStorage");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"storage_name":"PROBE-STORAGE-1","storage_adress":"probe-scratch"})
    );
}

#[tokio::test]
async fn create_storage_empty_body_null_error_is_outcome_unknown_not_success() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":null,\"message\":null,\"field\":null}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let err = client
        .storage_create_storage(&CreateStorageParams::default())
        .await
        .unwrap_err();
    assert!(err.is_outcome_unknown(), "{err:?}");
    assert_eq!(recorded_body(&mock, 0), serde_json::json!({}));
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn update_storage_posts_flat_body_and_returns_numeric_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":\"4\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .storage_update_storage(&update_storage_params())
            .await
            .unwrap(),
        4
    );
    assert_post_request(&mock, 0, "/api/storage.updateStorage");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"storage_id":4,"storage_name":"PROBE-STORAGE-1-UPD","storage_adress":"probe-scratch-upd"})
    );
}

#[tokio::test]
async fn create_pack_posts_flat_body_and_returns_numeric_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":7}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .storage_create_pack(&create_pack_params())
            .await
            .unwrap(),
        7
    );
    assert_post_request(&mock, 0, "/api/storage.createPack");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"name":"PROBE-PACK-1","unit":"kg","count":0.5})
    );
}

const ID_ACK_BAD: [&str; 5] = [
    "{}",
    "{\"response\":null}",
    "{\"response\":{}}",
    "{\"response\":\"abc\"}",
    "{\"success\":1,\"response\":\"abc\"}",
];

#[tokio::test]
async fn every_mutation_malformed_ack_is_outcome_unknown_once() {
    for op in ALL_MUTATIONS {
        for body in ID_ACK_BAD {
            let mock = MockServer::start(Arc::new(move |_| {
                let body = body.to_string();
                Box::pin(async move { Reply::ok(&body) })
            }))
            .await;
            let client = test_client(&mock, 2000);
            let err = call_mutation(&client, op).await.unwrap_err();
            assert!(err.is_outcome_unknown(), "{op} body {body}: {err:?}");
            assert_eq!(mock.recorded().len(), 1, "{op} body {body}");
        }
    }
}

#[tokio::test]
async fn every_mutation_http200_flat_error_envelope_is_outcome_unknown() {
    for op in ALL_MUTATIONS {
        let mock = MockServer::start(Arc::new(|_| {
            Box::pin(async move { Reply::ok("{\"error\":34,\"message\":\"name is empty\"}") })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let err = call_mutation(&client, op).await.unwrap_err();
        assert!(err.is_outcome_unknown(), "{op}: {err:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}

#[tokio::test]
async fn every_mutation_null_error_envelope_is_outcome_unknown() {
    for op in ALL_MUTATIONS {
        let mock = MockServer::start(Arc::new(|_| {
            Box::pin(async move { Reply::ok("{\"error\":null,\"message\":null,\"field\":null}") })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let err = call_mutation(&client, op).await.unwrap_err();
        assert!(err.is_outcome_unknown(), "{op}: {err:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}
