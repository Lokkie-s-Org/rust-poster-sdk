mod common;
use common::*;
use poster_api_sdk::{
    CreateTransactionsParams, FinanceTransaction, GetTransactionParams, GetTransactionsParams,
    PosterError, RawNumber, UpdateTransactionsParams,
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

#[tokio::test]
async fn get_transactions_returns_string_shape_with_query_params() {
    let body = "{\"response\":[{\"transaction_id\":\"901\",\"account_id\":\"5\",\"user_id\":\"7\",\"category_id\":\"16\",\"type\":\"1\",\"amount\":\"10000\",\"balance\":\"25000\",\"date\":\"2026-12-24 10:00:00\",\"recipient_type\":\"1\",\"recipient_id\":\"9\",\"binding_type\":\"1\",\"binding_id\":\"3\",\"comment\":\"probe\",\"account_name\":\"Cash\",\"category_name\":\"Income\",\"currency_symbol\":\"UAH\",\"agreement_date\":\"2026-12-24 10:00:00\",\"supplier_name\":null}]}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let rows: Vec<FinanceTransaction> = client
        .finance_get_transactions(&GetTransactionsParams {
            account_id: Some(5),
            category_id: Some(16),
            type_: Some(1),
            account_type: Some("3".into()),
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
            pretty: None,
            timezone: Some("client".into()),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].transaction_id, 901);
    assert_eq!(rows[0].amount, Some(RawNumber::Integer(10000)));
    assert_eq!(rows[0].category_name.as_deref(), Some("Income"));
    assert_get_request(
        &mock,
        0,
        "/api/finance.getTransactions",
        &[
            "account_id=5",
            "category_id=16",
            "type=1",
            "account_type=3",
            "dateFrom=20261201",
            "dateTo=20261224",
            "timezone=client",
        ],
    );
    assert!(!mock.recorded()[0].query.contains("pretty="));
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_transactions_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .finance_get_transactions(&GetTransactionsParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_transaction_returns_numeric_shape() {
    let body = "{\"response\":{\"transaction_id\":902,\"account_id\":5,\"user_id\":7,\"category_id\":16,\"type\":1,\"amount\":10000,\"balance\":25000,\"date\":\"2026-12-24 10:00:00\",\"recipient_type\":1,\"recipient_id\":9,\"binding_type\":1,\"binding_id\":3,\"comment\":\"probe\",\"account_name\":\"Cash\",\"category_name\":\"Income\",\"currency_symbol\":\"UAH\",\"agreement_date\":\"2026-12-24 10:00:00\",\"supplier_name\":\"Acme\"}}";
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let tr = client
        .finance_get_transaction(&GetTransactionParams {
            transaction_id: Some(902),
        })
        .await
        .unwrap();
    assert_eq!(tr.transaction_id, 902);
    assert_eq!(tr.amount, Some(RawNumber::Integer(10000)));
    assert_eq!(tr.supplier_name.as_deref(), Some("Acme"));
    assert_get_request(
        &mock,
        0,
        "/api/finance.getTransaction",
        &["transaction_id=902"],
    );
}

#[tokio::test]
async fn get_transaction_flat_http_200_error_is_http_error() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":52,\"message\":\"date error\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    match client
        .finance_get_transaction(&GetTransactionParams {
            transaction_id: Some(99),
        })
        .await
    {
        Err(PosterError::Http { status, code, .. }) => {
            assert_eq!(status, 200);
            assert_eq!(code, Some(52));
        }
        other => panic!("expected Http error, got {other:?}"),
    }
}

#[tokio::test]
async fn create_transactions_posts_json_body_and_returns_bare_number_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":901}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .finance_create_transactions(&CreateTransactionsParams {
            id: None,
            type_: 1,
            category: "16".into(),
            user_id: Some(7),
            date: Some("2026-12-24 10:00:00".into()),
            comment: Some("PROBE-HCA158".into()),
            agreement_date: None,
            amount_from: None,
            account_from: None,
            amount_to: RawNumber::Integer(100),
            account_to: "5".into(),
        })
        .await
        .unwrap();
    assert_eq!(id, 901);
    assert_post_request(&mock, 0, "/api/finance.createTransactions");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"type": 1, "category": "16", "user_id": 7, "date": "2026-12-24 10:00:00", "comment": "PROBE-HCA158", "amount_to": 100, "account_to": "5"})
    );
}

#[tokio::test]
async fn create_transactions_malformed_ack_is_outcome_unknown() {
    for body in [
        "{\"response\":{}}",
        "{\"response\":\"abc\"}",
        "{\"response\":true}",
        "{\"response\":null}",
        "{}",
    ] {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        assert!(
            matches!(
                client
                    .finance_create_transactions(&CreateTransactionsParams {
                        type_: 1,
                        category: "16".into(),
                        amount_to: RawNumber::Integer(100),
                        account_to: "5".into(),
                        ..Default::default()
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn create_transactions_flat_http_200_error_is_outcome_unknown() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":52,\"message\":\"date error\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .finance_create_transactions(&CreateTransactionsParams {
                type_: 1,
                category: "16".into(),
                amount_to: RawNumber::Integer(100),
                account_to: "5".into(),
                ..Default::default()
            })
            .await,
        Err(PosterError::OutcomeUnknown { .. })
    ));
}

#[tokio::test]
async fn update_transactions_posts_json_body_and_returns_bare_number_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":902}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .finance_update_transactions(&UpdateTransactionsParams {
            transaction_id: 901,
            type_: Some(1),
            category: Some("16".into()),
            user_id: None,
            date: Some("2026-12-24 11:00:00".into()),
            comment: Some("updated".into()),
            agreement_date: None,
            amount_from: None,
            account_from: None,
            amount_to: Some(RawNumber::Integer(101)),
            account_to: Some("5".into()),
        })
        .await
        .unwrap();
    assert_eq!(id, 902);
    assert_post_request(&mock, 0, "/api/finance.updateTransactions");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"transaction_id": 901, "type": 1, "category": "16", "date": "2026-12-24 11:00:00", "comment": "updated", "amount_to": 101, "account_to": "5"})
    );
}

#[tokio::test]
async fn update_transactions_flat_http_200_error_is_outcome_unknown() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":52,\"message\":\"date error\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .finance_update_transactions(&UpdateTransactionsParams {
                transaction_id: 901,
                ..Default::default()
            })
            .await,
        Err(PosterError::OutcomeUnknown { .. })
    ));
}

#[tokio::test]
async fn update_transactions_malformed_ack_is_outcome_unknown() {
    for body in [
        "{\"response\":{}}",
        "{\"response\":\"abc\"}",
        "{\"response\":true}",
        "{}",
    ] {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        assert!(
            matches!(
                client
                    .finance_update_transactions(&UpdateTransactionsParams {
                        transaction_id: 901,
                        ..Default::default()
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}
