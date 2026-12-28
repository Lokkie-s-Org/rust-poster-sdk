mod common;
use common::*;
use poster_api_sdk::{
    AddTransactionProductParams, ChangeClientParams, ChangeCommentParams,
    ChangeProductCommentParams, ChangeTransactionProductCountParams, CloseTransactionParams,
    CreateOrderParams, CreateOrderProductInput, CreateTransactionParams,
    GetTransactionDishCompositionParams, GetTransactionsListParams, GetTransactionsWriteOffsParams,
    PosterError, RawNumber, RemoveTransactionParams, RemoveTransactionProductParams,
    UpdateTransactionParams,
};
use std::sync::Arc;

const PAGE: &str = r#"{"count":1,"page":{"per_page":10,"page":1,"count":1},"data":[{"transaction_id":4,"table_id":0,"spot_id":1,"client_id":null,"sum":"10","payed_sum":"10","payed_cash":"10","payed_card":"0","payed_cert":"0","payed_bonus":"0","payed_third_party":"0","round_sum":"0","pay_type":1,"reason":0,"tip_sum":"0","bonus":0,"discount":0,"print_fiscal":null,"date_close":"2026-12-24 10:00:00","products":[{"product_id":3,"modification_id":0,"type":2,"workshop_id":1,"num":1,"product_sum":"10","payed_sum":"10","cert_sum":"0","bonus_sum":"0","bonus_accrual":"0","round_sum":"0","discount":0,"print_fiscal":0,"tax_id":1,"tax_value":20,"tax_type":1,"tax_fiscal":0,"tax_sum":"2"}]}]}"#;
const WRITE_OFFS_PAGE: &str = r#"{"count":0,"page":{"per_page":10,"page":1,"count":0},"data":[]}"#;
const COMPOSITION: &str = r#"{"transaction_id":6,"product_id":3,"modificator_id":0,"num":1,"ingredients":[{"ingredient_id":1,"type":1,"weight":6},{"ingredient_id":2,"type":2,"weight":3}]}"#;
const CREATED_ORDER: &str = r#"{"id":4,"status":1,"payType":0,"sum":10,"spotId":1,"tableId":0,"waiterId":0,"guestsCount":1,"serviceMode":3,"client":{},"comment":"PROBE-TXN","products":[{"id":1,"count":1,"price":10}],"delivery":{}}"#;

fn body(mock: &MockServer, index: usize) -> serde_json::Value {
    serde_json::from_slice(&mock.recorded()[index].body).expect("recorded JSON body")
}

fn assert_route(mock: &MockServer, method: &str, path: &str) {
    let recorded = mock.recorded();
    assert_eq!(recorded.len(), 1, "expected exactly one request");
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        (method, path)
    );
    for want in ["format=json", "token=FAKE-TOKEN"] {
        assert!(
            recorded[0].query.contains(want),
            "{} missing {want}",
            recorded[0].query
        );
    }
}

#[tokio::test]
async fn get_transactions_returns_page_and_encodes_query() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(&format!("{{\"response\":{PAGE}}}")) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let page = client
        .transactions_get_transactions(&GetTransactionsListParams {
            date_from: "2026-12-23".into(),
            date_to: "2026-12-24".into(),
            per_page: Some(10),
            page: Some(1),
        })
        .await
        .unwrap();
    assert_eq!(page.count, Some(1));
    assert_eq!(page.data[0].sum, Some(RawNumber::Integer(10)));
    assert_eq!(page.data[0].products.len(), 1);
    assert_route(&mock, "GET", "/api/transactions.getTransactions");
    for want in [
        "date_from=2026-12-23",
        "date_to=2026-12-24",
        "per_page=10",
        "page=1",
    ] {
        assert!(
            mock.recorded()[0].query.contains(want),
            "{}",
            mock.recorded()[0].query
        );
    }
}

#[tokio::test]
async fn get_transactions_flat_error_is_http() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":34,\"message\":\"date_from is empty\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let err = client
        .transactions_get_transactions(&GetTransactionsListParams {
            date_from: "2026-12-23".into(),
            date_to: "2026-12-24".into(),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            PosterError::Http {
                status: 200,
                code: Some(34),
                ..
            }
        ),
        "{err:?}"
    );
}

#[tokio::test]
async fn get_transactions_write_offs_returns_page() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(&format!("{{\"response\":{WRITE_OFFS_PAGE}}}")) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let page = client
        .transactions_get_transactions_write_offs(&GetTransactionsWriteOffsParams {
            date_from: "2026-12-23".into(),
            date_to: "2026-12-24".into(),
            per_page: Some(10),
            page: Some(1),
        })
        .await
        .unwrap();
    assert_eq!(page.count, Some(0));
    assert!(page.data.is_empty());
    assert_route(&mock, "GET", "/api/transactions.getTransactionsWriteOffs");
}

#[tokio::test]
async fn get_transaction_dish_composition_returns_ingredients() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(&format!("{{\"response\":{COMPOSITION}}}")) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let comp = client
        .transactions_get_transaction_dish_composition(&GetTransactionDishCompositionParams {
            transaction_id: 6,
            product_id: 3,
            modificator_id: Some(0),
        })
        .await
        .unwrap();
    assert_eq!(comp.ingredients.len(), 2);
    assert_eq!(comp.ingredients[0].weight, Some(RawNumber::Integer(6)));
    assert_route(
        &mock,
        "GET",
        "/api/transactions.getTransactionDishComposition",
    );
    for want in ["transaction_id=6", "product_id=3", "modificator_id=0"] {
        assert!(
            mock.recorded()[0].query.contains(want),
            "{}",
            mock.recorded()[0].query
        );
    }
}

#[tokio::test]
async fn get_transaction_dish_composition_unknown_id_is_http_32() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(
            async move { Reply::ok("{\"error\":32,\"message\":\"transaction_id is undefined\"}") },
        )
    }))
    .await;
    let client = test_client(&mock, 2000);
    let err = client
        .transactions_get_transaction_dish_composition(&GetTransactionDishCompositionParams {
            transaction_id: 999_999,
            product_id: 999_999,
            modificator_id: Some(0),
        })
        .await
        .unwrap_err();
    assert!(
        matches!(err, PosterError::Http { code: Some(32), .. }),
        "{err:?}"
    );
}

#[tokio::test]
async fn create_order_posts_to_rest_orders_path() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(&format!("{{\"response\":{CREATED_ORDER}}}")) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let order = client
        .transactions_create_order(&CreateOrderParams {
            spot_id: 1,
            guests_count: Some(1),
            service_mode: Some(3),
            auto_accept: Some(false),
            comment: Some("PROBE-TXN".into()),
            products: vec![CreateOrderProductInput {
                id: 1,
                count: RawNumber::Integer(1),
                price: None,
                modificator_id: None,
                modification: None,
                comment: None,
            }],
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(order.id, Some(4));
    assert_eq!(order.sum, Some(RawNumber::Integer(10)));
    assert_route(&mock, "POST", "/api/orders");
    assert_eq!(
        body(&mock, 0),
        serde_json::json!({"spotId": 1, "guestsCount": 1, "serviceMode": 3, "autoAccept": false, "comment": "PROBE-TXN", "products": [{"id": 1, "count": 1}]})
    );
}

#[tokio::test]
async fn create_transaction_decodes_string_tablet_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move {
            Reply::ok(
                "{\"response\":{\"transaction_id\":5,\"transaction_tablet_id\":\"1798141399215\"}}",
            )
        })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let created = client
        .transactions_create_transaction(&CreateTransactionParams {
            spot_id: 1,
            spot_tablet_id: 1,
            table_id: Some(0),
            user_id: 3,
            guests_count: Some(1),
            service_mode: Some(1),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(created.transaction_id, 5);
    assert_eq!(created.transaction_tablet_id, "1798141399215");
    assert_route(&mock, "POST", "/api/transactions.createTransaction");
    assert_eq!(
        body(&mock, 0),
        serde_json::json!({"spot_id": 1, "spot_tablet_id": 1, "table_id": 0, "user_id": 3, "guests_count": 1, "service_mode": 1})
    );
}

#[tokio::test]
async fn add_transaction_product_returns_product_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"transaction_product\":5}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .transactions_add_transaction_product(&AddTransactionProductParams {
            spot_id: 1,
            spot_tablet_id: 1,
            transaction_id: 4,
            product_id: 3,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(id, 5);
    assert_route(&mock, "POST", "/api/transactions.addTransactionProduct");
    assert_eq!(
        body(&mock, 0),
        serde_json::json!({"spot_id": 1, "spot_tablet_id": 1, "transaction_id": 4, "product_id": 3})
    );
}

#[tokio::test]
async fn change_transaction_product_count_accepts_err_code_zero() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"err_code\":0}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .transactions_change_transaction_product_count(&ChangeTransactionProductCountParams {
            spot_id: 1,
            spot_tablet_id: 1,
            transaction_id: 4,
            product_id: 3,
            count: RawNumber::Integer(2),
            modificator_id: None,
            modification: None,
            time: None,
            guest_number: None,
        })
        .await
        .unwrap());
    assert_route(
        &mock,
        "POST",
        "/api/transactions.changeTransactionProductCount",
    );
    assert_eq!(
        body(&mock, 0),
        serde_json::json!({"spot_id": 1, "spot_tablet_id": 1, "transaction_id": 4, "product_id": 3, "count": 2})
    );
}

#[tokio::test]
async fn remove_transaction_product_accepts_err_code_zero() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"err_code\":0}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .transactions_remove_transaction_product(&RemoveTransactionProductParams {
            spot_id: 1,
            spot_tablet_id: 1,
            transaction_id: 4,
            product_id: 3,
            ..Default::default()
        })
        .await
        .unwrap());
    assert_route(&mock, "POST", "/api/transactions.removeTransactionProduct");
}

#[tokio::test]
async fn change_client_accepts_err_code_zero() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"err_code\":0}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .transactions_change_client(&ChangeClientParams {
            spot_id: 1,
            spot_tablet_id: 1,
            transaction_id: 4,
            client_id: 3,
            ..Default::default()
        })
        .await
        .unwrap());
    assert_route(&mock, "POST", "/api/transactions.changeClient");
    assert_eq!(
        body(&mock, 0),
        serde_json::json!({"spot_id": 1, "spot_tablet_id": 1, "transaction_id": 4, "client_id": 3})
    );
}

#[tokio::test]
async fn change_comment_accepts_err_code_zero() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"err_code\":0}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .transactions_change_comment(&ChangeCommentParams {
            spot_id: 1,
            spot_tablet_id: 1,
            transaction_id: 4,
            comment: "PROBE-COMMENT".into(),
            ..Default::default()
        })
        .await
        .unwrap());
    assert_route(&mock, "POST", "/api/transactions.changeComment");
}

#[tokio::test]
async fn close_transaction_accepts_err_code_zero() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"err_code\":0}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .transactions_close_transaction(&CloseTransactionParams {
            spot_id: 1,
            spot_tablet_id: 1,
            transaction_id: 4,
            payed_cash: Some(RawNumber::Integer(10)),
            print_fiscal: Some(0),
            ..Default::default()
        })
        .await
        .unwrap());
    assert_route(&mock, "POST", "/api/transactions.closeTransaction");
    assert_eq!(
        body(&mock, 0),
        serde_json::json!({"spot_id": 1, "spot_tablet_id": 1, "transaction_id": 4, "payed_cash": 10, "print_fiscal": 0})
    );
}

#[tokio::test]
async fn remove_transaction_accepts_err_code_zero_without_spot_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"err_code\":0}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .transactions_remove_transaction(&RemoveTransactionParams {
            spot_tablet_id: 1,
            transaction_id: 4,
            user_id: Some(3),
            ..Default::default()
        })
        .await
        .unwrap());
    assert_route(&mock, "POST", "/api/transactions.removeTransaction");
    assert_eq!(
        body(&mock, 0),
        serde_json::json!({"spot_tablet_id": 1, "transaction_id": 4, "user_id": 3})
    );
}

#[tokio::test]
async fn update_transaction_accepts_error_code_key() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"error_code\":0}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .transactions_update_transaction(&UpdateTransactionParams {
            spot_id: 1,
            spot_tablet_id: 1,
            transaction_id: 4,
            comment: Some("PROBE-UPDATED".into()),
            ..Default::default()
        })
        .await
        .unwrap());
    assert_route(&mock, "POST", "/api/transactions.updateTransaction");
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"err_code\":0}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(
        matches!(
            client
                .transactions_update_transaction(&UpdateTransactionParams {
                    spot_id: 1,
                    spot_tablet_id: 1,
                    transaction_id: 4,
                    ..Default::default()
                })
                .await,
            Err(PosterError::OutcomeUnknown { .. })
        ),
        "err_code key must not satisfy updateTransaction"
    );
}

#[tokio::test]
async fn change_product_comment_posts_to_slash_path() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"err_code\":0}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .transactions_change_product_comment(&ChangeProductCommentParams {
            spot_id: 1,
            spot_tablet_id: 1,
            transaction_id: 4,
            product_id: 1,
            comment: "Without onion".into(),
            ..Default::default()
        })
        .await
        .unwrap());
    assert_route(&mock, "POST", "/api/transactions/changeProductComment");
    assert_eq!(
        body(&mock, 0),
        serde_json::json!({"spot_id": 1, "spot_tablet_id": 1, "transaction_id": 4, "product_id": 1, "comment": "Without onion"})
    );
}

async fn expect_outcome_unknown(op: &str, ack: &str) {
    let ack_owned = ack.to_string();
    let mock = MockServer::start(Arc::new(move |_| {
        let ack = ack_owned.clone();
        Box::pin(async move { Reply::ok(&ack) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let result = match op {
        "createOrder" => client
            .transactions_create_order(&CreateOrderParams {
                spot_id: 1,
                products: vec![CreateOrderProductInput {
                    id: 1,
                    count: RawNumber::Integer(1),
                    price: None,
                    modificator_id: None,
                    modification: None,
                    comment: None,
                }],
                ..Default::default()
            })
            .await
            .map(|_| ()),
        "createTransaction" => client
            .transactions_create_transaction(&CreateTransactionParams {
                spot_id: 1,
                spot_tablet_id: 1,
                user_id: 3,
                ..Default::default()
            })
            .await
            .map(|_| ()),
        "addTransactionProduct" => client
            .transactions_add_transaction_product(&AddTransactionProductParams {
                spot_id: 1,
                spot_tablet_id: 1,
                transaction_id: 4,
                product_id: 3,
                ..Default::default()
            })
            .await
            .map(|_| ()),
        "changeTransactionProductCount" => client
            .transactions_change_transaction_product_count(&ChangeTransactionProductCountParams {
                spot_id: 1,
                spot_tablet_id: 1,
                transaction_id: 4,
                product_id: 3,
                count: RawNumber::Integer(2),
                modificator_id: None,
                modification: None,
                time: None,
                guest_number: None,
            })
            .await
            .map(|_| ()),
        "removeTransactionProduct" => client
            .transactions_remove_transaction_product(&RemoveTransactionProductParams {
                spot_id: 1,
                spot_tablet_id: 1,
                transaction_id: 4,
                product_id: 3,
                ..Default::default()
            })
            .await
            .map(|_| ()),
        "changeClient" => client
            .transactions_change_client(&ChangeClientParams {
                spot_id: 1,
                spot_tablet_id: 1,
                transaction_id: 4,
                client_id: 3,
                ..Default::default()
            })
            .await
            .map(|_| ()),
        "changeComment" => client
            .transactions_change_comment(&ChangeCommentParams {
                spot_id: 1,
                spot_tablet_id: 1,
                transaction_id: 4,
                comment: "x".into(),
                ..Default::default()
            })
            .await
            .map(|_| ()),
        "closeTransaction" => client
            .transactions_close_transaction(&CloseTransactionParams {
                spot_id: 1,
                spot_tablet_id: 1,
                transaction_id: 4,
                ..Default::default()
            })
            .await
            .map(|_| ()),
        "removeTransaction" => client
            .transactions_remove_transaction(&RemoveTransactionParams {
                spot_tablet_id: 1,
                transaction_id: 4,
                ..Default::default()
            })
            .await
            .map(|_| ()),
        "updateTransaction" => client
            .transactions_update_transaction(&UpdateTransactionParams {
                spot_id: 1,
                spot_tablet_id: 1,
                transaction_id: 4,
                ..Default::default()
            })
            .await
            .map(|_| ()),
        "changeProductComment" => client
            .transactions_change_product_comment(&ChangeProductCommentParams {
                spot_id: 1,
                spot_tablet_id: 1,
                transaction_id: 4,
                product_id: 1,
                comment: "x".into(),
                ..Default::default()
            })
            .await
            .map(|_| ()),
        other => panic!("unknown op {other}"),
    };
    let want = format!("transactions.{op}");
    assert!(
        matches!(result, Err(PosterError::OutcomeUnknown { operation }) if operation == want.as_str()),
        "{op} ack {ack}: {result:?}"
    );
}

#[tokio::test]
async fn every_mutation_malformed_ack_is_outcome_unknown() {
    for op in [
        "createOrder",
        "createTransaction",
        "addTransactionProduct",
        "changeTransactionProductCount",
        "removeTransactionProduct",
        "changeClient",
        "changeComment",
        "closeTransaction",
        "removeTransaction",
        "updateTransaction",
        "changeProductComment",
    ] {
        for ack in [
            "{\"response\":\"ok\"}",
            "{\"response\":null}",
            "{}",
            "{\"response\":{\"err_code\":1}}",
        ] {
            expect_outcome_unknown(op, ack).await;
        }
    }
}

#[tokio::test]
async fn mutation_flat_error_envelope_is_outcome_unknown() {
    // HTTP 200 flat error for a mutation: execute_mutation maps a non-strict
    // rejection to OutcomeUnknown rather than a known Http error.
    expect_outcome_unknown(
        "closeTransaction",
        "{\"error\":34,\"message\":\"spot_id is empty\"}",
    )
    .await;
    expect_outcome_unknown(
        "changeClient",
        "{\"error\":32,\"message\":\"client_id is undefined\"}",
    )
    .await;
}
