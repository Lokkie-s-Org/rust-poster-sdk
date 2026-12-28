mod common;
use common::*;
use poster_api_sdk::{
    CreateDishParams, CreateProductParams, DishIngredient, GetProductParams, GetProductsParams,
    PerSpotValue, PosterError, RecoverDishParams, RecoverProductParams, RemoveDishParams,
    RemoveProductParams, UpdateDishParams, UpdateProductParams,
};
use std::collections::BTreeMap;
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

const PRODUCTS: &str = r#"{"response":[{"product_id":"6","product_name":"PROBE","barcode":"4820","category_name":"Cat","unit":"p","cost":"100","cost_netto":"90","fiscal":"1","menu_category_id":"0","workshop":"1","nodiscount":"1","photo":"","photo_origin":"p.jpg","product_code":"SKU-1","sort_order":"3","tax_id":"1","product_tax_id":"0","type":"3","weight_flag":"0","color":"white","hidden":"0","ingredient_id":"23","master_id":"6","out":0,"different_spots_prices":"0","price":{"1":"55500"},"profit":{"1":55400},"spots":[{"spot_id":"1","price":"55500","profit":"55400","visible":"1"}],"future_field":42}]}"#;

#[tokio::test]
async fn get_products_end_to_end_with_params() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok(PRODUCTS) }))).await;
    let client = test_client(&mock, 2000);
    let items = client
        .menu_get_products(&GetProductsParams {
            category_id: Some(15),
            type_filter: Some("products".into()),
        })
        .await
        .unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].product_id, 6);
    assert_eq!(items[0].master_id, Some(6));
    assert_eq!(items[0].cost, Some(100));
    assert_eq!(
        items[0].price,
        Some(PerSpotValue::BySpot(BTreeMap::from([(
            "1".to_string(),
            55500
        )])))
    );
    assert_eq!(
        items[0].profit,
        Some(PerSpotValue::BySpot(BTreeMap::from([(
            "1".to_string(),
            55400
        )])))
    );
    assert_eq!(
        items[0].extra.get("future_field"),
        Some(&serde_json::json!(42))
    );
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("GET", "/api/menu.getProducts")
    );
    for want in [
        "format=json",
        "token=FAKE-TOKEN",
        "category_id=15",
        "type=products",
    ] {
        assert!(
            recorded[0].query.contains(want),
            "query {} missing {want}",
            recorded[0].query
        );
    }
}

#[tokio::test]
async fn get_products_omitted_params_and_wrong_shape() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_get_products(&GetProductsParams::default())
        .await
        .unwrap()
        .is_empty());
    assert!(!mock.recorded()[0].query.contains("category_id"));
    assert!(!mock.recorded()[0].query.contains("type="));

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .menu_get_products(&GetProductsParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_product_returns_some_and_false_is_none() {
    let single = r#"{"response":{"product_id":"6","product_name":"PROBE","master_id":"6","price":{"1":"55500"},"profit":{"1":"55400"},"spots":[],"cost":"100"}}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let single = single.to_string();
        Box::pin(async move { Reply::ok(&single) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let found = client
        .menu_get_product(&GetProductParams {
            product_id: Some(6),
        })
        .await
        .unwrap()
        .expect("found");
    assert_eq!(found.product_id, 6);
    assert_eq!(
        (
            mock.recorded()[0].method.as_str(),
            mock.recorded()[0].path.as_str()
        ),
        ("GET", "/api/menu.getProduct")
    );
    assert!(mock.recorded()[0].query.contains("product_id=6"));

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":false}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_get_product(&GetProductParams {
            product_id: Some(999_999)
        })
        .await
        .unwrap()
        .is_none());

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .menu_get_product(&GetProductParams {
                product_id: Some(1)
            })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn create_product_posts_scalar_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":\"42\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_create_product(&CreateProductParams {
            product_name: Some("PROBE-HCA141".into()),
            menu_category_id: Some(0),
            workshop: Some(1),
            weight_flag: Some(0),
            color: Some("white".into()),
            different_spots_prices: Some(0),
            modifications: Some(0),
            cost: Some(100),
            price: Some(PerSpotValue::scalar(100)),
            visible: Some(PerSpotValue::scalar(1)),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(id, 42);
    assert_post_request(&mock, 0, "/api/menu.createProduct");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"product_name":"PROBE-HCA141","menu_category_id":0,"workshop":1,"weight_flag":0,"color":"white","different_spots_prices":0,"modifications":0,"cost":100,"price":100,"visible":1})
    );
}

#[tokio::test]
async fn update_product_posts_id_and_per_spot_price() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":6}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_update_product(&UpdateProductParams {
            id: Some(6),
            product_name: Some("PROBE-HCA141-UPD".into()),
            workshop: Some(1),
            price: Some(PerSpotValue::by_spot(BTreeMap::from([
                ("1".to_string(), 3100),
                ("2".to_string(), 3200),
            ]))),
            visible: Some(PerSpotValue::scalar(1)),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(id, 6);
    assert_post_request(&mock, 0, "/api/menu.updateProduct");
    let body = recorded_body(&mock, 0);
    assert_eq!(
        body,
        serde_json::json!({"id":6,"product_name":"PROBE-HCA141-UPD","workshop":1,"price":{"1":3100,"2":3200},"visible":1})
    );
    assert!(!body.as_object().unwrap().contains_key("product_id"));
}

#[tokio::test]
async fn remove_product_posts_id_and_returns_boolean() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_remove_product(&RemoveProductParams { product_id: 6 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.removeProduct");
    assert_eq!(recorded_body(&mock, 0), serde_json::json!({"product_id":6}));
}

#[tokio::test]
async fn recover_product_uses_menu_category_id_wire_key() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_recover_product(&RecoverProductParams {
            product_id: 6,
            menu_category_id: 0,
            workshop: Some(1),
            tax_id: Some(0)
        })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.recoverProduct");
    let body = recorded_body(&mock, 0);
    assert_eq!(
        body,
        serde_json::json!({"product_id":6,"menu_category_id":0,"workshop":1,"tax_id":0})
    );
    assert!(!body.as_object().unwrap().contains_key("menu_category"));
}

fn dish_ingredient() -> DishIngredient {
    DishIngredient {
        id: Some(23),
        type_: Some(1),
        brutto: Some(1),
        netto: Some(1),
        lock: Some(1),
        clear: Some(0),
        cook: Some(0),
        fry: Some(0),
        stew: Some(0),
        bake: Some(0),
        ..Default::default()
    }
}

#[tokio::test]
async fn create_dish_posts_ingredient_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":8}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_create_dish(&CreateDishParams {
            product_name: Some("PROBE-HCA141-DISH".into()),
            menu_category_id: Some(0),
            workshop: Some(1),
            weight_flag: Some(0),
            product_color: Some("white".into()),
            nodiscount: Some(1),
            price: Some(PerSpotValue::scalar(100)),
            visible: Some(PerSpotValue::scalar(1)),
            ingredient: Some(vec![dish_ingredient()]),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(id, 8);
    assert_post_request(&mock, 0, "/api/menu.createDish");
    let body = recorded_body(&mock, 0);
    assert_eq!(body["workshop"], serde_json::json!(1));
    assert!(!body.as_object().unwrap().contains_key("workshop_id"));
    assert_eq!(body["ingredient"][0]["id"], serde_json::json!(23));
    assert_eq!(body["price"], serde_json::json!(100));
}

#[tokio::test]
async fn update_dish_posts_dish_id_and_per_spot_price() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":8}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client.menu_update_dish(&UpdateDishParams {
        dish_id: Some(8), product_name: Some("PROBE-HCA141-DISH-UPD".into()), workshop: Some(1),
        price: Some(PerSpotValue::by_spot(BTreeMap::from([("1".to_string(), 55)]))),
        visible: Some(PerSpotValue::by_spot(BTreeMap::from([("1".to_string(), 1), ("2".to_string(), 0)]))),
        ingredient: Some(vec![dish_ingredient()]),
        modificationgroup: Some(vec![serde_json::json!({"type":1,"minNum":1,"maxNum":1,"name":"G","modifications":[{"ingredientId":820,"type":1,"name":"M","brutto":1,"price":500}]})]),
        ..Default::default()
    }).await.unwrap();
    assert_eq!(id, 8);
    assert_post_request(&mock, 0, "/api/menu.updateDish");
    let body = recorded_body(&mock, 0);
    assert_eq!(body["dish_id"], serde_json::json!(8));
    assert_eq!(body["price"], serde_json::json!({"1":55}));
    assert_eq!(body["visible"], serde_json::json!({"1":1,"2":0}));
    assert_eq!(
        body["modificationgroup"][0]["modifications"][0]["price"],
        serde_json::json!(500)
    );
}

#[tokio::test]
async fn remove_and_recover_dish_bodies() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_remove_dish(&RemoveDishParams { dish_id: 8 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.removeDish");
    assert_eq!(recorded_body(&mock, 0), serde_json::json!({"dish_id":8}));

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_recover_dish(&RecoverDishParams {
            product_id: 8,
            menu_category_id: 0,
            workshop: Some(1),
            tax_id: Some(0)
        })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.recoverDish");
    let body = recorded_body(&mock, 0);
    assert_eq!(
        body,
        serde_json::json!({"product_id":8,"menu_category_id":0,"workshop":1,"tax_id":0})
    );
    assert!(!body.as_object().unwrap().contains_key("menu_category"));
}

async fn call_mutation(
    client: &poster_api_sdk::Client,
    op: &str,
) -> Result<serde_json::Value, PosterError> {
    match op {
        "createProduct" => Ok(serde_json::json!(
            client
                .menu_create_product(&CreateProductParams {
                    product_name: Some("X".into()),
                    ..Default::default()
                })
                .await?
        )),
        "updateProduct" => Ok(serde_json::json!(
            client
                .menu_update_product(&UpdateProductParams {
                    id: Some(6),
                    ..Default::default()
                })
                .await?
        )),
        "removeProduct" => Ok(serde_json::json!(
            client
                .menu_remove_product(&RemoveProductParams { product_id: 6 })
                .await?
        )),
        "recoverProduct" => Ok(serde_json::json!(
            client
                .menu_recover_product(&RecoverProductParams {
                    product_id: 6,
                    menu_category_id: 0,
                    workshop: None,
                    tax_id: None
                })
                .await?
        )),
        "createDish" => Ok(serde_json::json!(
            client
                .menu_create_dish(&CreateDishParams {
                    product_name: Some("X".into()),
                    ..Default::default()
                })
                .await?
        )),
        "updateDish" => Ok(serde_json::json!(
            client
                .menu_update_dish(&UpdateDishParams {
                    dish_id: Some(8),
                    ..Default::default()
                })
                .await?
        )),
        "removeDish" => Ok(serde_json::json!(
            client
                .menu_remove_dish(&RemoveDishParams { dish_id: 8 })
                .await?
        )),
        "recoverDish" => Ok(serde_json::json!(
            client
                .menu_recover_dish(&RecoverDishParams {
                    product_id: 8,
                    menu_category_id: 0,
                    workshop: None,
                    tax_id: None
                })
                .await?
        )),
        _ => panic!("unknown op {op}"),
    }
}

const ALL_MUTATIONS: [&str; 8] = [
    "createProduct",
    "updateProduct",
    "removeProduct",
    "recoverProduct",
    "createDish",
    "updateDish",
    "removeDish",
    "recoverDish",
];
const BAD_ACKS: [&str; 5] = [
    "{\"response\":{}}",
    "{\"response\":[]}",
    "{\"response\":\"abc\"}",
    "{\"response\":\"true\"}",
    "{\"response\":null}",
];

#[tokio::test]
async fn every_mutation_malformed_ack_is_outcome_unknown_once() {
    for op in ALL_MUTATIONS {
        for body in BAD_ACKS {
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
}

#[tokio::test]
async fn every_mutation_http200_flat_error_envelope_is_outcome_unknown() {
    for op in ALL_MUTATIONS {
        let mock = MockServer::start(Arc::new(|_| {
            Box::pin(async move { Reply::ok("{\"error\":34,\"message\":\"product_id is empty\"}") })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, op).await.unwrap_err();
        assert!(e.is_outcome_unknown(), "{op}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}
