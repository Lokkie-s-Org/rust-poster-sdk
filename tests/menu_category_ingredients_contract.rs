mod common;
use common::*;
use poster_api_sdk::{
    CreateCategoryIngredientsParams, GetCategoriesIngredientsParams, GetCategoryIngredientsParams,
    PosterError, RemoveCategoryIngredientsParams, UpdateCategoryIngredientsParams,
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

const LIST: &str = r#"{"response":[{"category_id":"2","name":"PROBE","id_1c":"GUID-1","future_field":42},{"category_id":3,"name":"SECOND"}]}"#;

#[tokio::test]
async fn get_categories_ingredients_with_1c_returns_typed_items() {
    let mock = MockServer::start(Arc::new(move |_| {
        let body = LIST.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let items = client
        .menu_get_categories_ingredients(&GetCategoriesIngredientsParams { one_c: Some(true) })
        .await
        .unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].category_id, 2);
    assert_eq!(items[0].name, "PROBE");
    assert_eq!(items[0].id_1c.as_deref(), Some("GUID-1"));
    assert_eq!(
        items[0].extra.get("future_field"),
        Some(&serde_json::json!(42))
    );
    assert_eq!(items[1].category_id, 3);
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("GET", "/api/menu.getCategoriesIngredients")
    );
    for want in ["1c=true", "format=json", "token=FAKE-TOKEN"] {
        assert!(
            recorded[0].query.contains(want),
            "query {} missing {want}",
            recorded[0].query
        );
    }
}

#[tokio::test]
async fn get_categories_ingredients_omitted_flag_and_wrong_shape() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_get_categories_ingredients(&GetCategoriesIngredientsParams::default())
        .await
        .unwrap()
        .is_empty());
    assert!(!mock.recorded()[0].query.contains("1c="));

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .menu_get_categories_ingredients(&GetCategoriesIngredientsParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_category_ingredients_returns_single_and_query_encoding() {
    let body = r#"{"response":{"category_id":"2","name":"PROBE","id_1c":"GUID-1"}}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let found = client
        .menu_get_category_ingredients(&GetCategoryIngredientsParams {
            category_id: Some(2),
            one_c: Some(true),
        })
        .await
        .unwrap()
        .expect("category present");
    assert_eq!(found.category_id, 2);
    assert_eq!(found.name, "PROBE");
    assert_eq!(found.id_1c.as_deref(), Some("GUID-1"));
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("GET", "/api/menu.getCategoryIngredients")
    );
    for want in [
        "category_id=2",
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
async fn get_category_ingredients_nonexistent_is_response_false_not_error() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":false}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_get_category_ingredients(&GetCategoryIngredientsParams {
            category_id: Some(999_999),
            one_c: None,
        })
        .await
        .unwrap()
        .is_none());
    assert!(!mock.recorded()[0].query.contains("1c="));

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .menu_get_category_ingredients(&GetCategoryIngredientsParams {
                category_id: Some(2),
                one_c: None,
            })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn create_category_ingredients_posts_name_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":2}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_create_category_ingredients(&CreateCategoryIngredientsParams {
            category_name: Some("PROBE-HCA144".into()),
        })
        .await
        .unwrap();
    assert_eq!(id, 2);
    assert_post_request(&mock, 0, "/api/menu.createCategoryIngredients");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"category_name": "PROBE-HCA144"})
    );

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":\"2\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .menu_create_category_ingredients(&CreateCategoryIngredientsParams {
                category_name: Some("PROBE-HCA144".into()),
            })
            .await
            .unwrap(),
        2
    );
}

#[tokio::test]
async fn update_category_ingredients_posts_id_and_name_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":2}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_update_category_ingredients(&UpdateCategoryIngredientsParams {
            category_id: Some(2),
            category_name: Some("PROBE-HCA144-UPD".into()),
        })
        .await
        .unwrap();
    assert_eq!(id, 2);
    assert_post_request(&mock, 0, "/api/menu.updateCategoryIngredients");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"category_id": 2, "category_name": "PROBE-HCA144-UPD"})
    );
}

#[tokio::test]
async fn remove_category_ingredients_posts_ids_and_parses_success_envelope() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":\"removed\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_remove_category_ingredients(&RemoveCategoryIngredientsParams {
            category_id: 2,
            with_ingredients: Some(0),
        })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.removeCategoryIngredients");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"category_id": 2, "with_ingredients": 0})
    );

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":\"removed\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_remove_category_ingredients(&RemoveCategoryIngredientsParams {
            category_id: 2,
            with_ingredients: None,
        })
        .await
        .unwrap());
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"category_id": 2})
    );
}

#[tokio::test]
async fn remove_category_ingredients_non_positive_ack_is_outcome_unknown_once() {
    for body in ["{\"success\":\"\"}", "{\"success\":\"error\"}"] {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let err = client
            .menu_remove_category_ingredients(&RemoveCategoryIngredientsParams {
                category_id: 2,
                with_ingredients: Some(0),
            })
            .await
            .unwrap_err();
        assert!(err.is_outcome_unknown(), "body {body}: {err:?}");
        assert_eq!(mock.recorded().len(), 1, "body {body}");
    }
}

async fn call_mutation(
    client: &poster_api_sdk::Client,
    op: &str,
) -> Result<serde_json::Value, PosterError> {
    match op {
        "createCategoryIngredients" => Ok(serde_json::json!(
            client
                .menu_create_category_ingredients(&CreateCategoryIngredientsParams {
                    category_name: Some("PROBE-HCA144".into()),
                })
                .await?
        )),
        "updateCategoryIngredients" => Ok(serde_json::json!(
            client
                .menu_update_category_ingredients(&UpdateCategoryIngredientsParams {
                    category_id: Some(2),
                    category_name: Some("PROBE-HCA144-UPD".into()),
                })
                .await?
        )),
        "removeCategoryIngredients" => Ok(serde_json::json!(
            client
                .menu_remove_category_ingredients(&RemoveCategoryIngredientsParams {
                    category_id: 2,
                    with_ingredients: Some(0),
                })
                .await?
        )),
        _ => panic!("unknown op {op}"),
    }
}

const ALL_MUTATIONS: [&str; 3] = [
    "createCategoryIngredients",
    "updateCategoryIngredients",
    "removeCategoryIngredients",
];

fn bad_acks(op: &str) -> Vec<&'static str> {
    if op == "removeCategoryIngredients" {
        vec![
            "{\"success\":null}",
            "{\"success\":1}",
            "{\"success\":true}",
            "{\"success\":[]}",
            "{\"response\":true}",
            "{\"response\":{}}",
            "{}",
        ]
    } else {
        vec![
            "{\"response\":{}}",
            "{\"response\":[]}",
            "{\"response\":\"abc\"}",
            "{\"response\":null}",
            "{}",
        ]
    }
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
                async move { Reply::ok("{\"error\":34,\"message\":\"category_name is empty\"}") },
            )
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, op).await.unwrap_err();
        assert!(e.is_outcome_unknown(), "{op}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}
