mod common;
use common::*;
use poster_api_sdk::{
    Client, CreateGroupParams, CreateLoyaltyRuleInput, CreateLoyaltyRulesParams, GetGroupParams,
    GetGroupsParams, GetLoyaltyRulesParams, GetPromotionParams, GetPromotionsParams, PosterError,
    RemoveGroupParams, RemoveLoyaltyRulesParams, RemovePromotionParams, UpdateGroupParams,
    UpdateLoyaltyRuleInput, UpdateLoyaltyRulesParams,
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

const GROUPS: &str = r#"{"response":[{"client_groups_id":"2","client_groups_name":"PROBE-GROUP","client_groups_discount":"0","loyalty_type":"1","birthday_bonus":"500","count_groups_clients":"3","use_ewallet":"1","delete":"0","extra_live":true}]}"#;

#[tokio::test]
async fn get_groups_returns_typed_items_without_extra_query() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok(GROUPS) }))).await;
    let client = test_client(&mock, 2000);
    let groups = client.clients_get_groups(&GetGroupsParams).await.unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].client_groups_id, 2);
    assert_eq!(groups[0].loyalty_type, Some(1));
    assert_eq!(
        groups[0].birthday_bonus,
        Some(poster_api_sdk::RawNumber::Integer(500))
    );
    assert_eq!(groups[0].deleted, Some(0));
    assert_eq!(
        groups[0].extra.get("extra_live"),
        Some(&serde_json::json!(true))
    );
    assert_get_request(&mock, 0, "/api/clients.getGroups", &[]);
    let stripped = mock.recorded()[0]
        .query
        .replace("format=json", "")
        .replace("token=FAKE-TOKEN", "");
    assert!(!stripped.contains('='), "unexpected params in {stripped}");
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_groups_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client.clients_get_groups(&GetGroupsParams).await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_group_returns_object_and_group_id_query() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{\"response\":{\"client_groups_id\":\"2\",\"client_groups_name\":\"PROBE-GROUP\",\"loyalty_type\":\"1\",\"delete\":\"0\"}}") }))).await;
    let client = test_client(&mock, 2000);
    let group = client
        .clients_get_group(&GetGroupParams { group_id: Some(2) })
        .await
        .unwrap();
    assert_eq!(group.client_groups_id, 2);
    assert_get_request(&mock, 0, "/api/clients.getGroup", &["group_id=2"]);
}

#[tokio::test]
async fn get_group_array_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[{\"client_groups_id\":2}]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .clients_get_group(&GetGroupParams { group_id: Some(2) })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn create_group_posts_body_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":2}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .clients_create_group(&CreateGroupParams {
            client_groups_name: Some("PROBE-GROUP".into()),
            loyalty_type: Some(1),
            client_groups_discount: Some(0),
            birthday_bonus: Some(0),
            use_ewallet: Some(1),
        })
        .await
        .unwrap();
    assert_eq!(id, 2);
    assert_post_request(&mock, 0, "/api/clients.createGroup");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"client_groups_name": "PROBE-GROUP", "loyalty_type": 1, "client_groups_discount": 0, "birthday_bonus": 0, "use_ewallet": 1})
    );

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":\"3\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .clients_create_group(&CreateGroupParams {
                client_groups_name: Some("PROBE-GROUP".into()),
                ..Default::default()
            })
            .await
            .unwrap(),
        3
    );
}

#[tokio::test]
async fn update_group_posts_body_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":\"2\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .clients_update_group(&UpdateGroupParams {
            client_groups_id: Some(2),
            client_groups_name: Some("PROBE-GROUP-UPD".into()),
            loyalty_type: Some(1),
            client_groups_discount: Some(0),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(id, 2);
    assert_post_request(&mock, 0, "/api/clients.updateGroup");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"client_groups_id": 2, "client_groups_name": "PROBE-GROUP-UPD", "loyalty_type": 1, "client_groups_discount": 0})
    );
}

#[tokio::test]
async fn remove_group_posts_group_id_and_returns_boolean() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .clients_remove_group(&RemoveGroupParams { group_id: 2 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/clients.removeGroup");
    assert_eq!(recorded_body(&mock, 0), serde_json::json!({"group_id": 2}));
}

#[tokio::test]
async fn get_promotions_returns_typed_items_and_promotion_id_query() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok(r#"{"response":[{"promotion_id":"13","name":"PROBE-PROMO","position":"1","accrual_bonuses":"0","auto_apply":"1","sum":"1000","price":250,"week_days":[1,0,1],"future_k":1}]}"#) }))).await;
    let client = test_client(&mock, 2000);
    let promos = client
        .clients_get_promotions(&GetPromotionsParams {
            promotion_id: Some(13),
        })
        .await
        .unwrap();
    assert_eq!(promos.len(), 1);
    assert_eq!(promos[0].promotion_id, Some(13));
    assert_eq!(
        promos[0].sum,
        Some(poster_api_sdk::RawNumber::Integer(1000))
    );
    assert_eq!(promos[0].extra.get("future_k"), Some(&serde_json::json!(1)));
    assert_get_request(&mock, 0, "/api/clients.getPromotions", &["promotion_id=13"]);
}

#[tokio::test]
async fn get_promotions_empty_array_and_wrong_shape() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .clients_get_promotions(&GetPromotionsParams::default())
        .await
        .unwrap()
        .is_empty());
    assert_get_request(&mock, 0, "/api/clients.getPromotions", &[]);

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .clients_get_promotions(&GetPromotionsParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_loyalty_rules_returns_typed_items_and_loyalty_type_query() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok(r#"{"response":[{"rule_id":"7","loyalty_type":"1","value":"1000","group_id":"2"}]}"#) }))).await;
    let client = test_client(&mock, 2000);
    let rules = client
        .clients_get_loyalty_rules(&GetLoyaltyRulesParams {
            loyalty_type: Some(1),
        })
        .await
        .unwrap();
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].rule_id, 7);
    assert_eq!(
        rules[0].value,
        Some(poster_api_sdk::RawNumber::Integer(1000))
    );
    assert_get_request(
        &mock,
        0,
        "/api/clients.getLoyaltyRules",
        &["loyalty_type=1"],
    );
}

#[tokio::test]
async fn get_loyalty_rules_empty_array() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .clients_get_loyalty_rules(&GetLoyaltyRulesParams::default())
        .await
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn create_loyalty_rules_posts_rules_and_returns_ids() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[7]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let ids = client
        .clients_create_loyalty_rules(&CreateLoyaltyRulesParams {
            rules: vec![CreateLoyaltyRuleInput {
                loyalty_type: Some(1),
                value: Some(1000),
                group_id: Some(2),
            }],
        })
        .await
        .unwrap();
    assert_eq!(ids, vec![7]);
    assert_post_request(&mock, 0, "/api/clients.createLoyaltyRules");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"rules": [{"loyalty_type": 1, "value": 1000, "group_id": 2}]})
    );
}

#[tokio::test]
async fn update_loyalty_rules_posts_rules_and_returns_boolean() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .clients_update_loyalty_rules(&UpdateLoyaltyRulesParams {
            rules: vec![UpdateLoyaltyRuleInput {
                rule_id: Some(7),
                value: Some(1200),
                group_id: Some(2)
            }],
        })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/clients.updateLoyaltyRules");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"rules": [{"rule_id": 7, "value": 1200, "group_id": 2}]})
    );
}

#[tokio::test]
async fn remove_loyalty_rules_posts_rule_ids_and_returns_boolean() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .clients_remove_loyalty_rules(&RemoveLoyaltyRulesParams { rule_ids: vec![7] })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/clients.removeLoyaltyRules");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"rule_ids": [7]})
    );
}

async fn call_mutation(client: &Client, op: &str) -> Result<serde_json::Value, PosterError> {
    match op {
        "createGroup" => Ok(serde_json::json!(
            client
                .clients_create_group(&CreateGroupParams {
                    client_groups_name: Some("PROBE-GROUP".into()),
                    loyalty_type: Some(1),
                    client_groups_discount: Some(0),
                    birthday_bonus: Some(0),
                    use_ewallet: Some(1),
                })
                .await?
        )),
        "updateGroup" => Ok(serde_json::json!(
            client
                .clients_update_group(&UpdateGroupParams {
                    client_groups_id: Some(2),
                    client_groups_name: Some("PROBE-UPD".into()),
                    ..Default::default()
                })
                .await?
        )),
        "removeGroup" => Ok(serde_json::json!(
            client
                .clients_remove_group(&RemoveGroupParams { group_id: 2 })
                .await?
        )),
        "createLoyaltyRules" => Ok(serde_json::json!(
            client
                .clients_create_loyalty_rules(&CreateLoyaltyRulesParams {
                    rules: vec![CreateLoyaltyRuleInput {
                        loyalty_type: Some(1),
                        value: Some(1000),
                        group_id: Some(2)
                    }],
                })
                .await?
        )),
        "updateLoyaltyRules" => Ok(serde_json::json!(
            client
                .clients_update_loyalty_rules(&UpdateLoyaltyRulesParams {
                    rules: vec![UpdateLoyaltyRuleInput {
                        rule_id: Some(7),
                        value: Some(1200),
                        group_id: Some(2)
                    }],
                })
                .await?
        )),
        "removeLoyaltyRules" => Ok(serde_json::json!(
            client
                .clients_remove_loyalty_rules(&RemoveLoyaltyRulesParams { rule_ids: vec![7] })
                .await?
        )),
        _ => panic!("unknown op {op}"),
    }
}

const ALL_MUTATIONS: [&str; 6] = [
    "createGroup",
    "updateGroup",
    "removeGroup",
    "createLoyaltyRules",
    "updateLoyaltyRules",
    "removeLoyaltyRules",
];

fn bad_acks_for(op: &str) -> Vec<&'static str> {
    match op {
        "createGroup" | "updateGroup" => vec![
            "{\"response\":{}}",
            "{\"response\":[]}",
            "{\"response\":\"abc\"}",
            "{\"response\":null}",
            "{}",
        ],
        "removeGroup" | "updateLoyaltyRules" | "removeLoyaltyRules" => vec![
            "{\"response\":{}}",
            "{\"response\":\"true\"}",
            "{\"response\":1}",
            "{\"response\":null}",
            "{}",
        ],
        "createLoyaltyRules" => vec![
            "{\"response\":{}}",
            "{\"response\":[1,\"x\"]}",
            "{\"response\":\"1\"}",
            "{\"response\":null}",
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
            Box::pin(async move { Reply::ok("{\"error\":34,\"message\":\"value is empty\"}") })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, op).await.unwrap_err();
        assert!(e.is_outcome_unknown(), "{op}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}

#[tokio::test]
async fn blocked_get_promotion_returns_mapped_error_with_zero_requests() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    let err = client
        .clients_get_promotion(&GetPromotionParams {
            promotion_id: Some(1),
        })
        .await
        .unwrap_err();
    match err {
        PosterError::Blocked { reason } => assert_eq!(reason, "Account has 0 promotions and there is no createPromotion endpoint, so no synthetic promotion can be created; invalid ids return error 32."),
        other => panic!("expected Blocked, got {other:?}"),
    }
    assert_eq!(mock.recorded().len(), 0);
}

#[tokio::test]
async fn blocked_remove_promotion_returns_mapped_error_with_zero_requests() {
    let mock = MockServer::start(Arc::new(|_| Box::pin(async move { Reply::ok("{}") }))).await;
    let client = test_client(&mock, 2000);
    let err = client
        .clients_remove_promotion(&RemovePromotionParams { promotion_id: 1 })
        .await
        .unwrap_err();
    match err {
        PosterError::Blocked { reason } => assert_eq!(reason, "No way to create a synthetic promotion, and removing a pre-existing promotion is irreversible; invalid-id probes return error 32."),
        other => panic!("expected Blocked, got {other:?}"),
    }
    assert_eq!(mock.recorded().len(), 0);
}
