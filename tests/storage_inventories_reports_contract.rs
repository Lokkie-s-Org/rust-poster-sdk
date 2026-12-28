mod common;
use common::*;
use poster_api_sdk::{
    GetInventoryIngredientsParams, GetReportMovementParams, GetStorageInventoriesParams,
    GetStorageLeftoversParams, PosterError, RawNumber, StorageLeftover,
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

async fn mock_ok(body: &str) -> MockServer {
    let body = body.to_string();
    MockServer::start(Arc::new(move |_| {
        let body = body.clone();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await
}

#[tokio::test]
async fn get_storage_inventories_returns_typed_rows_with_storage_id() {
    let mock = mock_ok(
        "{\"response\":[{\"inventory_id\":\"9\",\"storage_id\":\"4\",\"date_start\":\"2026-12-01 00:00:00\",\"date_end\":\"2026-12-24 00:00:00\",\"date_set\":\"0000-00-00 00:00:00\",\"date_inventory\":\"2026-12-24 10:00:00\",\"sum\":\"12345\",\"sum_netto\":1100,\"inventory_status\":\"1\"},{\"inventory_id\":10,\"storage_id\":4,\"date_start\":\"2026-11-01\",\"sum\":22000,\"inventory_status\":0}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .storage_get_storage_inventories(&GetStorageInventoriesParams {
            storage_id: Some(4),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].inventory_id, 9);
    assert_eq!(rows[0].sum, Some(RawNumber::Integer(12345)));
    assert_eq!(rows[0].inventory_status, Some(1));
    assert_eq!(rows[1].inventory_id, 10);
    assert_eq!(rows[1].inventory_status, Some(0));
    assert_get_request(
        &mock,
        0,
        "/api/storage.getStorageInventories",
        &["storage_id=4"],
    );
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_storage_inventories_empty_wrong_shape_and_missing_param_error() {
    let mock = mock_ok("{\"response\":[]}").await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_get_storage_inventories(&GetStorageInventoriesParams::default())
        .await
        .unwrap()
        .is_empty());
    assert!(!mock.recorded()[0].query.contains("storage_id="));

    let mock = mock_ok("{\"response\":{}}").await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .storage_get_storage_inventories(&GetStorageInventoriesParams {
                storage_id: Some(4),
            })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));

    let mock = mock_ok("{\"error\":34,\"message\":\"storage_id is empty\"}").await;
    let client = test_client(&mock, 2000);
    let err = client
        .storage_get_storage_inventories(&GetStorageInventoriesParams::default())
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
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_inventory_ingredients_returns_keyed_shape_with_charges() {
    let mock = mock_ok(
        "{\"response\":{\"ingredients\":{\"115\":{\"item_id\":\"11\",\"item\":\"Flour\",\"startrest\":10,\"income\":2,\"charges\":1,\"writeoff\":0,\"estimatedrest\":-1,\"primecost\":900,\"factrest\":\"9.5\",\"unit\":\"kg\"}},\"manufactures\":[],\"prepacks\":{\"930\":{\"product_id\":\"30\",\"product_name\":\"Dish\",\"count\":2,\"cost\":500}}}}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let parsed = client
        .storage_get_inventory_ingredients(&GetInventoryIngredientsParams {
            storage_id: Some(4),
            inventory_id: None,
        })
        .await
        .unwrap();
    assert_eq!(parsed.ingredients.len(), 1);
    assert_eq!(parsed.ingredients[0].charges, Some(RawNumber::Integer(1)));
    assert_eq!(
        parsed.ingredients[0].estimatedrest,
        Some(RawNumber::Integer(-1))
    );
    assert!(parsed.manufactures.is_empty());
    assert_eq!(parsed.prepacks.len(), 1);
    assert_get_request(
        &mock,
        0,
        "/api/storage.getInventoryIngredients",
        &["storage_id=4"],
    );
    assert!(!mock.recorded()[0].query.contains("inventory_id="));
}

#[tokio::test]
async fn get_inventory_ingredients_returns_array_shape_with_inventory_id() {
    let mock = mock_ok(
        "{\"response\":{\"ingredients\":[{\"item_id\":11,\"charges\":\"0.5\"}],\"manufactures\":[{\"manufacture_id\":1}],\"prepacks\":[]}}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let parsed = client
        .storage_get_inventory_ingredients(&GetInventoryIngredientsParams {
            storage_id: None,
            inventory_id: Some(9),
        })
        .await
        .unwrap();
    assert_eq!(parsed.ingredients.len(), 1);
    assert_eq!(
        parsed.ingredients[0].charges,
        Some(RawNumber::Raw(serde_json::json!("0.5")))
    );
    assert_eq!(parsed.manufactures.len(), 1);
    assert_get_request(
        &mock,
        0,
        "/api/storage.getInventoryIngredients",
        &["inventory_id=9"],
    );
    assert!(!mock.recorded()[0].query.contains("storage_id="));
}

#[tokio::test]
async fn get_inventory_ingredients_neither_param_maps_to_error_34_and_wrong_shapes_fail() {
    let mock = mock_ok("{\"error\":34,\"message\":\"inventory_id or storage_id is empty\"}").await;
    let client = test_client(&mock, 2000);
    let err = client
        .storage_get_inventory_ingredients(&GetInventoryIngredientsParams::default())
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

    for body in ["{\"response\":[]}", "{\"response\":{\"ingredients\":42}}"] {
        let mock = mock_ok(body).await;
        let client = test_client(&mock, 2000);
        assert!(
            matches!(
                client
                    .storage_get_inventory_ingredients(&GetInventoryIngredientsParams {
                        storage_id: Some(4),
                        inventory_id: None,
                    })
                    .await,
                Err(PosterError::InvalidResponse { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn get_storage_leftovers_global_shape_without_storage_id() {
    let mock = mock_ok(
        "{\"response\":[{\"ingredient_id\":\"11\",\"ingredient_name\":\"Flour\",\"ingredient_left\":\"10.5\",\"limit_value\":\"2\",\"ingredient_unit\":\"kg\",\"ingredients_type\":\"1\",\"prime_cost\":900,\"prime_cost_netto\":810,\"hidden\":\"0\"}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .storage_get_storage_leftovers(&GetStorageLeftoversParams::default())
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    match &rows[0] {
        StorageLeftover::Global(base) => {
            assert_eq!(base.ingredient_id, 11);
            assert_eq!(base.prime_cost, Some(RawNumber::Integer(900)));
            assert_eq!(
                base.ingredient_left,
                Some(RawNumber::Raw(serde_json::json!("10.5")))
            );
        }
        StorageLeftover::PerStorage { .. } => panic!("global request must parse as Global"),
    }
    assert_get_request(&mock, 0, "/api/storage.getStorageLeftovers", &[]);
    assert!(!mock.recorded()[0].query.contains("storage_id="));
}

#[tokio::test]
async fn get_storage_leftovers_per_storage_shape_with_storage_id() {
    let mock = mock_ok(
        "{\"response\":[{\"ingredient_id\":11,\"ingredient_name\":\"Flour\",\"ingredient_left\":20,\"ingredient_unit\":\"kg\",\"ingredients_type\":1,\"prime_cost\":\"900\",\"prime_cost_netto\":\"810\",\"storage_ingredient_left\":\"10.5\",\"storage_ingredient_sum\":9000,\"storage_ingredient_sum_netto\":\"8100\",\"hidden\":0}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .storage_get_storage_leftovers(&GetStorageLeftoversParams {
            storage_id: Some(4),
            type_: Some(4),
            category_id: Some(2),
            zero_leftovers: Some(true),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    match &rows[0] {
        StorageLeftover::PerStorage {
            base,
            storage_ingredient_left,
            storage_ingredient_sum_netto,
        } => {
            assert_eq!(base.prime_cost, Some(RawNumber::Integer(900)));
            assert_eq!(
                *storage_ingredient_left,
                Some(RawNumber::Raw(serde_json::json!("10.5")))
            );
            assert_eq!(
                *storage_ingredient_sum_netto,
                Some(RawNumber::Integer(8100))
            );
        }
        StorageLeftover::Global(_) => panic!("storage_id request must parse as PerStorage"),
    }
    assert_get_request(
        &mock,
        0,
        "/api/storage.getStorageLeftovers",
        &[
            "storage_id=4",
            "type=4",
            "category_id=2",
            "zero_leftovers=true",
        ],
    );
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_storage_leftovers_empty_wrong_shape_and_bad_row_fail() {
    let mock = mock_ok("{\"response\":[]}").await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_get_storage_leftovers(&GetStorageLeftoversParams {
            storage_id: Some(9999),
            ..Default::default()
        })
        .await
        .unwrap()
        .is_empty());

    for body in [
        "{\"response\":{}}",
        "{\"response\":[{\"ingredient_name\":\"Flour\"}]}",
    ] {
        let mock = mock_ok(body).await;
        let client = test_client(&mock, 2000);
        assert!(
            matches!(
                client
                    .storage_get_storage_leftovers(&GetStorageLeftoversParams::default())
                    .await,
                Err(PosterError::InvalidResponse { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn get_report_movement_returns_rows_keeping_float_costs_raw() {
    let mock = mock_ok(
        "{\"response\":[{\"ingredient_id\":\"11\",\"ingredient_name\":\"Flour\",\"cost_start\":0.9,\"cost_end\":\"1.10\",\"start\":10,\"income\":\"2.5\",\"write_offs\":1,\"end\":11.5}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .storage_get_report_movement(&GetReportMovementParams {
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
            storage_id: Some(4),
            type_: Some(1),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].cost_start,
        Some(RawNumber::Raw(serde_json::json!(0.9)))
    );
    assert_eq!(
        rows[0].cost_end,
        Some(RawNumber::Raw(serde_json::json!("1.10")))
    );
    assert_eq!(rows[0].start, Some(RawNumber::Integer(10)));
    assert_eq!(rows[0].write_offs, Some(RawNumber::Integer(1)));
    assert_get_request(
        &mock,
        0,
        "/api/storage.getReportMovement",
        &[
            "dateFrom=20261201",
            "dateTo=20261224",
            "storage_id=4",
            "type=1",
        ],
    );
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_report_movement_default_params_empty_and_wrong_shape() {
    let mock = mock_ok("{\"response\":[]}").await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_get_report_movement(&GetReportMovementParams::default())
        .await
        .unwrap()
        .is_empty());
    assert!(!mock.recorded()[0].query.contains("dateFrom="));

    let mock = mock_ok("{\"response\":{}}").await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .storage_get_report_movement(&GetReportMovementParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}
