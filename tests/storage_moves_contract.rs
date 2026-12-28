mod common;
use common::*;
use poster_api_sdk::{
    CreateMovingParams, DeleteMovingParams, GetMoveParams, GetMovesParams, Move,
    MovingIngredientInput, MovingInput, PosterError, RawNumber, UpdateMovingParams,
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

fn ingredient() -> MovingIngredientInput {
    MovingIngredientInput {
        id: Some(11),
        type_: Some(4),
        num: Some(RawNumber::Integer(1)),
        sum: Some(RawNumber::Integer(1)),
        ..Default::default()
    }
}

fn create_params() -> CreateMovingParams {
    CreateMovingParams {
        moving: MovingInput {
            date: Some("2026-12-24 12:00:00".into()),
            from_storage: Some(4),
            to_storage: Some(5),
            comment: Some("synthetic".into()),
            ..Default::default()
        },
        ingredient: Some(vec![ingredient()]),
    }
}

fn update_params() -> UpdateMovingParams {
    UpdateMovingParams {
        moving: MovingInput {
            moving_id: Some(42),
            date: Some("2026-12-25 12:00:00".into()),
            from_storage: Some(4),
            to_storage: Some(5),
            ..Default::default()
        },
        ingredient: Some(vec![ingredient()]),
    }
}

#[tokio::test]
async fn get_moves_returns_typed_string_shape_with_date_range() {
    let body = r#"{"response":[{"moving_id":"42","date":"2026-12-24 12:00:00","from_storage":"4","from_storage_name":"From","to_storage":"5","to_storage_name":"To","user_id":"7","user_name":"User","sum":"10.50","sum_netto":"1000","comment":"note","delete":"0","future":1,"ingredients":[{"link_id":"1","ingredient_id":"11","ingredient_num":"1","ingredient_sum":"10.50","ingredient_sum_netto":"1000","type":"4","packing_id":"2"}]}]}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let moves: Vec<Move> = client
        .storage_get_moves(&GetMovesParams {
            date_from: Some("2026-12-01".into()),
            date_to: Some("2026-12-24".into()),
        })
        .await
        .unwrap();
    assert_eq!(moves.len(), 1);
    assert_eq!(moves[0].moving_id, 42);
    assert_eq!(moves[0].from_storage, Some(4));
    assert_eq!(moves[0].to_storage, Some(5));
    assert_eq!(
        moves[0].sum,
        Some(RawNumber::Raw(serde_json::json!("10.50")))
    );
    assert_eq!(moves[0].extra.get("future"), Some(&serde_json::json!(1)));
    assert_eq!(moves[0].ingredients.len(), 1);
    assert_eq!(
        moves[0].ingredients[0].ingredient_sum,
        Some(RawNumber::Raw(serde_json::json!("10.50")))
    );
    assert_get_request(
        &mock,
        0,
        "/api/storage.getMoves",
        &["dateFrom=2026-12-01", "dateTo=2026-12-24"],
    );
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_moves_omitted_params_and_empty_list() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":[]}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_get_moves(&GetMovesParams::default())
        .await
        .unwrap()
        .is_empty());
    let q = &mock.recorded()[0].query;
    assert!(!q.contains("dateFrom=") && !q.contains("dateTo="), "{q}");
}

#[tokio::test]
async fn get_moves_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":{}}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client.storage_get_moves(&GetMovesParams::default()).await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_move_returns_single_element_array_shape() {
    let body = r#"{"response":[{"moving_id":42,"date":"2026-12-24 12:00:00","from_storage":4,"from_storage_name":"From","to_storage":5,"to_storage_name":"To","user_id":7,"user_name":"User","sum":2500,"sum_netto":2200,"ingredients":[{"link_id":1,"ingredient_id":11,"product_id":9,"ingredient_num":1,"ingredient_sum":2500,"ingredient_sum_netto":2200,"type":4,"write_off_id":3,"packing_id":2}]}]}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let moves = client
        .storage_get_move(&GetMoveParams {
            move_id: Some(42),
            timezone: Some("client".into()),
        })
        .await
        .unwrap();
    assert_eq!(moves.len(), 1);
    assert_eq!(moves[0].moving_id, 42);
    assert_eq!(moves[0].sum, Some(RawNumber::Integer(2500)));
    assert_eq!(moves[0].ingredients[0].write_off_id, Some(3));
    assert_get_request(
        &mock,
        0,
        "/api/storage.getMove",
        &["move_id=42", "timezone=client"],
    );
}

#[tokio::test]
async fn get_move_missing_and_nonexistent_are_flat_errors() {
    for (code, label) in [(34, "missing"), (32, "nonexistent")] {
        let body = format!(r#"{{"error":{code},"message":"{label}"}}"#);
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.clone();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let err = client
            .storage_get_move(&GetMoveParams {
                move_id: Some(999_999),
                ..Default::default()
            })
            .await
            .unwrap_err();
        assert!(
            matches!(&err, PosterError::Http { status: 200, code: Some(c), .. } if *c == code),
            "{err:?}"
        );
        assert_eq!(mock.recorded().len(), 1);
    }
}

#[tokio::test]
async fn get_move_bare_object_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":{"moving_id":42}}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .storage_get_move(&GetMoveParams {
                move_id: Some(42),
                ..Default::default()
            })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn create_moving_posts_nested_moving_body_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"success":1,"response":42}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .storage_create_moving(&create_params())
            .await
            .unwrap(),
        42
    );
    assert_post_request(&mock, 0, "/api/storage.createMoving");
    let sent = recorded_body(&mock, 0);
    assert_eq!(
        sent,
        serde_json::json!({"moving":{"date":"2026-12-24 12:00:00","from_storage":4,"to_storage":5,"comment":"synthetic"},"ingredient":[{"id":11,"type":4,"num":1,"sum":1}]})
    );
    assert!(!sent.to_string().contains("from_storage_id"));
    assert!(!sent.to_string().contains("to_storage_id"));

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"success":1,"response":"43"}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .storage_create_moving(&create_params())
            .await
            .unwrap(),
        43
    );
}

#[tokio::test]
async fn update_moving_posts_nested_moving_body_and_returns_string_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"success":1,"response":"42"}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .storage_update_moving(&update_params())
            .await
            .unwrap(),
        42
    );
    assert_post_request(&mock, 0, "/api/storage.updateMoving");
    let sent = recorded_body(&mock, 0);
    assert_eq!(
        sent,
        serde_json::json!({"moving":{"moving_id":42,"date":"2026-12-25 12:00:00","from_storage":4,"to_storage":5},"ingredient":[{"id":11,"type":4,"num":1,"sum":1}]})
    );
    assert!(!sent.to_string().contains("from_storage_id"));
    assert!(!sent.to_string().contains("to_storage_id"));
}

#[tokio::test]
async fn delete_moving_posts_id_and_maps_success_flag() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"success":1}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .storage_delete_moving(&DeleteMovingParams { moving_id: 42 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/storage.deleteMoving");
    assert_eq!(recorded_body(&mock, 0), serde_json::json!({"moving_id":42}));

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"success":0}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(!client
        .storage_delete_moving(&DeleteMovingParams { moving_id: 42 })
        .await
        .unwrap());
}

async fn call_mutation(
    client: &poster_api_sdk::Client,
    op: &str,
) -> Result<serde_json::Value, PosterError> {
    match op {
        "create" => Ok(serde_json::json!(
            client.storage_create_moving(&create_params()).await?
        )),
        "update" => Ok(serde_json::json!(
            client.storage_update_moving(&update_params()).await?
        )),
        "delete" => Ok(serde_json::json!(
            client
                .storage_delete_moving(&DeleteMovingParams { moving_id: 42 })
                .await?
        )),
        _ => panic!("unknown op {op}"),
    }
}

const ALL_MUTATIONS: [&str; 3] = ["create", "update", "delete"];
const ID_ACK_BAD: [&str; 6] = [
    r#"{"success":1}"#,
    r#"{"success":1,"response":{}}"#,
    r#"{"success":1,"response":"abc"}"#,
    r#"{"success":1,"response":null}"#,
    r#"{"success":0,"response":42}"#,
    r#"{"success":"yes","response":42}"#,
];
const BOOL_ACK_BAD: [&str; 5] = [
    r#"{"success":2}"#,
    r#"{"success":"yes"}"#,
    r#"{"success":null}"#,
    r#"{"response":true}"#,
    r#"{}"#,
];

#[tokio::test]
async fn moving_mutations_malformed_ack_is_outcome_unknown_once() {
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
async fn every_moving_mutation_http200_flat_error_envelope_is_outcome_unknown() {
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
async fn every_moving_mutation_null_error_empty_body_is_outcome_unknown() {
    for op in ALL_MUTATIONS {
        let mock = MockServer::start(Arc::new(|_| {
            Box::pin(async move { Reply::ok(r#"{"error":null,"message":null,"field":null}"#) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, op).await.unwrap_err();
        assert!(e.is_outcome_unknown(), "{op}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}
