mod common;
use common::*;
use poster_api_sdk::{
    CreateCategoryParams, GetCategoriesParams, GetCategoryParams, PosterError,
    RecoverCategoryParams, RemoveCategoryParams, UpdateCategoryParams,
};
use std::sync::Arc;

const CANNED: &str = r#"{"response":[{"category_id":"5","category_name":"Coffee","category_photo":"","parent_category":"0","category_color":"white","category_hidden":"0","sort_order":"3","fiscal":"1","nodiscount":"0","tax_id":"1","left":"2","right":"5","level":"1","category_tag":null,"category_photo_origin":"orig.jpg","visible":[{"x":1}]}]}"#;

#[tokio::test]
async fn get_categories_end_to_end_with_params() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok(CANNED) }))).await;
    let client = test_client(&mock, 2000);
    let cats = client
        .menu_get_categories(&GetCategoriesParams {
            fiscal: Some(0),
            id_1c: Some(true),
        })
        .await
        .unwrap();
    assert_eq!(cats.len(), 1);
    assert_eq!(cats[0].category_id, 5);
    assert_eq!(cats[0].fiscal, Some(1));
    assert_eq!(
        cats[0].extra.get("category_photo_origin").unwrap(),
        &serde_json::json!("orig.jpg")
    );
    let recorded = mock.recorded();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].method, "GET");
    assert_eq!(recorded[0].path, "/api/menu.getCategories");
    for want in ["format=json", "token=FAKE-TOKEN", "fiscal=0", "id_1c=true"] {
        assert!(
            recorded[0].query.contains(want),
            "query {} missing {want}",
            recorded[0].query
        );
    }
}

#[tokio::test]
async fn get_categories_omitted_params_not_sent() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_get_categories(&GetCategoriesParams::default())
        .await
        .unwrap()
        .is_empty());
    let q = &mock.recorded()[0].query;
    assert!(!q.contains("fiscal"), "{q}");
    assert!(!q.contains("id_1c"), "{q}");
}

#[tokio::test]
async fn error_envelope_is_rejection_and_redacted() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":10,\"message\":\"bad token FAKE-TOKEN\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let e = client
        .menu_get_categories(&GetCategoriesParams::default())
        .await
        .unwrap_err();
    assert!(matches!(&e, PosterError::Http { code: Some(10), .. }));
    assert!(!format!("{e:?} {e}").contains("FAKE-TOKEN"), "{e:?}");
}

#[tokio::test]
async fn wrong_success_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .menu_get_categories(&GetCategoriesParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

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

const SINGLE: &str = r#"{"response":{"category_id":5,"category_name":"Coffee","category_photo":"","parent_category":0,"category_color":"white","category_hidden":0,"sort_order":3,"fiscal":1,"nodiscount":0,"tax_id":1,"left":2,"right":5,"level":1,"category_tag":null,"visible":[{"spot_id":1,"visible":1}],"id_1c":"9"}}"#;

#[tokio::test]
async fn get_category_end_to_end_with_1c_flag() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok(SINGLE) }))).await;
    let client = test_client(&mock, 2000);
    let cat = client
        .menu_get_category(&GetCategoryParams {
            category_id: Some(5),
            one_c: Some(true),
        })
        .await
        .unwrap();
    assert_eq!(cat.category_id, 5);
    assert_eq!(cat.id_1c.as_deref(), Some("9"));
    let recorded = mock.recorded();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].method, "GET");
    assert_eq!(recorded[0].path, "/api/menu.getCategory");
    for want in [
        "format=json",
        "token=FAKE-TOKEN",
        "category_id=5",
        "1c=true",
    ] {
        assert!(
            recorded[0].query.contains(want),
            "query {} missing {want}",
            recorded[0].query
        );
    }
}

#[tokio::test]
async fn get_category_omitted_1c_not_sent_and_error_32_is_http() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(
            async move { Reply::ok("{\"error\":32,\"message\":\"category_id is undefined\"}") },
        )
    }))
    .await;
    let client = test_client(&mock, 2000);
    let e = client
        .menu_get_category(&GetCategoryParams {
            category_id: Some(999_999),
            one_c: None,
        })
        .await
        .unwrap_err();
    assert!(
        matches!(&e, PosterError::Http { code: Some(32), message: Some(m), .. } if m.contains("category_id is undefined")),
        "{e:?}"
    );
    assert!(
        !mock.recorded()[0].query.contains("1c="),
        "{}",
        mock.recorded()[0].query
    );
}

#[tokio::test]
async fn get_category_wrong_shape_is_invalid_response() {
    for body in ["{\"response\":[]}", "{\"response\":{}}"] {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        assert!(
            matches!(
                client
                    .menu_get_category(&GetCategoryParams {
                        category_id: Some(1),
                        one_c: None
                    })
                    .await,
                Err(PosterError::InvalidResponse { .. })
            ),
            "body {body}"
        );
    }
}

#[tokio::test]
async fn create_category_posts_json_body_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":42}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_create_category(&CreateCategoryParams {
            category_name: Some("PROBE-HCA140".into()),
            parent_category: Some(0),
            category_color: Some("yellow".into()),
            category_hidden: Some(0),
            tax_id: Some(0),
        })
        .await
        .unwrap();
    assert_eq!(id, 42);
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("POST", "/api/menu.createCategory")
    );
    assert!(
        recorded[0].query.contains("format=json") && recorded[0].query.contains("token=FAKE-TOKEN")
    );
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"category_name":"PROBE-HCA140","parent_category":0,"category_color":"yellow","category_hidden":0,"tax_id":0})
    );
}

#[tokio::test]
async fn create_category_rejection_and_null_ack() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move {
            Reply {
                status: 400,
                body: "{\"error\":34,\"message\":\"category_name is empty\"}".into(),
                headers: vec![],
                hang: None,
            }
        })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let e = client
        .menu_create_category(&CreateCategoryParams::default())
        .await
        .unwrap_err();
    assert!(
        matches!(&e, PosterError::Http { code: Some(34), .. }),
        "{e:?}"
    );
    assert_eq!(mock.recorded().len(), 1);

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":null}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let e = client
        .menu_create_category(&CreateCategoryParams {
            category_name: Some("X".into()),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(e.is_outcome_unknown(), "{e:?}");
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn update_category_posts_only_set_fields_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":\"5\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_update_category(&UpdateCategoryParams {
            category_id: Some(5),
            category_name: Some("PROBE-HCA140-UPD".into()),
            category_color: Some("red".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(id, 5);
    assert_post_request(&mock, 0, "/api/menu.updateCategory");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"category_id":5,"category_name":"PROBE-HCA140-UPD","category_color":"red"})
    );
}

#[tokio::test]
async fn remove_category_posts_id_and_returns_boolean() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_remove_category(&RemoveCategoryParams { category_id: 5 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.removeCategory");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"category_id":5})
    );

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":\"true\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let e = client
        .menu_remove_category(&RemoveCategoryParams { category_id: 5 })
        .await
        .unwrap_err();
    assert!(e.is_outcome_unknown(), "{e:?}");
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn recover_category_uses_category_id_wire_key() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_recover_category(&RecoverCategoryParams {
            category_id: 5,
            parent_category_id: Some(0)
        })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.recoverCategory");
    let body = recorded_body(&mock, 0);
    assert_eq!(
        body,
        serde_json::json!({"category_id":5,"parent_category_id":0})
    );
    assert!(!body.as_object().unwrap().contains_key("category"));

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_recover_category(&RecoverCategoryParams {
            category_id: 5,
            parent_category_id: None
        })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.recoverCategory");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"category_id":5})
    );
}

const BAD_ACKS: [&str; 4] = [
    "{\"response\":{}}",
    "{\"response\":[]}",
    "{\"response\":\"abc\"}",
    "{\"response\":\"true\"}",
];

#[tokio::test]
async fn create_category_malformed_ack_is_outcome_unknown_once() {
    for body in BAD_ACKS {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = client
            .menu_create_category(&CreateCategoryParams {
                category_name: Some("X".into()),
                ..Default::default()
            })
            .await
            .unwrap_err();
        assert!(e.is_outcome_unknown(), "body {body}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "body {body}");
    }
}

#[tokio::test]
async fn update_category_malformed_ack_is_outcome_unknown_once() {
    for body in BAD_ACKS {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = client
            .menu_update_category(&UpdateCategoryParams {
                category_id: Some(5),
                ..Default::default()
            })
            .await
            .unwrap_err();
        assert!(e.is_outcome_unknown(), "body {body}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "body {body}");
    }
}

#[tokio::test]
async fn remove_category_malformed_ack_is_outcome_unknown_once() {
    for body in BAD_ACKS {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = client
            .menu_remove_category(&RemoveCategoryParams { category_id: 5 })
            .await
            .unwrap_err();
        assert!(e.is_outcome_unknown(), "body {body}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "body {body}");
    }
}

#[tokio::test]
async fn recover_category_malformed_ack_is_outcome_unknown_once() {
    for body in BAD_ACKS {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = client
            .menu_recover_category(&RecoverCategoryParams {
                category_id: 5,
                parent_category_id: None,
            })
            .await
            .unwrap_err();
        assert!(e.is_outcome_unknown(), "body {body}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "body {body}");
    }
}

#[tokio::test]
async fn create_category_http_200_error_envelope_is_outcome_unknown() {
    // Live shape from the verified map: HTTP 200 with a flat error envelope
    // when `category_name` is empty.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":34,\"message\":\"category_name is empty\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let e = client
        .menu_create_category(&CreateCategoryParams::default())
        .await
        .unwrap_err();
    assert!(e.is_outcome_unknown(), "{e:?}");
    assert_eq!(mock.recorded().len(), 1);
    assert_post_request(&mock, 0, "/api/menu.createCategory");
    assert_eq!(recorded_body(&mock, 0), serde_json::json!({}));
}
