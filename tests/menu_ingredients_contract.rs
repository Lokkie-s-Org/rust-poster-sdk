mod common;
use common::*;
use poster_api_sdk::{
    CreateIngredientParams, CreateIngredientsParams, GetIngredientParams, GetIngredientsParams,
    PosterError, RemoveIngredientParams, UpdateIngredientParams, UpdateIngredientsParams,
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

const INGREDIENTS: &str = r#"{"response":[{"ingredient_id":12,"ingredient_name":"PROBE","ingredient_barcode":"4601","category_id":2,"ingredient_left":10,"limit_value":5,"time_notif":1700000000,"ingredient_unit":"kg","ingredient_weight":100,"ingredients_losses_clear":1,"ingredients_losses_cook":2,"ingredients_losses_fry":3,"ingredients_losses_stew":4,"ingredients_losses_bake":5,"ingredients_type":1,"partial_write_off":0,"prime_cost":100,"prime_cost_netto":90,"future_field":42},{"ingredient_id":"13","ingredient_name":"SECOND","category_id":"2","ingredient_left":"0","ingredient_unit":"p"}]}"#;

#[tokio::test]
async fn get_ingredients_with_id_1c_returns_typed_items() {
    let mock = MockServer::start(Arc::new(move |_| {
        let body = INGREDIENTS.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let items = client
        .menu_get_ingredients(&GetIngredientsParams { id_1c: Some(true) })
        .await
        .unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].ingredient_id, 12);
    assert_eq!(items[0].ingredient_left, Some(10));
    assert_eq!(items[0].prime_cost, Some(100));
    assert_eq!(items[1].ingredient_id, 13);
    assert_eq!(items[1].ingredient_left, Some(0));
    assert_eq!(
        items[0].extra.get("future_field"),
        Some(&serde_json::json!(42))
    );
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("GET", "/api/menu.getIngredients")
    );
    for want in ["format=json", "token=FAKE-TOKEN", "id_1c=true"] {
        assert!(
            recorded[0].query.contains(want),
            "query {} missing {want}",
            recorded[0].query
        );
    }
}

#[tokio::test]
async fn get_ingredients_omitted_flag_and_wrong_shape() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_get_ingredients(&GetIngredientsParams::default())
        .await
        .unwrap()
        .is_empty());
    assert!(!mock.recorded()[0].query.contains("id_1c="));

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .menu_get_ingredients(&GetIngredientsParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

const SINGLE_WITH_1C: &str = r#"{"response":{"ingredient_id":12,"ingredient_name":"PROBE","ingredient_barcode":"4601","category_id":2,"ingredient_left":10,"limit_value":5,"time_notif":1700000000,"ingredient_unit":"kg","ingredient_weight":100,"ingredients_losses_clear":1,"ingredients_losses_cook":2,"ingredients_losses_fry":3,"ingredients_losses_stew":4,"ingredients_losses_bake":5,"ingredients_type":1,"partial_write_off":0,"prime_cost":100,"prime_cost_netto":90,"id_1c":"GUID-1","delete":0,"hidden":1}}"#;

#[tokio::test]
async fn get_ingredient_with_1c_returns_single_and_query_encoding() {
    let mock = MockServer::start(Arc::new(move |_| {
        let body = SINGLE_WITH_1C.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let found = client
        .menu_get_ingredient(&GetIngredientParams {
            ingredient_id: Some(12),
            one_c: Some(true),
        })
        .await
        .unwrap();
    let ing = found.expect("ingredient present");
    assert_eq!(ing.ingredient_id, 12);
    assert_eq!(ing.id_1c.as_deref(), Some("GUID-1"));
    assert_eq!(ing.delete, Some(0));
    assert_eq!(ing.hidden, Some(1));
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("GET", "/api/menu.getIngredient")
    );
    for want in [
        "ingredient_id=12",
        "1c=true",
        "format=json",
        "token=FAKE-TOKEN",
    ] {
        assert!(
            recorded[0].query.contains(want),
            "query {} missing {want}",
            recorded[0].query
        );
    }
}

#[tokio::test]
async fn get_ingredient_without_1c_omits_optional_fields_and_missing_is_none() {
    let body = r#"{"response":{"ingredient_id":12,"ingredient_name":"PROBE","category_id":2,"ingredient_left":10,"ingredient_unit":"kg"}}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let ing = client
        .menu_get_ingredient(&GetIngredientParams {
            ingredient_id: Some(12),
            one_c: None,
        })
        .await
        .unwrap()
        .expect("ingredient present");
    assert_eq!(ing.id_1c, None);
    assert_eq!(ing.delete, None);
    assert_eq!(ing.hidden, None);
    assert!(!mock.recorded()[0].query.contains("1c="));

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":false}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_get_ingredient(&GetIngredientParams {
            ingredient_id: Some(999_999),
            one_c: None,
        })
        .await
        .unwrap()
        .is_none());

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .menu_get_ingredient(&GetIngredientParams {
                ingredient_id: Some(12),
                one_c: None,
            })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn create_ingredient_posts_object_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":23}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_create_ingredient(&CreateIngredientParams {
            ingredient_name: Some("PROBE-HCA143".into()),
            category_id: Some(0),
            type_: Some("kg".into()),
            weight_ingredient: Some(100),
            loss_clear: Some(1),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(id, 23);
    assert_post_request(&mock, 0, "/api/menu.createIngredient");
    let body = recorded_body(&mock, 0);
    assert!(body.is_object());
    assert_eq!(
        body,
        serde_json::json!({"ingredient_name":"PROBE-HCA143","category_id":0,"type":"kg","weight_ingredient":100,"loss_clear":1})
    );

    // String-typed id ack is tolerated by the shared parser.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":\"23\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .menu_create_ingredient(&CreateIngredientParams {
                ingredient_name: Some("PROBE-HCA143".into()),
                ..Default::default()
            })
            .await
            .unwrap(),
        23
    );
}

#[tokio::test]
async fn create_ingredients_posts_array_and_returns_id_array() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[20,\"21\"]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let ids = client
        .menu_create_ingredients(&CreateIngredientsParams {
            ingredients: vec![
                CreateIngredientParams {
                    ingredient_name: Some("PROBE-HCA143-B1".into()),
                    type_: Some("p".into()),
                    weight_ingredient: Some(10),
                    ..Default::default()
                },
                CreateIngredientParams {
                    ingredient_name: Some("PROBE-HCA143-B2".into()),
                    type_: Some("kg".into()),
                    ..Default::default()
                },
            ],
        })
        .await
        .unwrap();
    assert_eq!(ids, vec![20, 21]);
    assert_post_request(&mock, 0, "/api/menu.createIngredients");
    let body = recorded_body(&mock, 0);
    assert!(body.is_array());
    assert_eq!(
        body,
        serde_json::json!([
            {"ingredient_name":"PROBE-HCA143-B1","type":"p","weight_ingredient":10},
            {"ingredient_name":"PROBE-HCA143-B2","type":"kg"}
        ])
    );
}

#[tokio::test]
async fn update_ingredient_posts_id_object_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":23}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_update_ingredient(&UpdateIngredientParams {
            id: Some(23),
            ingredient_name: Some("PROBE-HCA143-UPD".into()),
            category_id: Some(0),
            type_: Some("kg".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(id, 23);
    assert_post_request(&mock, 0, "/api/menu.updateIngredient");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"id":23,"ingredient_name":"PROBE-HCA143-UPD","category_id":0,"type":"kg"})
    );
}

#[tokio::test]
async fn update_ingredients_posts_array_and_returns_id_array() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[20]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let ids = client
        .menu_update_ingredients(&UpdateIngredientsParams {
            ingredients: vec![UpdateIngredientParams {
                id: Some(20),
                ingredient_name: Some("PROBE-HCA143-B1-UPD".into()),
                type_: Some("p".into()),
                weight_ingredient: Some(20),
                ..Default::default()
            }],
        })
        .await
        .unwrap();
    assert_eq!(ids, vec![20]);
    assert_post_request(&mock, 0, "/api/menu.updateIngredients");
    let body = recorded_body(&mock, 0);
    assert!(body.is_array());
    assert_eq!(
        body,
        serde_json::json!([{"id":20,"ingredient_name":"PROBE-HCA143-B1-UPD","type":"p","weight_ingredient":20}])
    );
}

#[tokio::test]
async fn remove_ingredient_posts_ingredient_id_and_returns_boolean() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_remove_ingredient(&RemoveIngredientParams { ingredient_id: 20 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.removeIngredient");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"ingredient_id":20})
    );
}

async fn call_mutation(
    client: &poster_api_sdk::Client,
    op: &str,
) -> Result<serde_json::Value, PosterError> {
    match op {
        "createIngredients" => Ok(serde_json::json!(
            client
                .menu_create_ingredients(&CreateIngredientsParams {
                    ingredients: vec![CreateIngredientParams {
                        ingredient_name: Some("X".into()),
                        ..Default::default()
                    }],
                })
                .await?
        )),
        "createIngredient" => Ok(serde_json::json!(
            client
                .menu_create_ingredient(&CreateIngredientParams {
                    ingredient_name: Some("X".into()),
                    ..Default::default()
                })
                .await?
        )),
        "updateIngredients" => Ok(serde_json::json!(
            client
                .menu_update_ingredients(&UpdateIngredientsParams {
                    ingredients: vec![UpdateIngredientParams {
                        id: Some(20),
                        ..Default::default()
                    }],
                })
                .await?
        )),
        "updateIngredient" => Ok(serde_json::json!(
            client
                .menu_update_ingredient(&UpdateIngredientParams {
                    id: Some(20),
                    ..Default::default()
                })
                .await?
        )),
        "removeIngredient" => Ok(serde_json::json!(
            client
                .menu_remove_ingredient(&RemoveIngredientParams { ingredient_id: 20 })
                .await?
        )),
        _ => panic!("unknown op {op}"),
    }
}

const ALL_MUTATIONS: [&str; 5] = [
    "createIngredients",
    "createIngredient",
    "updateIngredients",
    "updateIngredient",
    "removeIngredient",
];

fn bad_acks(op: &str) -> Vec<&'static str> {
    let batch = matches!(op, "createIngredients" | "updateIngredients");
    let mut acks = vec![
        "{\"response\":{}}",
        "{\"response\":\"abc\"}",
        "{\"response\":\"true\"}",
        "{\"response\":null}",
    ];
    if batch {
        acks.push("{\"response\":20}");
        acks.push("{\"response\":[20, \"abc\"]}");
    } else {
        acks.push("{\"response\":[]}");
        acks.push("{\"response\":[20]}");
    }
    acks
}

#[tokio::test]
async fn every_mutation_malformed_ack_is_outcome_unknown_once() {
    for op in ALL_MUTATIONS {
        for body in bad_acks(op) {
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
            Box::pin(
                async move { Reply::ok("{\"error\":34,\"message\":\"ingredient_name is empty\"}") },
            )
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, op).await.unwrap_err();
        assert!(e.is_outcome_unknown(), "{op}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}
