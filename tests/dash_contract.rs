mod common;
use common::*;
use poster_api_sdk::{
    DashAnalytics, GetDashAnalyticsParams, GetDashCategoriesSalesParams, GetDashClientsSalesParams,
    GetDashPaymentsReportParams, GetDashProductsSalesParams, GetDashSpotsSalesParams,
    GetDashTransactionHistoryParams, GetDashTransactionParams, GetDashTransactionProductsParams,
    GetDashTransactionWriteoffsParams, GetDashTransactionsParams,
    GetDashTransactionsProductsParams, GetDashWaitersSalesParams, PosterError, RawNumber,
};
use std::sync::Arc;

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

async fn mock_with_body(body: &str) -> MockServer {
    let body = body.to_string();
    MockServer::start(Arc::new(move |_| {
        let body = body.clone();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await
}

#[tokio::test]
async fn get_transaction_returns_array_with_string_money() {
    let mock = mock_with_body(
        "{\"response\":[{\"transaction_id\":\"330660\",\"date_start\":\"1735000000\",\"status\":\"2\",\"payed_sum\":\"15000\",\"sum\":\"16000\",\"client_phone\":\"380000000000\",\"extra_live\":\"kept\"}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .dash_get_transaction(&GetDashTransactionParams {
            transaction_id: "330660".into(),
            include_products: Some(true),
            include_history: None,
            include_delivery: None,
            timezone: Some("client".into()),
            type_: None,
            id: None,
            status: Some(2),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].transaction_id, "330660");
    assert_eq!(rows[0].payed_sum, Some(RawNumber::Integer(15000)));
    assert_eq!(rows[0].extra["extra_live"], serde_json::json!("kept"));
    assert_get_request(
        &mock,
        0,
        "/api/dash.getTransaction",
        &[
            "transaction_id=330660",
            "include_products=true",
            "timezone=client",
            "status=2",
        ],
    );
    assert!(!mock.recorded()[0].query.contains("include_history="));
}

#[tokio::test]
async fn get_transactions_uses_camel_date_params_and_empty_array() {
    let mock = mock_with_body("{\"response\":[]}").await;
    let client = test_client(&mock, 2000);
    let rows = client
        .dash_get_transactions(&GetDashTransactionsParams {
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
            status: Some(0),
            include_products: None,
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(rows.is_empty());
    assert_get_request(
        &mock,
        0,
        "/api/dash.getTransactions",
        &["dateFrom=20261201", "dateTo=20261224", "status=0"],
    );
}

#[tokio::test]
async fn get_transaction_products_numeric_and_string_shapes() {
    let mock = mock_with_body(
        "{\"response\":[{\"product_id\":\"42\",\"product_name\":\"Soup\",\"num\":\"2\",\"fiscal\":1,\"payed_sum\":\"8000\",\"modificator_name\":null}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .dash_get_transaction_products(&GetDashTransactionProductsParams {
            transaction_id: "388678".into(),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].num, Some(RawNumber::Integer(2)));
    assert_eq!(rows[0].fiscal, Some(RawNumber::Integer(1)));
    assert_get_request(
        &mock,
        0,
        "/api/dash.getTransactionProducts",
        &["transaction_id=388678"],
    );
}

#[tokio::test]
async fn get_transactions_products_uses_transactions_id_param() {
    let mock = mock_with_body(
        "{\"response\":[{\"transaction_id\":388678,\"product_id\":42,\"product_name\":\"Soup\",\"modification_id\":0}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .dash_get_transactions_products(&GetDashTransactionsProductsParams {
            transactions_id: "1,2".into(),
        })
        .await
        .unwrap();
    assert_eq!(rows[0].transaction_id.as_deref(), Some("388678"));
    assert_get_request(
        &mock,
        0,
        "/api/dash.getTransactionsProducts",
        &["transactions_id=1%2C2"],
    );
}

#[tokio::test]
async fn get_transaction_history_returns_rows() {
    let mock = mock_with_body(
        "{\"response\":[{\"transaction_id\":\"388678\",\"type_history\":\"open\",\"time\":\"1735000000000\",\"value_text\":\"hello\"}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .dash_get_transaction_history(&GetDashTransactionHistoryParams {
            transaction_id: "388678".into(),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].type_history.as_deref(), Some("open"));
    assert_get_request(
        &mock,
        0,
        "/api/dash.getTransactionHistory",
        &["transaction_id=388678"],
    );
}

#[tokio::test]
async fn get_transaction_writeoffs_uses_lowercase_slug() {
    let mock = mock_with_body("{\"response\":[]}").await;
    let client = test_client(&mock, 2000);
    let rows = client
        .dash_get_transaction_writeoffs(&GetDashTransactionWriteoffsParams {
            transaction_id: "388678".into(),
        })
        .await
        .unwrap();
    assert!(rows.is_empty());
    assert_eq!(mock.recorded()[0].path, "/api/dash.getTransactionWriteoffs");
    assert!(!mock.recorded()[0].path.contains("WriteOffs"));
}

#[tokio::test]
async fn get_analytics_default_object_envelope() {
    let mock = mock_with_body(
        "{\"response\":{\"data\":[100,200],\"data_hourly\":[1],\"data_weekday\":[10],\"counters\":{\"revenue\":300,\"transactions\":\"2\"}}}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let analytics = client
        .dash_get_analytics(&GetDashAnalyticsParams::default())
        .await
        .unwrap();
    assert!(matches!(analytics, DashAnalytics::Summary(_)));
    assert_get_request(&mock, 0, "/api/dash.getAnalytics", &[]);
}

#[tokio::test]
async fn get_analytics_waiters_array_envelope() {
    let mock = mock_with_body(
        "{\"response\":[{\"user_id\":\"7\",\"name\":\"Waiter\",\"revenue\":\"9000\"}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let analytics = client
        .dash_get_analytics(&GetDashAnalyticsParams {
            type_: Some("waiters".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    match analytics {
        DashAnalytics::Rows(rows) => {
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].revenue, Some(RawNumber::Integer(9000)));
        }
        DashAnalytics::Summary(_) => panic!("expected rows array for type=waiters"),
    }
    assert_get_request(&mock, 0, "/api/dash.getAnalytics", &["type=waiters"]);
}

#[tokio::test]
async fn get_products_sales_empty_array_and_snake_date_params() {
    let mock = mock_with_body("{\"response\":[]}").await;
    let client = test_client(&mock, 2000);
    let rows = client
        .dash_get_products_sales(&GetDashProductsSalesParams {
            spot_id: Some(4),
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
        })
        .await
        .unwrap();
    assert!(rows.is_empty());
    assert_get_request(
        &mock,
        0,
        "/api/dash.getProductsSales",
        &["spot_id=4", "date_from=20261201", "date_to=20261224"],
    );
}

#[tokio::test]
async fn sales_reports_empty_arrays() {
    let mock = mock_with_body("{\"response\":[]}").await;
    let client = test_client(&mock, 2000);
    assert!(client
        .dash_get_categories_sales(&GetDashCategoriesSalesParams {
            date_from: Some("20261201".into()),
            ..Default::default()
        })
        .await
        .unwrap()
        .is_empty());
    assert!(client
        .dash_get_clients_sales(&GetDashClientsSalesParams::default())
        .await
        .unwrap()
        .is_empty());
    assert!(client
        .dash_get_waiters_sales(&GetDashWaitersSalesParams::default())
        .await
        .unwrap()
        .is_empty());
    assert_eq!(mock.recorded().len(), 3);
    assert_eq!(mock.recorded()[0].path, "/api/dash.getCategoriesSales");
    assert_eq!(mock.recorded()[1].path, "/api/dash.getClientsSales");
    assert_eq!(mock.recorded()[2].path, "/api/dash.getWaitersSales");
}

#[tokio::test]
async fn sales_reports_parse_numeric_rows() {
    let mock = mock_with_body(
        "{\"response\":[{\"category_id\":\"11\",\"category_name\":\"Mains\",\"revenue\":1200,\"profit\":\"300\"}]}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let rows = client
        .dash_get_categories_sales(&GetDashCategoriesSalesParams::default())
        .await
        .unwrap();
    assert_eq!(rows[0].revenue, Some(RawNumber::Integer(1200)));
    assert_eq!(rows[0].profit, Some(RawNumber::Integer(300)));
}

#[tokio::test]
async fn get_spots_sales_is_single_object() {
    let mock = mock_with_body(
        "{\"response\":{\"revenue\":300,\"profit\":50,\"clients\":2,\"middle_invoice\":150}}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let spots = client
        .dash_get_spots_sales(&GetDashSpotsSalesParams {
            date_from: Some("20261201".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(spots.revenue, Some(RawNumber::Integer(300)));
    assert_get_request(&mock, 0, "/api/dash.getSpotsSales", &["dateFrom=20261201"]);
}

#[tokio::test]
async fn get_payments_report_object_with_days_and_total() {
    let mock = mock_with_body(
        "{\"response\":{\"days\":[{\"date\":20261224,\"payed_cash_sum\":100,\"payed_sum_sum\":300}],\"total\":{\"payed_card_sum\":\"200\",\"payed_sum_sum\":300}}}",
    )
    .await;
    let client = test_client(&mock, 2000);
    let report = client
        .dash_get_payments_report(&GetDashPaymentsReportParams {
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(report.days.len(), 1);
    assert_eq!(
        report.total.unwrap().payed_card_sum,
        Some(RawNumber::Integer(200))
    );
    assert_get_request(
        &mock,
        0,
        "/api/dash.getPaymentsReport",
        &["date_from=20261201", "date_to=20261224"],
    );
}

#[tokio::test]
async fn http_200_flat_error_is_http_error() {
    let mock = mock_with_body("{\"error\":52,\"message\":\"date error\"}").await;
    let client = test_client(&mock, 2000);
    match client
        .dash_get_transactions(&GetDashTransactionsParams::default())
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
async fn wrong_shape_is_invalid_response() {
    let mock = mock_with_body("{\"response\":{}}").await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .dash_get_transactions(&GetDashTransactionsParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
    let mock = mock_with_body("{\"response\":[]}").await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .dash_get_spots_sales(&GetDashSpotsSalesParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}
