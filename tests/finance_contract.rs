mod common;
use common::*;
use poster_api_sdk::{
    CashShift, CashShiftTransaction, CloseCashShiftParams, CreateAccountParams,
    CreateCashShiftTransactionParams, CreateFinanceCategoryParams, CreateTaxParams, FinanceAccount,
    FinanceCategory, FinanceReport, FinanceTax, GetAccountParams, GetAccountsParams,
    GetCashShiftParams, GetCashShiftTransactionParams, GetCashShiftTransactionsParams,
    GetCashShiftsParams, GetFinanceCategoriesParams, GetReportParams, GetTaxParams, GetTaxesParams,
    OpenCashShiftParams, PosterError, RawNumber, RemoveCashShiftTransactionParams, RemoveTaxParams,
    UpdateAccountParams, UpdateFinanceCategoryParams, UpdateTaxParams,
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
async fn get_cash_shifts_returns_numeric_shape_with_query_params() {
    let body = r#"{"response":[{"cash_shift_id":42,"spot_id":3,"timestart":1700000000,"timeend":1700003600,"date_start":"2026-12-24 10:00:00","amount_start":1000,"amount_end":2500,"amount_debit":1500,"amount_sell_cash":900,"amount_sell_card":600,"amount_credit":0,"amount_collection":100,"user_id_start":7,"user_id_end":8,"comment":"note"}]}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let shifts: Vec<CashShift> = client
        .finance_get_cash_shifts(&GetCashShiftsParams {
            spot_id: Some(3),
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
            timezones: Some("client".into()),
        })
        .await
        .unwrap();
    assert_eq!(shifts.len(), 1);
    assert_eq!(shifts[0].cash_shift_id, 42);
    assert_eq!(shifts[0].amount_sell_card, Some(RawNumber::Integer(600)));
    assert_get_request(
        &mock,
        0,
        "/api/finance.getCashShifts",
        &[
            "spot_id=3",
            "dateFrom=20261201",
            "dateTo=20261224",
            "timezones=client",
        ],
    );
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_cash_shifts_returns_string_shape_and_omits_unset_params() {
    let body = r#"{"response":[{"cash_shift_id":"43","spot_id":"3","amount_start":"12.50","amount_end":"2500","future_field":true}]}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let shifts = client
        .finance_get_cash_shifts(&GetCashShiftsParams::default())
        .await
        .unwrap();
    assert_eq!(
        shifts[0].amount_start,
        Some(RawNumber::Raw(serde_json::json!("12.50")))
    );
    assert_eq!(shifts[0].amount_end, Some(RawNumber::Integer(2500)));
    assert_eq!(
        shifts[0].extra.get("future_field"),
        Some(&serde_json::json!(true))
    );
    let q = &mock.recorded()[0].query;
    assert!(
        !q.contains("spot_id=")
            && !q.contains("dateFrom=")
            && !q.contains("dateTo=")
            && !q.contains("timezones="),
        "{q}"
    );
}

#[tokio::test]
async fn get_cash_shifts_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":{}}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .finance_get_cash_shifts(&GetCashShiftsParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_cash_shift_returns_single_object() {
    let body = r#"{"response":{"cash_shift_id":42,"spot_id":3,"timestart":1700000000,"timeend":1700003600,"amount_start":1000,"amount_end":2500,"amount_debit":1500,"amount_sell_cash":900,"amount_sell_card":600,"amount_credit":0,"amount_collection":100,"user_id_start":7,"user_id_end":8,"comment":"note"}}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let shift = client
        .finance_get_cash_shift(&GetCashShiftParams { cash_shift_id: 42 })
        .await
        .unwrap();
    assert_eq!(shift.cash_shift_id, 42);
    assert_eq!(shift.amount_start, Some(RawNumber::Integer(1000)));
    assert_get_request(&mock, 0, "/api/finance.getCashShift", &["cash_shift_id=42"]);
}

#[tokio::test]
async fn get_cash_shift_flat_http_200_error_is_http_error() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"error":32,"message":"shift not found"}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    match client
        .finance_get_cash_shift(&GetCashShiftParams { cash_shift_id: 99 })
        .await
    {
        Err(PosterError::Http { status, code, .. }) => {
            assert_eq!(status, 200);
            assert_eq!(code, Some(32));
        }
        other => panic!("expected Http error, got {other:?}"),
    }
}

#[tokio::test]
async fn open_cash_shift_posts_json_body_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":{"cash_shift_id":42}}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .finance_open_cash_shift(&OpenCashShiftParams {
            spot_id: 3,
            user_id: 7,
            amount: RawNumber::Integer(100),
            time: "2026-12-24 10:00".into(),
            is_fiscal: Some(1),
        })
        .await
        .unwrap();
    assert_eq!(id, 42);
    assert_post_request(&mock, 0, "/api/finance.openCashShift");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"spot_id": 3, "user_id": 7, "amount": 100, "time": "2026-12-24 10:00", "is_fiscal": 1})
    );
}

#[tokio::test]
async fn open_cash_shift_malformed_ack_is_outcome_unknown() {
    for body in [
        r#"{"response":{}"#,
        r#"{"response":{"cash_shift_id":"abc"}}"#,
        r#"{"response":42}"#,
        r#"{}"#,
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
                    .finance_open_cash_shift(&OpenCashShiftParams {
                        spot_id: 3,
                        user_id: 7,
                        amount: RawNumber::Integer(100),
                        time: "2026-12-24 10:00".into(),
                        is_fiscal: None
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn close_cash_shift_posts_json_body_and_returns_true() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":true}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let closed = client
        .finance_close_cash_shift(&CloseCashShiftParams {
            cash_shift_id: 42,
            user_id: 8,
            amount: RawNumber::Integer(101),
            time: "2026-12-24 11:00".into(),
            is_fiscal: None,
            comment: Some("done".into()),
        })
        .await
        .unwrap();
    assert!(closed);
    assert_post_request(&mock, 0, "/api/finance.closeCashShift");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"cash_shift_id": 42, "user_id": 8, "amount": 101, "time": "2026-12-24 11:00", "comment": "done"})
    );
}

#[tokio::test]
async fn close_cash_shift_malformed_ack_is_outcome_unknown() {
    for body in [r#"{"response":"yes"}"#, r#"{"response":1}"#, r#"{}"#] {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        assert!(
            matches!(
                client
                    .finance_close_cash_shift(&CloseCashShiftParams {
                        cash_shift_id: 42,
                        user_id: 8,
                        amount: RawNumber::Integer(101),
                        time: "2026-12-24 11:00".into(),
                        is_fiscal: None,
                        comment: None
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn get_cash_shift_transactions_returns_string_shape() {
    let body = r#"{"response":[{"shift_tr_id":"11","shift_id":"42","time":"1700000100","type":"2","tr_amount":"500","user_id":"7","comment":"in","shift_tr_id_edit":"0","user_id_edit":"0","edit_time":"0","edit":"0","delete":"0","is_fiscal":"0"}]}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let rows: Vec<CashShiftTransaction> = client
        .finance_get_cash_shift_transactions(&GetCashShiftTransactionsParams { shift_id: 42 })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].shift_tr_id, 11);
    assert_eq!(rows[0].tr_amount, Some(RawNumber::Integer(500)));
    assert_eq!(rows[0].type_, Some(2));
    assert_get_request(
        &mock,
        0,
        "/api/finance.getCashShiftTransactions",
        &["shift_id=42"],
    );
}

#[tokio::test]
async fn get_cash_shift_transactions_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":{}}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .finance_get_cash_shift_transactions(&GetCashShiftTransactionsParams { shift_id: 42 })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_cash_shift_transaction_uses_cash_shift_transaction_id_param() {
    let body = r#"{"response":{"shift_tr_id":11,"shift_id":42,"time":1700000100,"type":2,"tr_amount":500,"user_id":7,"comment":"in","shift_tr_id_edit":0,"user_id_edit":0,"edit_time":0,"edit":0,"delete":0,"is_fiscal":0}}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let tr = client
        .finance_get_cash_shift_transaction(&GetCashShiftTransactionParams {
            cash_shift_transaction_id: 11,
        })
        .await
        .unwrap();
    assert_eq!(tr.shift_tr_id, 11);
    assert_eq!(tr.tr_amount, Some(RawNumber::Integer(500)));
    assert_get_request(
        &mock,
        0,
        "/api/finance.getCashShiftTransaction",
        &["cash_shift_transaction_id=11"],
    );
    assert!(
        !mock.recorded()[0].query.contains("shift_id="),
        "{}",
        mock.recorded()[0].query
    );
}

#[tokio::test]
async fn get_cash_shift_transaction_flat_http_200_error_is_http_error() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move {
            Reply::ok(r#"{"error":34,"message":"cash_shift_transaction_id is empty"}"#)
        })
    }))
    .await;
    let client = test_client(&mock, 2000);
    match client
        .finance_get_cash_shift_transaction(&GetCashShiftTransactionParams {
            cash_shift_transaction_id: 11,
        })
        .await
    {
        Err(PosterError::Http { status, code, .. }) => {
            assert_eq!(status, 200);
            assert_eq!(code, Some(34));
        }
        other => panic!("expected Http error, got {other:?}"),
    }
}

#[tokio::test]
async fn create_cash_shift_transaction_posts_json_body_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":{"cash_shift_transaction_id":11}}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .finance_create_cash_shift_transaction(&CreateCashShiftTransactionParams {
            cash_shift_id: 42,
            type_id: 2,
            category_id: 9,
            user_id: 7,
            amount: RawNumber::Integer(1),
            time: "2026-12-24 10:01".into(),
            is_fiscal: None,
            comment: Some("PROBE".into()),
        })
        .await
        .unwrap();
    assert_eq!(id, 11);
    assert_post_request(&mock, 0, "/api/finance.createCashShiftTransaction");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"cash_shift_id": 42, "type_id": 2, "category_id": 9, "user_id": 7, "amount": 1, "time": "2026-12-24 10:01", "comment": "PROBE"})
    );
}

#[tokio::test]
async fn create_cash_shift_transaction_malformed_ack_is_outcome_unknown() {
    for body in [
        r#"{"response":{}"#,
        r#"{"response":{"cash_shift_transaction_id":"abc"}}"#,
        r#"{}"#,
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
                    .finance_create_cash_shift_transaction(&CreateCashShiftTransactionParams {
                        cash_shift_id: 42,
                        type_id: 2,
                        category_id: 9,
                        user_id: 7,
                        amount: RawNumber::Integer(1),
                        time: "2026-12-24 10:01".into(),
                        is_fiscal: None,
                        comment: None
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn remove_cash_shift_transaction_posts_json_body_and_returns_true() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":true}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let removed = client
        .finance_remove_cash_shift_transaction(&RemoveCashShiftTransactionParams {
            cash_shift_transaction_id: 11,
        })
        .await
        .unwrap();
    assert!(removed);
    assert_post_request(&mock, 0, "/api/finance.removeCashShiftTransaction");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"cash_shift_transaction_id": 11})
    );
}

#[tokio::test]
async fn remove_cash_shift_transaction_malformed_ack_is_outcome_unknown() {
    for body in [r#"{"response":"yes"}"#, r#"{"response":1}"#, r#"{}"#] {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        assert!(
            matches!(
                client
                    .finance_remove_cash_shift_transaction(&RemoveCashShiftTransactionParams {
                        cash_shift_transaction_id: 11
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn get_accounts_returns_string_shape_with_spots() {
    let body = r#"{"response":[{"account_id":"3","name":"Cash","currency_id":"1","type":"3","balance":"1250","balance_start":"1000","percent_acquiring":"2.5","currency_symbol":"h","currency_code_iso":"UAH","currency_code":"980","spots":[{"spot_id":1},{"spot_id":"2"}]}]}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let accounts: Vec<FinanceAccount> = client
        .finance_get_accounts(&GetAccountsParams { type_: Some(3) })
        .await
        .unwrap();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].account_id, 3);
    assert_eq!(accounts[0].balance, Some(RawNumber::Integer(1250)));
    assert_eq!(
        accounts[0].percent_acquiring,
        Some(RawNumber::Raw(serde_json::json!("2.5")))
    );
    assert_eq!(accounts[0].spots.as_ref().map(Vec::len), Some(2));
    assert_get_request(&mock, 0, "/api/finance.getAccounts", &["type=3"]);
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_accounts_returns_numeric_shape_and_omits_unset_type() {
    let body = r#"{"response":[{"account_id":4,"name":"Card","type":2,"balance":900,"balance_start":0,"currency_id":1}]}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let accounts = client
        .finance_get_accounts(&GetAccountsParams::default())
        .await
        .unwrap();
    assert_eq!(accounts[0].balance, Some(RawNumber::Integer(900)));
    assert_eq!(accounts[0].spots, None);
    assert!(
        !mock.recorded()[0].query.contains("type="),
        "{}",
        mock.recorded()[0].query
    );
}

#[tokio::test]
async fn get_accounts_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":{}}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .finance_get_accounts(&GetAccountsParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_account_returns_single_object() {
    let body = r#"{"response":{"account_id":"3","name":"Cash","currency_id":"1","type":"3","balance":"1250","balance_start":"1000","percent_acquiring":"2.5","currency_symbol":"h","currency_code_iso":"UAH","currency_code":"980"}}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let account = client
        .finance_get_account(&GetAccountParams {
            account_id: 3,
            type_: Some(3),
        })
        .await
        .unwrap();
    assert_eq!(account.account_id, 3);
    assert_eq!(account.balance_start, Some(RawNumber::Integer(1000)));
    assert_eq!(account.spots, None);
    assert_get_request(
        &mock,
        0,
        "/api/finance.getAccount",
        &["account_id=3", "type=3"],
    );
}

#[tokio::test]
async fn get_account_flat_http_200_error_is_http_error() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"error":32,"message":"account not found"}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    match client
        .finance_get_account(&GetAccountParams {
            account_id: 99,
            type_: None,
        })
        .await
    {
        Err(PosterError::Http { status, code, .. }) => {
            assert_eq!(status, 200);
            assert_eq!(code, Some(32));
        }
        other => panic!("expected Http error, got {other:?}"),
    }
}

#[tokio::test]
async fn create_account_posts_json_body_and_returns_bare_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":42}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .finance_create_account(&CreateAccountParams {
            account_name: "Probe Cash".into(),
            type_: 3,
            balance_start: Some(RawNumber::Integer(1000)),
            currency_id: 1,
        })
        .await
        .unwrap();
    assert_eq!(id, 42);
    assert_post_request(&mock, 0, "/api/finance.createAccount");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"account_name": "Probe Cash", "type": 3, "balance_start": 1000, "currency_id": 1})
    );
}

#[tokio::test]
async fn create_account_malformed_ack_is_outcome_unknown() {
    for body in [
        r#"{"response":{"account_id":42}}"#,
        r#"{"response":"abc"}"#,
        r#"{"response":true}"#,
        r#"{}"#,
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
                    .finance_create_account(&CreateAccountParams {
                        account_name: "Probe Cash".into(),
                        type_: 3,
                        balance_start: None,
                        currency_id: 1,
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn update_account_posts_json_body_and_returns_string_bare_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":"42"}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .finance_update_account(&UpdateAccountParams {
            account_id: 42,
            account_name: Some("Probe Cash Renamed".into()),
            type_: None,
            balance_start: None,
            currency_id: None,
        })
        .await
        .unwrap();
    assert_eq!(id, 42);
    assert_post_request(&mock, 0, "/api/finance.updateAccount");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"account_id": 42, "account_name": "Probe Cash Renamed"})
    );
}

#[tokio::test]
async fn update_account_malformed_ack_is_outcome_unknown() {
    for body in [
        r#"{"response":{"account_id":42}}"#,
        r#"{"response":"abc"}"#,
        r#"{}"#,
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
                    .finance_update_account(&UpdateAccountParams {
                        account_id: 42,
                        account_name: None,
                        type_: None,
                        balance_start: None,
                        currency_id: None,
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn get_categories_returns_string_shape_without_query_params() {
    let body = r#"{"response":[{"category_id":"9","name":"Costs","parent_id":"0","operations":"2","action":"14","visible_pnl":"1","pnl_group":"2","delete":"0"},{"category_id":10,"name":"Income","parent_id":0,"operations":1,"action":0,"visible_pnl":1,"pnl_group":1,"delete":0}]}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let categories: Vec<FinanceCategory> = client
        .finance_get_categories(&GetFinanceCategoriesParams)
        .await
        .unwrap();
    assert_eq!(categories.len(), 2);
    assert_eq!(categories[0].category_id, 9);
    assert_eq!(categories[0].operations, Some(2));
    assert_eq!(categories[1].pnl_group, Some(1));
    assert_get_request(&mock, 0, "/api/finance.getCategories", &[]);
    let q = &mock.recorded()[0].query;
    assert!(!q.contains("category_id="), "{q}");
}

#[tokio::test]
async fn get_categories_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":{}}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .finance_get_categories(&GetFinanceCategoriesParams)
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn create_category_posts_json_body_and_returns_bare_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":21}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .finance_create_category(&CreateFinanceCategoryParams {
            category_name: "Probe Costs".into(),
            category_parent: Some(0),
            operations_in: Some(1),
            operations_out: Some(1),
            visible_pnl: Some(1),
            pnl_group: Some(2),
        })
        .await
        .unwrap();
    assert_eq!(id, 21);
    assert_post_request(&mock, 0, "/api/finance.createCategory");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"category_name": "Probe Costs", "category_parent": 0, "operations_in": 1, "operations_out": 1, "visible_pnl": 1, "pnl_group": 2})
    );
}

#[tokio::test]
async fn create_category_flat_http_200_error_is_outcome_unknown() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"error":155,"message":"invalid field: pnl_group"}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .finance_create_category(&CreateFinanceCategoryParams {
                category_name: "Probe Costs".into(),
                category_parent: Some(0),
                operations_in: Some(1),
                operations_out: Some(1),
                visible_pnl: Some(1),
                pnl_group: Some(0),
            })
            .await,
        Err(PosterError::OutcomeUnknown { .. })
    ));
}

#[tokio::test]
async fn create_category_malformed_ack_is_outcome_unknown() {
    for body in [
        r#"{"response":{"category_id":21}}"#,
        r#"{"response":"abc"}"#,
        r#"{}"#,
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
                    .finance_create_category(&CreateFinanceCategoryParams {
                        category_name: "Probe Costs".into(),
                        category_parent: None,
                        operations_in: Some(1),
                        operations_out: Some(1),
                        visible_pnl: None,
                        pnl_group: Some(2),
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn update_category_posts_json_body_and_returns_bare_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":21}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .finance_update_category(&UpdateFinanceCategoryParams {
            category_id: 21,
            category_name: "Probe Costs Renamed".into(),
            category_parent: Some(0),
            operations_in: Some(1),
            operations_out: Some(1),
            visible_pnl: Some(1),
            pnl_group: Some(2),
        })
        .await
        .unwrap();
    assert_eq!(id, 21);
    assert_post_request(&mock, 0, "/api/finance.updateCategory");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"category_id": 21, "category_name": "Probe Costs Renamed", "category_parent": 0, "operations_in": 1, "operations_out": 1, "visible_pnl": 1, "pnl_group": 2})
    );
}

#[tokio::test]
async fn update_category_malformed_ack_is_outcome_unknown() {
    for body in [
        r#"{"response":{"category_id":21}}"#,
        r#"{"response":"abc"}"#,
        r#"{}"#,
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
                    .finance_update_category(&UpdateFinanceCategoryParams {
                        category_id: 21,
                        category_name: "Probe Costs".into(),
                        category_parent: None,
                        operations_in: None,
                        operations_out: None,
                        visible_pnl: None,
                        pnl_group: None,
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn get_report_returns_periods_and_categories_with_query_params() {
    let body = r#"{"response":{"periods":[{"title":"2026-12","start":1767225600,"end":1769904000},{"title":"2026-11","start":"1764604800","end":"1767225600"}],"categories":{"2":{"category_id":"2","name":"Income","parent_id":"0","operations":"3","action":"0","delete":"0","left":"1","right":"8","level":"0","visible_pnl":"1","pnl_group":"1","currency_symbol":"h","amounts":{"2026-12":12300,"2026-11":0}},"9":{"name":"Costs","parent_id":"0","operations":"2","action":"14","delete":"0","visible_pnl":"1","pnl_group":"2","currency_symbol":"h","amounts":{"2026-12":4500}}}}}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let report: FinanceReport = client
        .finance_get_report(&GetReportParams {
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
            account_id: Some(3),
            period: Some("3".into()),
        })
        .await
        .unwrap();
    assert_eq!(report.periods.len(), 2);
    assert_eq!(report.periods[1].start, Some(1764604800));
    assert_eq!(report.categories["2"].category_id, 2);
    assert_eq!(
        report.categories["2"].amounts,
        Some(serde_json::json!({"2026-12": 12300, "2026-11": 0}))
    );
    assert_eq!(report.categories["9"].category_id, 9);
    assert_get_request(
        &mock,
        0,
        "/api/finance.getReport",
        &[
            "dateFrom=20261201",
            "dateTo=20261224",
            "account_id=3",
            "period=3",
        ],
    );
}

#[tokio::test]
async fn get_report_omits_unset_params() {
    let body = r#"{"response":{"periods":[],"categories":{}}}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let report = client
        .finance_get_report(&GetReportParams::default())
        .await
        .unwrap();
    assert!(report.periods.is_empty());
    assert!(report.categories.is_empty());
    let q = &mock.recorded()[0].query;
    assert!(
        !q.contains("dateFrom=")
            && !q.contains("dateTo=")
            && !q.contains("account_id=")
            && !q.contains("period="),
        "{q}"
    );
}

#[tokio::test]
async fn get_report_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":[]}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client.finance_get_report(&GetReportParams::default()).await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_report_flat_http_200_error_is_http_error() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"error":32,"message":"report not available"}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    match client.finance_get_report(&GetReportParams::default()).await {
        Err(PosterError::Http { status, code, .. }) => {
            assert_eq!(status, 200);
            assert_eq!(code, Some(32));
        }
        other => panic!("expected Http error, got {other:?}"),
    }
}

#[tokio::test]
async fn get_taxes_returns_numeric_shape() {
    let body = r#"{"response":[{"tax_id":3,"country":"UA","tax_name":"VAT","tax_value":20,"type":3,"fixed":0,"fiscal":0,"fiscal_program":0,"item_type":1,"delete":0}]}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let taxes: Vec<FinanceTax> = client.finance_get_taxes(&GetTaxesParams).await.unwrap();
    assert_eq!(taxes.len(), 1);
    assert_eq!(taxes[0].tax_id, 3);
    assert_eq!(taxes[0].tax_value, Some(RawNumber::Integer(20)));
    assert_eq!(taxes[0].type_, Some(3));
    assert_eq!(taxes[0].item_type, Some(1));
    assert_get_request(&mock, 0, "/api/finance.getTaxes", &[]);
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn get_taxes_returns_string_shape_and_empty_list() {
    let body = r#"{"response":[{"tax_id":"4","country":"UA","tax_name":"Sales","tax_value":"20.5","type":"1","fiscal":"1","fiscal_program":"2","fixed":"0","delete":"0","future_field":true}]}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let taxes = client.finance_get_taxes(&GetTaxesParams).await.unwrap();
    assert_eq!(
        taxes[0].tax_value,
        Some(RawNumber::Raw(serde_json::json!("20.5")))
    );
    assert_eq!(
        taxes[0].extra.get("future_field"),
        Some(&serde_json::json!(true))
    );
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":[]}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .finance_get_taxes(&GetTaxesParams)
        .await
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn get_taxes_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":{}}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client.finance_get_taxes(&GetTaxesParams).await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_tax_returns_single_object_with_query_param() {
    let body = r#"{"response":{"tax_id":"3","country":"UA","tax_name":"VAT","tax_value":20,"type":3,"fixed":0,"fiscal":0,"fiscal_program":0,"item_type":1,"delete":0}}"#;
    let mock = MockServer::start(Arc::new(move |_| {
        let body = body.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let tax = client
        .finance_get_tax(&GetTaxParams { tax_id: 3 })
        .await
        .unwrap();
    assert_eq!(tax.tax_id, 3);
    assert_eq!(tax.tax_name.as_deref(), Some("VAT"));
    assert_get_request(&mock, 0, "/api/finance.getTax", &["tax_id=3"]);
}

#[tokio::test]
async fn get_tax_flat_http_200_error_is_http_error() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"error":32,"message":"tax not found"}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    match client.finance_get_tax(&GetTaxParams { tax_id: 99 }).await {
        Err(PosterError::Http { status, code, .. }) => {
            assert_eq!(status, 200);
            assert_eq!(code, Some(32));
        }
        other => panic!("expected Http error, got {other:?}"),
    }
}

#[tokio::test]
async fn create_tax_posts_json_body_and_returns_object_tax_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":{"tax_id":42}}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .finance_create_tax(&CreateTaxParams {
            name: "Probe VAT".into(),
            value: RawNumber::Integer(20),
            type_: 3,
            fiscal: Some(0),
            fiscal_program: Some(RawNumber::Raw(serde_json::json!("0"))),
        })
        .await
        .unwrap();
    assert_eq!(id, 42);
    assert_post_request(&mock, 0, "/api/finance.createTax");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"name": "Probe VAT", "value": 20, "type": 3, "fiscal": 0, "fiscal_program": "0"})
    );
}

#[tokio::test]
async fn create_tax_flat_http_200_error_is_outcome_unknown() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"error":155,"message":"invalid field: type"}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .finance_create_tax(&CreateTaxParams {
                name: "Probe VAT".into(),
                value: RawNumber::Integer(20),
                type_: 99,
                fiscal: None,
                fiscal_program: None,
            })
            .await,
        Err(PosterError::OutcomeUnknown { .. })
    ));
}

#[tokio::test]
async fn create_tax_malformed_ack_is_outcome_unknown() {
    for body in [
        r#"{"response":42}"#,
        r#"{"response":"42"}"#,
        r#"{"response":{"tax_name":"Probe"}}"#,
        r#"{"response":{}}"#,
        r#"{}"#,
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
                    .finance_create_tax(&CreateTaxParams {
                        name: "Probe VAT".into(),
                        value: RawNumber::Integer(20),
                        type_: 3,
                        fiscal: None,
                        fiscal_program: None,
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn update_tax_posts_json_body_and_returns_object_tax_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":{"tax_id":"42"}}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .finance_update_tax(&UpdateTaxParams {
            tax_id: 42,
            name: "Probe VAT Renamed".into(),
            value: RawNumber::Integer(21),
            type_: 3,
            fiscal: Some(1),
            fiscal_program: Some(RawNumber::Integer(2)),
        })
        .await
        .unwrap();
    assert_eq!(id, 42);
    assert_post_request(&mock, 0, "/api/finance.updateTax");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"tax_id": 42, "name": "Probe VAT Renamed", "value": 21, "type": 3, "fiscal": 1, "fiscal_program": 2})
    );
}

#[tokio::test]
async fn update_tax_flat_http_200_error_is_outcome_unknown() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"error":155,"message":"invalid field: type"}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .finance_update_tax(&UpdateTaxParams {
                tax_id: 42,
                name: "Probe VAT".into(),
                value: RawNumber::Integer(20),
                type_: 99,
                fiscal: None,
                fiscal_program: None,
            })
            .await,
        Err(PosterError::OutcomeUnknown { .. })
    ));
}

#[tokio::test]
async fn update_tax_malformed_ack_is_outcome_unknown() {
    for body in [
        r#"{"response":42}"#,
        r#"{"response":"42"}"#,
        r#"{"response":{}}"#,
        r#"{}"#,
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
                    .finance_update_tax(&UpdateTaxParams {
                        tax_id: 42,
                        name: "Probe VAT".into(),
                        value: RawNumber::Integer(20),
                        type_: 3,
                        fiscal: None,
                        fiscal_program: None,
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}

#[tokio::test]
async fn remove_tax_posts_json_body_and_returns_bool() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"response":true}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .finance_remove_tax(&RemoveTaxParams { tax_id: 42 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/finance.removeTax");
    assert_eq!(recorded_body(&mock, 0), serde_json::json!({"tax_id": 42}));
}

#[tokio::test]
async fn remove_tax_flat_http_200_error_is_outcome_unknown() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(r#"{"error":32,"message":"tax not found"}"#) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .finance_remove_tax(&RemoveTaxParams { tax_id: 99 })
            .await,
        Err(PosterError::OutcomeUnknown { .. })
    ));
}

#[tokio::test]
async fn remove_tax_malformed_ack_is_outcome_unknown() {
    for body in [
        r#"{"response":1}"#,
        r#"{"response":"true"}"#,
        r#"{"response":null}"#,
        r#"{}"#,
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
                    .finance_remove_tax(&RemoveTaxParams { tax_id: 42 })
                    .await,
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{body}"
        );
    }
}
