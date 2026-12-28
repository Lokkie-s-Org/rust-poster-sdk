mod common;
use common::*;
use poster_api_sdk::{
    CreatePrepackParams, GetPrepackParams, GetPrepacksParams, PosterError, PrepackIngredient,
    RemovePrepackParams, UpdatePrepackParams,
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

fn elem(id: i64, brutto: i64, netto: i64) -> PrepackIngredient {
    PrepackIngredient {
        id: Some(id),
        type_: Some(1),
        brutto: Some(brutto),
        netto: Some(netto),
        lock: Some(0),
        clear: Some(0),
        cook: Some(0),
        fry: Some(0),
        stew: Some(0),
        bake: Some(0),
    }
}

const PREPACKS: &str = r#"{"response":[{"product_id":"4","ingredient_id":"0","product_name":"PROBE","cost":"6443","cost_netto":"6437","out":1490,"unit":"kg","product_production_description":"","ingredients":[{"structure_id":1,"ingredient_id":23,"structure_type":1}],"future_field":42},{"product_id":7,"ingredient_id":8,"product_name":"SECOND","cost":100,"out":"200","unit":"kg","ingredients":[]} ]}"#;

#[tokio::test]
async fn get_prepacks_with_1c_returns_typed_items() {
    let mock = MockServer::start(Arc::new(move |_| {
        let body = PREPACKS.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let items = client
        .menu_get_prepacks(&GetPrepacksParams { one_c: Some(true) })
        .await
        .unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].product_id, 4);
    assert_eq!(items[0].cost, Some(6443));
    assert_eq!(items[0].cost_netto, Some(6437));
    assert_eq!(items[0].out, Some(1490));
    assert_eq!(items[1].out, Some(200));
    assert_eq!(
        items[0].extra.get("future_field"),
        Some(&serde_json::json!(42))
    );
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("GET", "/api/menu.getPrepacks")
    );
    for want in ["format=json", "token=FAKE-TOKEN", "1c=true"] {
        assert!(
            recorded[0].query.contains(want),
            "query {} missing {want}",
            recorded[0].query
        );
    }
}

#[tokio::test]
async fn get_prepacks_omitted_1c_and_wrong_shape() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_get_prepacks(&GetPrepacksParams::default())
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
            .menu_get_prepacks(&GetPrepacksParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_prepack_returns_single_and_query_encoding() {
    let single = r#"{"response":{"product_id":"7","ingredient_id":"0","product_name":"PROBE","cost":"6443","cost_netto":"6437","out":"1490","unit":"kg","product_production_description":"","ingredients":[{"structure_id":"1","ingredient_id":"23"}]}}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let single = single.to_string();
        Box::pin(async move { Reply::ok(&single) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let found = client
        .menu_get_prepack(&GetPrepackParams {
            product_id: Some(7),
            one_c: Some(true),
        })
        .await
        .unwrap();
    assert_eq!(found.product_id, 7);
    assert_eq!(found.cost, Some(6443));
    assert_eq!(found.out, Some(1490));
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("GET", "/api/menu.getPrepack")
    );
    for want in ["product_id=7", "1c=true", "format=json", "token=FAKE-TOKEN"] {
        assert!(
            recorded[0].query.contains(want),
            "query {} missing {want}",
            recorded[0].query
        );
    }
}

#[tokio::test]
async fn get_prepack_nonexistent_is_flat_error_32_not_response_false() {
    // Live shape: HTTP 200, flat {"error":32,"message":"product_id is undefined"}.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":32,\"message\":\"product_id is undefined\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let err = client
        .menu_get_prepack(&GetPrepackParams {
            product_id: Some(999_999),
            one_c: None,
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
    assert_eq!(mock.recorded().len(), 1);
    assert!(!mock.recorded()[0].query.contains("1c="));

    // A `response: false` ack is not the live not-found shape and must not
    // be silently accepted as a missing record.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":false}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .menu_get_prepack(&GetPrepackParams {
                product_id: Some(999_999),
                one_c: None,
            })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn create_prepack_posts_singular_ingredient_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":7}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_create_prepack(&CreatePrepackParams {
            product_name: Some("PROBE-HCA142".into()),
            ingredient: Some(vec![elem(23, 1, 1)]),
            product_production_description: Some("mix".into()),
        })
        .await
        .unwrap();
    assert_eq!(id, 7);
    assert_post_request(&mock, 0, "/api/menu.createPrepack");
    let body = recorded_body(&mock, 0);
    assert_eq!(
        body,
        serde_json::json!({"product_name":"PROBE-HCA142","ingredient":[{"id":23,"type":1,"brutto":1,"netto":1,"lock":0,"clear":0,"cook":0,"fry":0,"stew":0,"bake":0}],"product_production_description":"mix"})
    );
    assert!(!body.as_object().unwrap().contains_key("ingredients"));

    // String-typed id ack is tolerated by the shared parser.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":\"7\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .menu_create_prepack(&CreatePrepackParams {
                product_name: Some("PROBE-HCA142".into()),
                ..Default::default()
            })
            .await
            .unwrap(),
        7
    );
}

#[tokio::test]
async fn update_prepack_posts_prepack_id_and_ingredient() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":7}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_update_prepack(&UpdatePrepackParams {
            prepack_id: Some(7),
            product_name: Some("PROBE-HCA142-UPD".into()),
            product_production_description: Some("mix2".into()),
            ingredient: Some(vec![elem(23, 2, 2)]),
        })
        .await
        .unwrap();
    assert_eq!(id, 7);
    assert_post_request(&mock, 0, "/api/menu.updatePrepack");
    let body = recorded_body(&mock, 0);
    assert_eq!(
        body,
        serde_json::json!({"prepack_id":7,"product_name":"PROBE-HCA142-UPD","product_production_description":"mix2","ingredient":[{"id":23,"type":1,"brutto":2,"netto":2,"lock":0,"clear":0,"cook":0,"fry":0,"stew":0,"bake":0}]})
    );
    assert!(!body.as_object().unwrap().contains_key("product_id"));
}

#[tokio::test]
async fn remove_prepack_posts_prepack_id_and_returns_boolean() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_remove_prepack(&RemovePrepackParams { prepack_id: 7 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.removePrepack");
    assert_eq!(recorded_body(&mock, 0), serde_json::json!({"prepack_id":7}));
}

async fn call_mutation(
    client: &poster_api_sdk::Client,
    op: &str,
) -> Result<serde_json::Value, PosterError> {
    match op {
        "createPrepack" => Ok(serde_json::json!(
            client
                .menu_create_prepack(&CreatePrepackParams {
                    product_name: Some("X".into()),
                    ..Default::default()
                })
                .await?
        )),
        "updatePrepack" => Ok(serde_json::json!(
            client
                .menu_update_prepack(&UpdatePrepackParams {
                    prepack_id: Some(7),
                    ..Default::default()
                })
                .await?
        )),
        "removePrepack" => Ok(serde_json::json!(
            client
                .menu_remove_prepack(&RemovePrepackParams { prepack_id: 7 })
                .await?
        )),
        _ => panic!("unknown op {op}"),
    }
}

const ALL_MUTATIONS: [&str; 3] = ["createPrepack", "updatePrepack", "removePrepack"];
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
            Box::pin(
                async move { Reply::ok("{\"error\":34,\"message\":\"product_name is empty\"}") },
            )
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, op).await.unwrap_err();
        assert!(e.is_outcome_unknown(), "{op}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}
