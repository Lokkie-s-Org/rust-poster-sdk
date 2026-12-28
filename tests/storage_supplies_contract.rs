mod common;
use common::*;
use poster_api_sdk::{
    CreateSupplierParams, CreateSupplyParams, DeleteSupplyParams, GetSuppliersParams,
    GetSuppliesParams, GetSupplyIngredientsParams, GetSupplyParams, PosterError, RawNumber,
    Supplier, Supply, SupplyDetail, SupplyIngredientEntry, SupplyIngredientInput, SupplyInput,
    UpdateSupplyParams,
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
fn ingredient() -> SupplyIngredientInput {
    SupplyIngredientInput {
        id: Some(11),
        type_: Some(4),
        num: Some(RawNumber::Integer(1)),
        sum: Some(RawNumber::Integer(1)),
        ..Default::default()
    }
}
fn create_supply_params() -> CreateSupplyParams {
    CreateSupplyParams {
        supply: SupplyInput {
            date: Some("2026-12-24 12:00:00".into()),
            supplier_id: Some(8),
            storage_id: Some(3),
            supply_comment: Some("synthetic".into()),
            ..Default::default()
        },
        ingredient: Some(vec![ingredient()]),
    }
}
fn update_supply_params() -> UpdateSupplyParams {
    UpdateSupplyParams {
        supply: SupplyInput {
            supply_id: Some(46),
            date: Some("2026-12-25 12:00:00".into()),
            supplier_id: Some(8),
            storage_id: Some(3),
            ..Default::default()
        },
        ingredient: Some(vec![ingredient()]),
    }
}
#[tokio::test]
async fn get_supplies_returns_typed_string_shape_with_filters() {
    let body = "{\"response\":[{\"supply_id\":\"46\",\"storage_id\":\"3\",\"supplier_id\":\"8\",\"date\":\"2026-12-24\",\"account_id\":null,\"supply_sum\":\"12345\",\"supply_sum_netto\":\"11000\",\"supply_comment\":\"note\",\"storage_name\":\"Main\",\"supplier_name\":\"Supplier\",\"delete\":\"0\",\"future\":1}]}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let supplies: Vec<Supply> = client
        .storage_get_supplies(&GetSuppliesParams {
            date_from: Some("2026-12-01".into()),
            date_to: Some("2026-12-24".into()),
            limit: Some(10),
            offset: Some(2),
        })
        .await
        .unwrap();
    assert_eq!(supplies.len(), 1);
    assert_eq!(supplies[0].supply_id, 46);
    assert_eq!(supplies[0].supply_sum, Some(RawNumber::Integer(12345)));
    assert_eq!(supplies[0].account_id, None);
    assert_eq!(supplies[0].extra.get("future"), Some(&serde_json::json!(1)));
    assert_eq!(supplies[0].supply_comment.as_deref(), Some("note"));
    assert_get_request(
        &mock,
        0,
        "/api/storage.getSupplies",
        &[
            "dateFrom=2026-12-01",
            "dateTo=2026-12-24",
            "limit=10",
            "offset=2",
        ],
    );
    assert_eq!(mock.recorded().len(), 1);
}
#[tokio::test]
async fn get_supplies_omitted_params_numeric_shape_and_wrong_shape() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{\"response\":[{\"supply_id\":47,\"storage_id\":3,\"supplier_id\":8,\"supply_sum\":12345,\"delete\":1}]}") }))).await;
    let client = test_client(&mock, 2000);
    let supplies = client
        .storage_get_supplies(&GetSuppliesParams::default())
        .await
        .unwrap();
    assert_eq!(supplies[0].supply_id, 47);
    assert_eq!(supplies[0].deleted, Some(1));
    let q = &mock.recorded()[0].query;
    assert!(!q.contains("dateFrom=") && !q.contains("limit="), "{q}");
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .storage_get_supplies(&GetSuppliesParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}
#[tokio::test]
async fn get_supply_returns_detail_with_ingredients() {
    let body = "{\"response\":{\"supply_id\":\"46\",\"in_inventory\":\"1\",\"storage_id\":\"3\",\"supplier_id\":\"8\",\"date\":\"2026-12-24 12:00:00\",\"account_id\":\"2\",\"supply_sum\":\"12345\",\"supply_comment\":\"note\",\"storage_name\":\"Main\",\"supplier_name\":\"Supplier\",\"ingredients\":[{\"ingredient_id\":\"11\",\"product_id\":\"9\",\"supply_ingredient_num\":\"1\",\"supply_ingredient_sum\":\"12345\",\"ingredient_name\":\"Flour\",\"ingredient_unit\":\"kg\",\"pack_id\":\"2\",\"type\":4,\"ing_delete\":\"0\",\"tax_id\":\"3\"}]}}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let supply: SupplyDetail = client
        .storage_get_supply(&GetSupplyParams {
            supply_id: Some(46),
        })
        .await
        .unwrap();
    assert_eq!(supply.supply_id, 46);
    assert_eq!(supply.ingredients.len(), 1);
    assert_eq!(supply.supply_comment.as_deref(), Some("note"));
    assert_eq!(supply.ingredients[0].ingredient_id, Some(11));
    assert_get_request(&mock, 0, "/api/storage.getSupply", &["supply_id=46"]);
}
#[tokio::test]
async fn get_supply_deleted_is_error_32_and_missing_is_error_34() {
    for (code, label) in [(32, "supply_id is undefined"), (34, "supply_id is empty")] {
        let body = format!("{{\"error\":{code},\"message\":\"{label}\"}}");
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.clone();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let err = client
            .storage_get_supply(&GetSupplyParams {
                supply_id: Some(46),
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
            .storage_get_supply(&GetSupplyParams {
                supply_id: Some(46)
            })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}
#[tokio::test]
async fn get_supply_ingredients_returns_typed_rows_and_deleted_is_error_32() {
    let body = "{\"response\":[{\"ingredient_id\":\"11\",\"supply_ingredient_num\":\"2\",\"supply_ingredient_sum\":\"1000\",\"supply_ingredient_sum_netto\":\"900\",\"ingredient_name\":\"Flour\",\"ingredient_unit\":\"kg\",\"tax_id\":3}]}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let rows: Vec<SupplyIngredientEntry> = client
        .storage_get_supply_ingredients(&GetSupplyIngredientsParams {
            supply_id: Some(46),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].supply_ingredient_sum,
        Some(RawNumber::Integer(1000))
    );
    assert_get_request(
        &mock,
        0,
        "/api/storage.getSupplyIngredients",
        &["supply_id=46"],
    );
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":32,\"message\":\"supply_id is undefined\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let err = client
        .storage_get_supply_ingredients(&GetSupplyIngredientsParams {
            supply_id: Some(46),
        })
        .await
        .unwrap_err();
    assert!(
        matches!(
            &err,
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
async fn create_supply_posts_nested_body_and_returns_numeric_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":1,\"response\":46}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .storage_create_supply(&create_supply_params())
            .await
            .unwrap(),
        46
    );
    assert_post_request(&mock, 0, "/api/storage.createSupply");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"supply":{"date":"2026-12-24 12:00:00","supplier_id":8,"storage_id":3,"supply_comment":"synthetic"},"ingredient":[{"id":11,"type":4,"num":1,"sum":1}]})
    );
}
#[tokio::test]
async fn update_supply_posts_nested_body_and_returns_string_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":1,\"response\":\"46\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .storage_update_supply(&update_supply_params())
            .await
            .unwrap(),
        46
    );
    assert_post_request(&mock, 0, "/api/storage.updateSupply");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"supply":{"supply_id":46,"date":"2026-12-25 12:00:00","supplier_id":8,"storage_id":3},"ingredient":[{"id":11,"type":4,"num":1,"sum":1}]})
    );
}
#[tokio::test]
async fn delete_supply_posts_flat_id_and_maps_success_flag() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":1}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_delete_supply(&DeleteSupplyParams { supply_id: 46 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/storage.deleteSupply");
    assert_eq!(recorded_body(&mock, 0), serde_json::json!({"supply_id":46}));
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":0}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(!client
        .storage_delete_supply(&DeleteSupplyParams { supply_id: 46 })
        .await
        .unwrap());
}
#[tokio::test]
async fn get_suppliers_returns_typed_rows_with_id_1c() {
    let body = "{\"response\":[{\"supplier_id\":\"8\",\"supplier_name\":\"Supplier\",\"supplier_phone\":\"+380000000000\",\"supplier_adress\":\"Street 1\",\"supplier_comment\":\"note\",\"supplier_code\":\"12345678\",\"supplier_tin\":\"1234567890\",\"delete\":\"0\"}]}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let suppliers: Vec<Supplier> = client
        .storage_get_suppliers(&GetSuppliersParams { id_1c: Some(true) })
        .await
        .unwrap();
    assert_eq!(suppliers.len(), 1);
    assert_eq!(suppliers[0].supplier_code.as_deref(), Some("12345678"));
    assert_get_request(&mock, 0, "/api/storage.getSuppliers", &["id_1c=true"]);
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_get_suppliers(&GetSuppliersParams::default())
        .await
        .unwrap()
        .is_empty());
    assert!(!mock.recorded()[0].query.contains("id_1c="));
}
#[tokio::test]
async fn create_supplier_posts_flat_body_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":8}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .storage_create_supplier(&CreateSupplierParams {
            supplier_name: Some("PROBE-SUPPLIER".into()),
            supplier_adress: Some("Street 1".into()),
            supplier_phone: Some("+380000000000".into()),
            supplier_code: Some("12345678".into()),
            supplier_tin: Some("1234567890".into()),
            supplier_comment: Some("synthetic".into()),
        })
        .await
        .unwrap();
    assert_eq!(id, 8);
    assert_post_request(&mock, 0, "/api/storage.createSupplier");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"supplier_name":"PROBE-SUPPLIER","supplier_adress":"Street 1","supplier_phone":"+380000000000","supplier_code":"12345678","supplier_tin":"1234567890","supplier_comment":"synthetic"})
    );
}
async fn call_mutation(
    client: &poster_api_sdk::Client,
    op: &str,
) -> Result<serde_json::Value, PosterError> {
    match op {
        "createSupply" => Ok(serde_json::json!(
            client
                .storage_create_supply(&create_supply_params())
                .await?
        )),
        "updateSupply" => Ok(serde_json::json!(
            client
                .storage_update_supply(&update_supply_params())
                .await?
        )),
        "deleteSupply" => Ok(serde_json::json!(
            client
                .storage_delete_supply(&DeleteSupplyParams { supply_id: 46 })
                .await?
        )),
        "createSupplier" => Ok(serde_json::json!(
            client
                .storage_create_supplier(&CreateSupplierParams {
                    supplier_name: Some("PROBE-SUPPLIER".into()),
                    ..Default::default()
                })
                .await?
        )),
        _ => panic!("unknown op {op}"),
    }
}
const ALL_MUTATIONS: [&str; 4] = [
    "createSupply",
    "updateSupply",
    "deleteSupply",
    "createSupplier",
];
const ID_ACK_BAD: [&str; 6] = [
    "{\"success\":1}",
    "{\"success\":1,\"response\":{}}",
    "{\"success\":1,\"response\":\"abc\"}",
    "{\"success\":1,\"response\":null}",
    "{\"success\":0,\"response\":46}",
    "{\"success\":\"yes\",\"response\":46}",
];
const BOOL_ACK_BAD: [&str; 5] = [
    "{\"success\":2}",
    "{\"success\":\"yes\"}",
    "{\"success\":null}",
    "{\"response\":true}",
    "{}",
];
const SUPPLIER_ACK_BAD: [&str; 4] = [
    "{\"success\":1}",
    "{\"response\":{}}",
    "{\"response\":\"abc\"}",
    "{\"response\":null}",
];
#[tokio::test]
async fn supply_mutations_malformed_ack_is_outcome_unknown_once() {
    for op in ["createSupply", "updateSupply"] {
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
        let e = call_mutation(&client, "deleteSupply").await.unwrap_err();
        assert!(e.is_outcome_unknown(), "deleteSupply body {body}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "deleteSupply body {body}");
    }
    for body in SUPPLIER_ACK_BAD {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, "createSupplier").await.unwrap_err();
        assert!(e.is_outcome_unknown(), "createSupplier body {body}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "createSupplier body {body}");
    }
}
#[tokio::test]
async fn every_supply_mutation_http200_flat_error_envelope_is_outcome_unknown() {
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
async fn every_supply_mutation_null_error_empty_body_is_outcome_unknown() {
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
