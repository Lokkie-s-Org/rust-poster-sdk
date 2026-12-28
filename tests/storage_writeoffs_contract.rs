mod common;
use common::*;
use poster_api_sdk::{
    CreateWriteOffParams, DeleteWriteOffParams, GetIngredientWriteOffParams, GetWasteParams,
    GetWasteReasonsParams, GetWastesParams, IngredientWriteOff, PosterError, RawNumber,
    UpdateWriteOffParams, WasteDetail, WasteReason, WasteSummary, WriteOffIngredientInput,
    WriteOffInput,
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
fn ingredient() -> WriteOffIngredientInput {
    WriteOffIngredientInput {
        id: Some(11),
        type_: Some(4),
        weight: Some(RawNumber::Integer(1)),
        sum: Some(RawNumber::Integer(1)),
        ..Default::default()
    }
}
fn create_write_off_params() -> CreateWriteOffParams {
    CreateWriteOffParams {
        write_off: WriteOffInput {
            date: Some("2026-12-22 12:00:00".into()),
            storage_id: Some(4),
            ..Default::default()
        },
        ingredient: Some(vec![ingredient()]),
    }
}
fn update_write_off_params() -> UpdateWriteOffParams {
    UpdateWriteOffParams {
        write_off: WriteOffInput {
            id: Some(5),
            date: Some("2026-12-23 12:00:00".into()),
            storage_id: Some(4),
            ..Default::default()
        },
        ingredient: Some(vec![ingredient()]),
    }
}
#[tokio::test]
async fn get_ingredient_write_off_returns_typed_string_shape_with_filters() {
    let body = "{\"response\":[{\"write_off_id\":\"77\",\"transaction_id\":\"900\",\"storage_id\":\"3\",\"to_storage\":\"0\",\"ingredient_id\":\"11\",\"product_id\":\"9\",\"modificator_id\":\"0\",\"prepack_id\":\"2\",\"tr_product_id\":\"5\",\"weight\":\"1.50\",\"cost\":\"12345\",\"cost_netto\":11000,\"user_id\":\"7\",\"type\":\"2\",\"time\":\"1700000000\",\"date\":\"2026-12-24\",\"unit\":\"kg\",\"product_name\":\"Dish\",\"name\":\"Waiter\",\"reason\":\"note\",\"future\":1}]}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let rows: Vec<IngredientWriteOff> = client
        .storage_get_ingredient_write_off(&GetIngredientWriteOffParams {
            date_from: Some("2026-12-01".into()),
            date_to: Some("2026-12-24".into()),
            storage_id: Some(3),
            ingredient_id: Some(11),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].write_off_id, 77);
    assert_eq!(
        rows[0].weight,
        Some(RawNumber::Raw(serde_json::json!("1.50")))
    );
    assert_eq!(rows[0].cost, Some(RawNumber::Integer(12345)));
    assert_eq!(rows[0].extra.get("future"), Some(&serde_json::json!(1)));
    assert_get_request(
        &mock,
        0,
        "/api/storage.getIngredientWriteOff",
        &[
            "dateFrom=2026-12-01",
            "dateTo=2026-12-24",
            "storage_id=3",
            "ingredient_id=11",
        ],
    );
    assert_eq!(mock.recorded().len(), 1);
}
#[tokio::test]
async fn get_ingredient_write_off_empty_and_wrong_shape() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_get_ingredient_write_off(&GetIngredientWriteOffParams::default())
        .await
        .unwrap()
        .is_empty());
    assert!(!mock.recorded()[0].query.contains("dateFrom="));
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .storage_get_ingredient_write_off(&GetIngredientWriteOffParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}
#[tokio::test]
async fn get_wastes_returns_typed_rows_with_date_and_1c_filters() {
    let body = "{\"response\":[{\"waste_id\":\"5\",\"total_sum\":\"100\",\"total_sum_netto\":\"90.50\",\"user_id\":\"7\",\"storage_id\":\"3\",\"date\":\"2026-12-24\",\"reason_id\":\"2\",\"reason_name\":null,\"delete\":\"1\"}]}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let rows: Vec<WasteSummary> = client
        .storage_get_wastes(&GetWastesParams {
            date_from: Some("2026-12-01".into()),
            date_to: Some("2026-12-24".into()),
            id_1c: Some(true),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].waste_id, 5);
    assert_eq!(
        rows[0].total_sum_netto,
        Some(RawNumber::Raw(serde_json::json!("90.50")))
    );
    assert_eq!(rows[0].deleted, Some(1));
    assert_eq!(rows[0].reason_name, None);
    assert_get_request(
        &mock,
        0,
        "/api/storage.getWastes",
        &["dateFrom=2026-12-01", "dateTo=2026-12-24", "1c_id=true"],
    );
}
#[tokio::test]
async fn get_wastes_omitted_params_and_wrong_shape() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move {
            Reply::ok("{\"response\":[{\"waste_id\":6,\"total_sum\":200,\"delete\":0}]}")
        })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .storage_get_wastes(&GetWastesParams::default())
        .await
        .unwrap();
    assert_eq!(rows[0].waste_id, 6);
    let q = &mock.recorded()[0].query;
    assert!(!q.contains("dateFrom=") && !q.contains("1c_id="), "{q}");
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client.storage_get_wastes(&GetWastesParams::default()).await,
        Err(PosterError::InvalidResponse { .. })
    ));
}
#[tokio::test]
async fn get_waste_returns_detail_with_elements() {
    let body = "{\"response\":{\"waste_id\":\"5\",\"total_sum\":\"100\",\"total_sum_netto\":90,\"user_id\":\"7\",\"storage_id\":\"3\",\"date\":\"2026-12-24\",\"reason_id\":2,\"reason_name\":\"Expired\",\"elements\":[{\"type\":4,\"product_id\":9,\"modificator_id\":0,\"ingredient_id\":\"11\",\"count\":\"1\",\"ingredients\":[{\"write_off_id\":5,\"ingredient_id\":\"11\",\"product_id\":9,\"modificator_id\":0,\"prepack_id\":2,\"weight\":\"1.50\",\"unit\":\"kg\",\"cost\":\"100\",\"cost_netto\":90}]}]}}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let detail: WasteDetail = client
        .storage_get_waste(&GetWasteParams { waste_id: Some(5) })
        .await
        .unwrap();
    assert_eq!(detail.waste_id, 5);
    assert_eq!(detail.elements.len(), 1);
    assert_eq!(
        detail.elements[0].ingredients[0].weight,
        Some(RawNumber::Raw(serde_json::json!("1.50")))
    );
    assert_get_request(&mock, 0, "/api/storage.getWaste", &["waste_id=5"]);
}
#[tokio::test]
async fn get_waste_nonexistent_is_error_32_and_missing_is_error_34() {
    for (code, label) in [(32, "waste_id is undefined"), (34, "waste_id is empty")] {
        let body = format!("{{\"error\":{code},\"message\":\"{label}\"}}");
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.clone();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let err = client
            .storage_get_waste(&GetWasteParams { waste_id: Some(5) })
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
            .storage_get_waste(&GetWasteParams { waste_id: Some(5) })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
    // Missing param: no waste_id query key is sent at all and the
    // server reports error 34.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":34,\"message\":\"waste_id is empty\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let err = client
        .storage_get_waste(&GetWasteParams { waste_id: None })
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
    assert!(!mock.recorded()[0].query.contains("waste_id="));
}
#[tokio::test]
async fn get_waste_reasons_returns_typed_rows_without_params() {
    let body = "{\"response\":[{\"reason_id\":\"2\",\"name\":\"Expired\"},{\"reason_id\":3}]}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let rows: Vec<WasteReason> = client
        .storage_get_waste_reasons(&GetWasteReasonsParams::default())
        .await
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].reason_id, 2);
    assert_eq!(rows[0].name.as_deref(), Some("Expired"));
    assert_eq!(rows[1].name, None);
    assert_get_request(&mock, 0, "/api/storage.getWasteReasons", &[]);
    let q = &mock.recorded()[0].query;
    assert!(!q.contains("reason_id="), "{q}");
}
#[tokio::test]
async fn create_write_off_posts_nested_body_and_returns_numeric_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":1,\"response\":5}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .storage_create_write_off(&create_write_off_params())
            .await
            .unwrap(),
        5
    );
    assert_post_request(&mock, 0, "/api/storage.createWriteOff");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"write_off":{"date":"2026-12-22 12:00:00","storage_id":4},"ingredient":[{"id":11,"type":4,"weight":1,"sum":1}]})
    );
}
#[tokio::test]
async fn update_write_off_posts_nested_body_and_returns_string_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":1,\"response\":\"5\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .storage_update_write_off(&update_write_off_params())
            .await
            .unwrap(),
        5
    );
    assert_post_request(&mock, 0, "/api/storage.updateWriteOff");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"write_off":{"id":5,"date":"2026-12-23 12:00:00","storage_id":4},"ingredient":[{"id":11,"type":4,"weight":1,"sum":1}]})
    );
}
#[tokio::test]
async fn delete_write_off_posts_flat_id_and_maps_success_flag() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":1}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_delete_write_off(&DeleteWriteOffParams { write_off_id: 5 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/storage.deleteWriteOff");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"write_off_id":5})
    );
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":0}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(!client
        .storage_delete_write_off(&DeleteWriteOffParams { write_off_id: 5 })
        .await
        .unwrap());
}
async fn call_mutation(
    client: &poster_api_sdk::Client,
    op: &str,
) -> Result<serde_json::Value, PosterError> {
    match op {
        "createWriteOff" => Ok(serde_json::json!(
            client
                .storage_create_write_off(&create_write_off_params())
                .await?
        )),
        "updateWriteOff" => Ok(serde_json::json!(
            client
                .storage_update_write_off(&update_write_off_params())
                .await?
        )),
        "deleteWriteOff" => Ok(serde_json::json!(
            client
                .storage_delete_write_off(&DeleteWriteOffParams { write_off_id: 5 })
                .await?
        )),
        _ => panic!("unknown op {op}"),
    }
}
const ALL_MUTATIONS: [&str; 3] = ["createWriteOff", "updateWriteOff", "deleteWriteOff"];
const ID_ACK_BAD: [&str; 8] = [
    "{\"success\":1}",
    "{\"success\":1,\"response\":{}}",
    "{\"success\":1,\"response\":\"abc\"}",
    "{\"success\":1,\"response\":null}",
    "{\"success\":0,\"response\":5}",
    "{\"success\":\"yes\",\"response\":5}",
    "{\"success\":null,\"response\":5}",
    "{\"response\":5}",
];
const BOOL_ACK_BAD: [&str; 6] = [
    "{\"success\":2}",
    "{\"success\":\"yes\"}",
    "{\"success\":null}",
    "{\"success\":true}",
    "{\"response\":true}",
    "{}",
];
#[tokio::test]
async fn write_off_mutations_malformed_ack_is_outcome_unknown_once() {
    for op in ["createWriteOff", "updateWriteOff"] {
        for body in ID_ACK_BAD {
            let mock = MockServer::start(Arc::new(move |_| {
                let body = body.to_string();
                Box::pin(async move { Reply::ok(&body) })
            }))
            .await;
            let client = test_client(&mock, 2000);
            let e = call_mutation(&client, op).await.unwrap_err();
            assert!(e.is_outcome_unknown(), "{op} body {body}: {e:?}");
            assert_eq!(mock.recorded().len(), 1, "{op} body {body}");
        }
    }
    for body in BOOL_ACK_BAD {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, "deleteWriteOff").await.unwrap_err();
        assert!(e.is_outcome_unknown(), "deleteWriteOff body {body}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "deleteWriteOff body {body}");
    }
}
#[tokio::test]
async fn every_write_off_mutation_http200_flat_error_envelope_is_outcome_unknown() {
    for op in ALL_MUTATIONS {
        let mock = MockServer::start(Arc::new(|_| {
            Box::pin(async move { Reply::ok("{\"error\":34,\"message\":\"date is empty\"}") })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, op).await.unwrap_err();
        assert!(e.is_outcome_unknown(), "{op}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}
#[tokio::test]
async fn every_write_off_mutation_null_error_empty_body_is_outcome_unknown() {
    for op in ALL_MUTATIONS {
        let mock = MockServer::start(Arc::new(|_| {
            Box::pin(async move { Reply::ok("{\"error\":null,\"message\":null,\"field\":null}") })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, op).await.unwrap_err();
        assert!(e.is_outcome_unknown(), "{op}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}
