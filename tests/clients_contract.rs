mod common;
use common::*;
use poster_api_sdk::{
    ChangeClientBonusParams, ChangeClientPayedSumParams, CreateClientParams, CreateClientsParams,
    GetClientParams, GetClientsAccumulationsParams, GetClientsParams, GetClientsPrizesParams,
    GetFeedbacksStatsParams, PosterError, RemoveClientParams, RemoveClientsParams,
    Set1cClientIdEntry, Set1cClientIdParams, UpdateClientParams,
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
    for want in wants.iter().chain(&["format=json", "token=FAKE-TOKEN"]) {
        assert!(
            recorded.query.contains(want),
            "query {} missing {want}",
            recorded.query
        );
    }
}

const CLIENTS: &str = r#"{"response":[{"client_id":"42","firstname":"Probe","lastname":"Client","discount_per":"5","bonus":"1200","total_payed_sum":90000,"date_activale":"2026-12-24","phone":"+380000000000","client_sex":"1","delete":"0","ewallet":"250","extra_live":true},{"client_id":43,"firstname":"Second","bonus":0,"unknown_nested":[1,2]}]}"#;

#[tokio::test]
async fn get_clients_returns_typed_items_and_query_encoding() {
    let mock = MockServer::start(Arc::new(move |_| {
        let body = CLIENTS.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let items = client
        .clients_get_clients(&GetClientsParams {
            num: Some(5),
            offset: Some(0),
            group_id: Some(2),
            phone: Some("+380000000000".into()),
            birthday: Some("01-02".into()),
            client_id_only: Some(true),
            one_c: Some(true),
            order_by: Some("client_id".into()),
            sort: Some("asc".into()),
            loyalty_type: Some(1),
        })
        .await
        .unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].client_id, 42);
    assert_eq!(items[0].firstname.as_deref(), Some("Probe"));
    assert_eq!(
        items[0].bonus,
        Some(poster_api_sdk::RawNumber::Integer(1200))
    );
    assert_eq!(
        items[0].total_payed_sum,
        Some(poster_api_sdk::RawNumber::Integer(90000))
    );
    assert_eq!(items[0].deleted, Some(0));
    assert_eq!(
        items[0].extra.get("extra_live"),
        Some(&serde_json::json!(true))
    );
    assert_eq!(items[1].client_id, 43);
    assert_get_request(
        &mock,
        0,
        "/api/clients.getClients",
        &[
            "num=5",
            "offset=0",
            "group_id=2",
            "phone=%2B380000000000",
            "birthday=01-02",
            "client_id_only=true",
            "1c=true",
            "order_by=client_id",
            "sort=asc",
            "loyalty_type=1",
        ],
    );
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_clients_omitted_and_false_params_not_sent() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok(CLIENTS) }))).await;
    let client = test_client(&mock, 2000);
    assert!(client
        .clients_get_clients(&GetClientsParams {
            client_id_only: Some(false),
            one_c: Some(false),
            ..Default::default()
        })
        .await
        .is_ok());
    let q = &mock.recorded()[0].query;
    for absent in ["num=", "offset=", "client_id_only", "1c=", "sort="] {
        assert!(!q.contains(absent), "query {q} should not contain {absent}");
    }
}

#[tokio::test]
async fn get_clients_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .clients_get_clients(&GetClientsParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_client_returns_array_and_1c_query() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move {
            Reply::ok("{\"response\":[{\"client_id\":\"6\",\"firstname\":\"Probe\",\"id_1c\":\"EXT-6\"}]}")
        })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let items = client
        .clients_get_client(&GetClientParams {
            client_id: Some(6),
            one_c: Some(true),
        })
        .await
        .unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].client_id, 6);
    assert_eq!(items[0].id_1c.as_deref(), Some("EXT-6"));
    assert_get_request(
        &mock,
        0,
        "/api/clients.getClient",
        &["client_id=6", "1c=true"],
    );
}

#[tokio::test]
async fn get_client_object_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"client_id\":6}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .clients_get_client(&GetClientParams {
                client_id: Some(6),
                ..Default::default()
            })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_client_not_found_is_http_error_32_with_request_shape() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":32,\"message\":\"client not found\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let err = client
        .clients_get_client(&GetClientParams {
            client_id: Some(9999),
            ..Default::default()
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
    assert_get_request(&mock, 0, "/api/clients.getClient", &["client_id=9999"]);
}

#[tokio::test]
async fn create_client_posts_object_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":42}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .clients_create_client(&CreateClientParams {
            client_name: Some("PROBE-CLIENT".into()),
            client_groups_id_client: Some(1),
            client_sex: Some(0),
            bonus: Some(100),
            total_payed_sum: Some(2000),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(id, 42);
    assert_post_request(&mock, 0, "/api/clients.createClient");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({
            "client_name": "PROBE-CLIENT",
            "client_groups_id_client": 1,
            "client_sex": 0,
            "bonus": 100,
            "total_payed_sum": 2000
        })
    );

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":\"42\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .clients_create_client(&CreateClientParams {
                client_name: Some("PROBE-CLIENT".into()),
                client_groups_id_client: Some(1),
                ..Default::default()
            })
            .await
            .unwrap(),
        42
    );
}

#[tokio::test]
async fn create_clients_posts_array_and_returns_ids() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[44,45]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let ids = client
        .clients_create_clients(&CreateClientsParams {
            clients: vec![
                CreateClientParams {
                    client_name: Some("PROBE-A".into()),
                    client_groups_id_client: Some(1),
                    client_sex: Some(0),
                    ..Default::default()
                },
                CreateClientParams {
                    client_name: Some("PROBE-B".into()),
                    client_groups_id_client: Some(1),
                    ..Default::default()
                },
            ],
        })
        .await
        .unwrap();
    assert_eq!(ids, vec![44, 45]);
    assert_post_request(&mock, 0, "/api/clients.createClients");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!([
            {"client_name": "PROBE-A", "client_groups_id_client": 1, "client_sex": 0},
            {"client_name": "PROBE-B", "client_groups_id_client": 1}
        ])
    );
}

#[tokio::test]
async fn update_client_posts_client_id_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":4}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .clients_update_client(&UpdateClientParams {
                client_id: Some(4),
                comment: Some("PROBE-UPDATED".into()),
                ..Default::default()
            })
            .await
            .unwrap(),
        4
    );
    assert_post_request(&mock, 0, "/api/clients.updateClient");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"client_id": 4, "comment": "PROBE-UPDATED"})
    );
}

#[tokio::test]
async fn remove_client_posts_client_id_and_returns_boolean() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .clients_remove_client(&RemoveClientParams { client_id: 4 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/clients.removeClient");
    assert_eq!(recorded_body(&mock, 0), serde_json::json!({"client_id": 4}));
}

#[tokio::test]
async fn remove_clients_posts_ids_array_and_returns_removed_ids() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[6]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .clients_remove_clients(&RemoveClientsParams { ids: vec![6] })
            .await
            .unwrap(),
        vec![6]
    );
    assert_post_request(&mock, 0, "/api/clients.removeClients");
    let body = recorded_body(&mock, 0);
    assert_eq!(body, serde_json::json!({"ids": [6]}));
    assert!(!body.as_object().unwrap().contains_key("client_id"));
}

#[tokio::test]
async fn change_client_bonus_posts_signed_count_and_returns_new_balance() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":1201}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .clients_change_client_bonus(&ChangeClientBonusParams {
                client_id: 5,
                count: 1,
                block_webhook: Some(true),
            })
            .await
            .unwrap(),
        1201
    );
    assert_post_request(&mock, 0, "/api/clients.changeClientBonus");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"client_id": 5, "count": 1, "block_webhook": true})
    );
}

#[tokio::test]
async fn change_client_payed_sum_posts_signed_count_and_returns_new_total() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":90100}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .clients_change_client_payed_sum(&ChangeClientPayedSumParams {
                client_id: 4,
                count: 100,
                block_webhook: None,
            })
            .await
            .unwrap(),
        90100
    );
    assert_post_request(&mock, 0, "/api/clients.changeClientPayedSum");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"client_id": 4, "count": 100})
    );
}

#[tokio::test]
async fn set1c_client_id_posts_id_array_and_reads_success() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":1}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .clients_set_1c_client_id(&Set1cClientIdParams {
            entries: vec![Set1cClientIdEntry {
                client_id: 4,
                id_1c: "PROBE-1C".into(),
            }],
        })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/clients.set1cClientId");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"id": [{"client_id": 4, "id_1c": "PROBE-1C"}]})
    );
}

async fn call_mutation(
    client: &poster_api_sdk::Client,
    op: &str,
) -> Result<serde_json::Value, PosterError> {
    match op {
        "createClient" => Ok(serde_json::json!(
            client
                .clients_create_client(&CreateClientParams {
                    client_name: Some("PROBE".into()),
                    client_groups_id_client: Some(1),
                    ..Default::default()
                })
                .await?
        )),
        "createClients" => Ok(serde_json::json!(
            client
                .clients_create_clients(&CreateClientsParams {
                    clients: vec![CreateClientParams {
                        client_name: Some("PROBE".into()),
                        client_groups_id_client: Some(1),
                        ..Default::default()
                    }],
                })
                .await?
        )),
        "updateClient" => Ok(serde_json::json!(
            client
                .clients_update_client(&UpdateClientParams {
                    client_id: Some(4),
                    comment: Some("PROBE-UPD".into()),
                    ..Default::default()
                })
                .await?
        )),
        "removeClient" => Ok(serde_json::json!(
            client
                .clients_remove_client(&RemoveClientParams { client_id: 4 })
                .await?
        )),
        "removeClients" => Ok(serde_json::json!(
            client
                .clients_remove_clients(&RemoveClientsParams { ids: vec![6] })
                .await?
        )),
        "changeClientBonus" => Ok(serde_json::json!(
            client
                .clients_change_client_bonus(&ChangeClientBonusParams {
                    client_id: 5,
                    count: 1,
                    block_webhook: None,
                })
                .await?
        )),
        "changeClientPayedSum" => Ok(serde_json::json!(
            client
                .clients_change_client_payed_sum(&ChangeClientPayedSumParams {
                    client_id: 4,
                    count: 100,
                    block_webhook: None,
                })
                .await?
        )),
        "set1cClientId" => Ok(serde_json::json!(
            client
                .clients_set_1c_client_id(&Set1cClientIdParams {
                    entries: vec![Set1cClientIdEntry {
                        client_id: 4,
                        id_1c: "PROBE-1C".into(),
                    }],
                })
                .await?
        )),
        _ => panic!("unknown op {op}"),
    }
}

const ALL_MUTATIONS: [&str; 8] = [
    "createClient",
    "createClients",
    "updateClient",
    "removeClient",
    "removeClients",
    "changeClientBonus",
    "changeClientPayedSum",
    "set1cClientId",
];

fn bad_acks_for(op: &str) -> Vec<&'static str> {
    match op {
        "createClient" | "updateClient" | "changeClientBonus" | "changeClientPayedSum" => vec![
            "{\"response\":{}}",
            "{\"response\":[]}",
            "{\"response\":\"abc\"}",
            "{\"response\":null}",
            "{}",
        ],
        "removeClient" => vec![
            "{\"response\":{}}",
            "{\"response\":\"true\"}",
            "{\"response\":1}",
            "{\"response\":null}",
            "{}",
        ],
        "createClients" | "removeClients" => vec![
            "{\"response\":{}}",
            "{\"response\":[1,\"x\"]}",
            "{\"response\":\"1\"}",
            "{\"response\":null}",
            "{}",
        ],
        "set1cClientId" => vec![
            "{\"success\":\"x\"}",
            "{\"success\":true}",
            "{\"success\":2}",
            "{\"response\":true}",
            "{}",
        ],
        _ => unreachable!("{op}"),
    }
}

#[tokio::test]
async fn every_mutation_malformed_ack_is_outcome_unknown_once() {
    for op in ALL_MUTATIONS {
        for body in bad_acks_for(op) {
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
            Box::pin(async move { Reply::ok("{\"error\":34,\"message\":\"count is empty\"}") })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, op).await.unwrap_err();
        assert!(e.is_outcome_unknown(), "{op}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}

#[tokio::test]
async fn zero_count_rejection_and_discount_bonus_rejection_are_outcome_unknown() {
    // Server rejects count=0 with flat error 34 and bonus on a
    // discount-type client with flat error 141; mutations surface both
    // HTTP-200 error envelopes as OutcomeUnknown, never as success.
    for (op, body) in [
        (
            "changeClientBonus",
            "{\"error\":34,\"message\":\"count is empty\"}",
        ),
        (
            "changeClientPayedSum",
            "{\"error\":34,\"message\":\"count is empty\"}",
        ),
        (
            "changeClientBonus",
            "{\"error\":141,\"message\":\"Wrong loyalty type\"}",
        ),
    ] {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, op).await.unwrap_err();
        assert!(e.is_outcome_unknown(), "{op} body {body}: {e:?}");
        assert_eq!(mock.recorded().len(), 1);
    }
}

#[tokio::test]
async fn get_clients_accumulations_returns_typed_items_and_query_encoding() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move {
            Reply::ok(r#"{"response":[{"accumulation_product_id":"11","tr_product_id":12,"promotion_id":"3","client_id":42,"product_id":7,"status":"1","num":2,"product_sum":"1500","prize_product_id":9,"date_add":"2026-12-24 10:00:00","weight_flag":1,"future_field":true},{"accumulation_product_id":13,"status":2}]}"#)
        })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let items = client
        .clients_get_clients_accumulations(&GetClientsAccumulationsParams {
            num: Some(5),
            offset: Some(0),
        })
        .await
        .unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].accumulation_product_id, Some(11));
    assert_eq!(items[0].client_id, Some(42));
    assert_eq!(
        items[0].product_sum,
        Some(poster_api_sdk::RawNumber::Integer(1500))
    );
    assert_eq!(items[1].status, Some(2));
    assert_get_request(
        &mock,
        0,
        "/api/clients.getClientsAccumulations",
        &["num=5", "offset=0"],
    );
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_clients_accumulations_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .clients_get_clients_accumulations(&GetClientsAccumulationsParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_clients_prizes_returns_typed_items_and_prize_id_query() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move {
            Reply::ok(r#"{"response":[{"prize_product_id":"21","transaction_id":22,"promotion_id":"3","client_id":42,"status":"1","tr_product_id":23,"num":"1","date_accrual":"2026-12-24","master_id":"99","weight_flag":0,"bonus_products":[{"id":8}],"bonus_products_condition_value":"25","type":1,"id":31}]}"#)
        })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let items = client
        .clients_get_clients_prizes(&GetClientsPrizesParams { prize_id: Some(21) })
        .await
        .unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].prize_product_id, Some(21));
    assert_eq!(items[0].transaction_id, Some(22));
    assert_eq!(items[0].status, Some(1));
    assert_eq!(
        items[0].bonus_products_condition_value,
        Some(poster_api_sdk::RawNumber::Integer(25))
    );
    assert_get_request(&mock, 0, "/api/clients.getClientsPrizes", &["prize_id=21"]);
}

#[tokio::test]
async fn get_clients_prizes_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .clients_get_clients_prizes(&GetClientsPrizesParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_feedbacks_stats_uses_slash_route_and_bare_envelope() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"count\":7,\"averageRating\":null}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let stats = client
        .clients_get_feedbacks_stats(&GetFeedbacksStatsParams::default())
        .await
        .unwrap();
    assert_eq!(stats.count, Some(7));
    assert_eq!(stats.average_rating, None);
    assert_get_request(&mock, 0, "/api/feedbacks/stats", &[]);
    let recorded = &mock.recorded()[0];
    assert!(!recorded.path.contains("clients.getFeedbacksStats"));
    assert!(!recorded.query.contains("count="));
}

#[tokio::test]
async fn get_feedbacks_stats_tolerates_response_wrapped_object() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"count\":2,\"averageRating\":4.5}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let stats = client
        .clients_get_feedbacks_stats(&GetFeedbacksStatsParams::default())
        .await
        .unwrap();
    assert_eq!(stats.count, Some(2));
    assert_eq!(
        stats.average_rating,
        Some(poster_api_sdk::RawNumber::Raw(serde_json::json!(4.5)))
    );
}

#[tokio::test]
async fn get_feedbacks_stats_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[1]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .clients_get_feedbacks_stats(&GetFeedbacksStatsParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}
