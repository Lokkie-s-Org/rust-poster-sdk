mod common;
use common::*;
use poster_api_sdk::{
    CreateManufactureParams, DeleteManufactureParams, GetManufactureParams, GetManufacturesParams,
    GetManufacturesWriteOffsParams, ManufactureProductInput, PosterError, RawNumber,
    UpdateManufactureParams,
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

fn product_input() -> ManufactureProductInput {
    ManufactureProductInput {
        id: Some(9),
        type_: Some(2),
        num: Some(1),
        ..Default::default()
    }
}

#[tokio::test]
async fn get_manufactures_returns_typed_string_shape_with_params() {
    let body = r#"{"response":[{"manufacture_id":"12","storage_name":"Main","storage_id":"3","user_id":"7","date":"2026-12-24","sum":"12345","products":[{"ingredient_id":"1","product_id":"9","product_name":"Dish","product_num":"1","type":"2","delete":"0","future":1}]}]}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let items = client
        .storage_get_manufactures(&GetManufacturesParams {
            num: Some(10),
            offset: Some(2),
        })
        .await
        .unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].manufacture_id, 12);
    assert_eq!(items[0].sum, Some(RawNumber::Integer(12345)));
    assert_eq!(
        items[0].products[0].product_num,
        Some(RawNumber::Integer(1))
    );
    assert_eq!(
        items[0].products[0].extra.get("future"),
        Some(&serde_json::json!(1))
    );
    assert_get_request(
        &mock,
        0,
        "/api/storage.getManufactures",
        &["num=10", "offset=2"],
    );
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_manufactures_omitted_params_and_empty_list() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":[]}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_get_manufactures(&GetManufacturesParams::default())
        .await
        .unwrap()
        .is_empty());
    let q = &mock.recorded()[0].query;
    assert!(!q.contains("num=") && !q.contains("offset="), "{q}");
}

#[tokio::test]
async fn get_manufactures_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":{}}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .storage_get_manufactures(&GetManufacturesParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_manufacture_returns_numeric_shape() {
    let body = r#"{"response":{"manufacture_id":13,"storage_name":"Main","storage_id":3,"user_id":7,"date":"2026-12-24","comment":"note","sum":"12.50","sum_netto":1100,"products":[{"product_id":9,"product_name":"Dish","product_num":"1","type":2,"delete":0}]}}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let m = client
        .storage_get_manufacture(&GetManufactureParams {
            manufacture_id: Some(13),
        })
        .await
        .unwrap();
    assert_eq!(m.manufacture_id, 13);
    assert_eq!(m.sum, Some(RawNumber::Raw(serde_json::json!("12.50"))));
    assert_eq!(m.sum_netto, Some(RawNumber::Integer(1100)));
    assert_get_request(
        &mock,
        0,
        "/api/storage.getManufacture",
        &["manufacture_id=13"],
    );
}

#[tokio::test]
async fn get_manufacture_nonexistent_is_flat_error_32_and_false_is_invalid() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(
            async move { Reply::ok(r#"{"error":32,"message":"manufacture_id is undefined"}"#) },
        )
    }))
    .await;
    let client = test_client(&mock, 2000);
    let err = client
        .storage_get_manufacture(&GetManufactureParams {
            manufacture_id: Some(999_999),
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

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":false}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .storage_get_manufacture(&GetManufactureParams {
                manufacture_id: Some(999_999),
            })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_manufactures_write_offs_returns_nested_shape() {
    let body = r#"{"response":{"count":1,"page":{"per_page":10,"page":1,"count":1},"data":[{"manufacture_id":12,"storage_id":3,"date":"2026-12-24","products":[{"product_id":9,"type":2,"num":1,"sum":1000,"sum_netto":"900","is_fiscal":0,"write_offs":[{"ingredient_id":1,"type":4,"weight":"0.5"}]}]}]}}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let w = client
        .storage_get_manufactures_write_offs(&GetManufacturesWriteOffsParams {
            date_from: Some("2026-12-24".into()),
            date_to: Some("2026-12-24".into()),
            per_page: Some(10),
            page: Some(1),
        })
        .await
        .unwrap();
    assert_eq!(w.count, Some(1));
    assert_eq!(w.page.as_ref().unwrap().per_page, Some(10));
    assert_eq!(
        w.data[0].products[0].write_offs[0].weight,
        Some(RawNumber::Raw(serde_json::json!("0.5")))
    );
    assert_get_request(
        &mock,
        0,
        "/api/storage.getManufacturesWriteOffs",
        &[
            "date_from=2026-12-24",
            "date_to=2026-12-24",
            "per_page=10",
            "page=1",
        ],
    );

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move {
            Reply::ok(
                r#"{"response":{"count":0,"page":{"per_page":100,"page":1,"count":0},"data":[]}}"#,
            )
        })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_get_manufactures_write_offs(&GetManufacturesWriteOffsParams::default())
        .await
        .unwrap()
        .data
        .is_empty());
}

#[tokio::test]
async fn get_manufactures_write_offs_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":[]}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .storage_get_manufactures_write_offs(&GetManufacturesWriteOffsParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn create_manufacture_posts_recorded_body_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":21}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .storage_create_manufacture(&CreateManufactureParams {
            date: Some("2026-12-24".into()),
            storage_id: Some(3),
            products: Some(vec![product_input()]),
        })
        .await
        .unwrap();
    assert_eq!(id, 21);
    assert_post_request(&mock, 0, "/api/storage.createManufacture");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"date":"2026-12-24","storage_id":3,"products":[{"id":9,"type":2,"num":1}]})
    );

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":"22"}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .storage_create_manufacture(&CreateManufactureParams {
                date: Some("2026-12-24".into()),
                storage_id: Some(3),
                products: Some(vec![product_input()]),
            })
            .await
            .unwrap(),
        22
    );
}

#[tokio::test]
async fn update_manufacture_posts_recorded_body_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":21}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .storage_update_manufacture(&UpdateManufactureParams {
            manufacture_id: Some(21),
            date: Some("2026-12-25".into()),
            storage_id: Some(3),
            products: Some(vec![product_input()]),
        })
        .await
        .unwrap();
    assert_eq!(id, 21);
    assert_post_request(&mock, 0, "/api/storage.updateManufacture");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"manufacture_id":21,"date":"2026-12-25","storage_id":3,"products":[{"id":9,"type":2,"num":1}]})
    );
}

#[tokio::test]
async fn delete_manufacture_posts_id_and_returns_bool() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":true}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_delete_manufacture(&DeleteManufactureParams { manufacture_id: 21 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/storage.deleteManufacture");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"manufacture_id":21})
    );

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":false}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(!client
        .storage_delete_manufacture(&DeleteManufactureParams { manufacture_id: 21 })
        .await
        .unwrap());
}

async fn call_mutation(
    client: &poster_api_sdk::Client,
    op: &str,
) -> Result<serde_json::Value, PosterError> {
    match op {
        "create" => Ok(serde_json::json!(
            client
                .storage_create_manufacture(&CreateManufactureParams {
                    date: Some("2026-12-24".into()),
                    storage_id: Some(3),
                    products: Some(vec![product_input()]),
                })
                .await?
        )),
        "update" => Ok(serde_json::json!(
            client
                .storage_update_manufacture(&UpdateManufactureParams {
                    manufacture_id: Some(21),
                    date: Some("2026-12-25".into()),
                    storage_id: Some(3),
                    products: Some(vec![product_input()]),
                })
                .await?
        )),
        "delete" => Ok(serde_json::json!(
            client
                .storage_delete_manufacture(&DeleteManufactureParams { manufacture_id: 21 })
                .await?
        )),
        _ => panic!("unknown op {op}"),
    }
}

const ALL_MUTATIONS: [&str; 3] = ["create", "update", "delete"];
const ID_ACK_BAD: [&str; 5] = [
    r#"{"response":{}}"#,
    r#"{"response":[]}"#,
    r#"{"response":"abc"}"#,
    r#"{"response":"true"}"#,
    r#"{"response":null}"#,
];
const BOOL_ACK_BAD: [&str; 4] = [
    r#"{"response":{}}"#,
    r#"{"response":1}"#,
    r#"{"response":"true"}"#,
    r#"{"response":null}"#,
];

#[tokio::test]
async fn manufacture_mutations_malformed_ack_is_outcome_unknown_once() {
    for op in ["create", "update"] {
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
        let e = call_mutation(&client, "delete").await.unwrap_err();
        assert!(e.is_outcome_unknown(), "delete body {body}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "delete body {body}");
    }
}

#[tokio::test]
async fn every_mutation_http200_flat_error_envelope_is_outcome_unknown() {
    for op in ALL_MUTATIONS {
        let mock = MockServer::start(Arc::new(|_| {
            Box::pin(async move { Reply::ok(r#"{"error":34,"message":"date is empty"}"#) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, op).await.unwrap_err();
        assert!(e.is_outcome_unknown(), "{op}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}

#[tokio::test]
async fn create_manufacture_null_error_empty_body_is_outcome_unknown() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"error":null,"message":null,"field":null}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let e = call_mutation(&client, "create").await.unwrap_err();
    assert!(e.is_outcome_unknown(), "{e:?}");
    assert_eq!(mock.recorded().len(), 1);
}
