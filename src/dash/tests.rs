use super::*;
use serde_json::json;

#[test]
fn transaction_query_pairs_use_contract_names_and_bool_strings() {
    let params = GetDashTransactionParams {
        transaction_id: "330660".into(),
        include_products: Some(true),
        include_history: Some(false),
        include_delivery: None,
        timezone: Some("client".into()),
        type_: Some("waiters".into()),
        id: Some(7),
        status: Some(2),
    };
    assert_eq!(
        params.query_pairs(),
        vec![
            ("transaction_id".to_string(), "330660".to_string()),
            ("include_products".to_string(), "true".to_string()),
            ("include_history".to_string(), "false".to_string()),
            ("timezone".to_string(), "client".to_string()),
            ("type".to_string(), "waiters".to_string()),
            ("id".to_string(), "7".to_string()),
            ("status".to_string(), "2".to_string()),
        ]
    );
}

#[test]
fn transactions_query_pairs_omit_unset_optionals() {
    let params = GetDashTransactionsParams {
        date_from: Some("20261201".into()),
        date_to: Some("20261224".into()),
        type_: None,
        id: None,
        status: Some(0),
        include_products: None,
        include_history: None,
        include_delivery: None,
        service_mode: Some("1".into()),
        courier_id: None,
        next_tr: Some("900".into()),
        after_date_close: None,
        before_date_close: None,
        timezone: None,
        table_id: Some(3),
    };
    assert_eq!(
        params.query_pairs(),
        vec![
            ("dateFrom".to_string(), "20261201".to_string()),
            ("dateTo".to_string(), "20261224".to_string()),
            ("status".to_string(), "0".to_string()),
            ("service_mode".to_string(), "1".to_string()),
            ("next_tr".to_string(), "900".to_string()),
            ("table_id".to_string(), "3".to_string()),
        ]
    );
}

#[test]
fn single_id_and_sales_query_pairs() {
    assert_eq!(
        GetDashTransactionProductsParams {
            transaction_id: "388678".into()
        }
        .query_pairs(),
        vec![("transaction_id".to_string(), "388678".to_string())]
    );
    assert_eq!(
        GetDashTransactionsProductsParams {
            transactions_id: "1,2".into()
        }
        .query_pairs(),
        vec![("transactions_id".to_string(), "1,2".to_string())]
    );
    assert_eq!(
        GetDashTransactionHistoryParams {
            transaction_id: "388678".into()
        }
        .query_pairs(),
        vec![("transaction_id".to_string(), "388678".to_string())]
    );
    assert_eq!(
        GetDashTransactionWriteoffsParams {
            transaction_id: "388678".into()
        }
        .query_pairs(),
        vec![("transaction_id".to_string(), "388678".to_string())]
    );
    assert_eq!(
        GetDashProductsSalesParams {
            spot_id: Some(4),
            date_from: Some("20261201".into()),
            date_to: None,
        }
        .query_pairs(),
        vec![
            ("spot_id".to_string(), "4".to_string()),
            ("date_from".to_string(), "20261201".to_string()),
        ]
    );
    assert_eq!(
        GetDashCategoriesSalesParams {
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
            spot_id: None,
        }
        .query_pairs(),
        vec![
            ("dateFrom".to_string(), "20261201".to_string()),
            ("dateTo".to_string(), "20261224".to_string()),
        ]
    );
    assert_eq!(
        GetDashClientsSalesParams::default().query_pairs(),
        Vec::<(String, String)>::new()
    );
    assert_eq!(
        GetDashWaitersSalesParams {
            date_from: Some("20261201".into()),
            ..Default::default()
        }
        .query_pairs(),
        vec![("dateFrom".to_string(), "20261201".to_string())]
    );
    assert_eq!(
        GetDashSpotsSalesParams {
            spot_id: Some(2),
            ..Default::default()
        }
        .query_pairs(),
        vec![("spot_id".to_string(), "2".to_string())]
    );
    assert_eq!(
        GetDashPaymentsReportParams {
            spot_id: Some("2".into()),
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
        }
        .query_pairs(),
        vec![
            ("spot_id".to_string(), "2".to_string()),
            ("date_from".to_string(), "20261201".to_string()),
            ("date_to".to_string(), "20261224".to_string()),
        ]
    );
    assert_eq!(
        GetDashAnalyticsParams {
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
            interpolate: Some("day".into()),
            select: Some("revenue".into()),
            type_: Some("waiters".into()),
            id: None,
            business_day: Some(true),
        }
        .query_pairs(),
        vec![
            ("dateFrom".to_string(), "20261201".to_string()),
            ("dateTo".to_string(), "20261224".to_string()),
            ("interpolate".to_string(), "day".to_string()),
            ("select".to_string(), "revenue".to_string()),
            ("type".to_string(), "waiters".to_string()),
            ("business_day".to_string(), "true".to_string()),
        ]
    );
}

#[test]
fn parse_transaction_tolerates_string_and_number_shapes() {
    let parsed = parse_dash_transaction(&json!({
        "transaction_id": 330660,
        "date_start": "1735000000",
        "status": "2",
        "payed_sum": "15000",
        "sum": 16000,
        "client_phone": "380000000000",
        "products": [],
        "future_field": "kept"
    }))
    .unwrap();
    assert_eq!(parsed.transaction_id, "330660");
    assert_eq!(parsed.payed_sum, Some(RawNumber::Integer(15000)));
    assert_eq!(parsed.sum, Some(RawNumber::Integer(16000)));
    assert!(parsed.products.is_some());
    assert_eq!(parsed.extra["future_field"], json!("kept"));
}

#[test]
fn parse_transaction_requires_id_and_object() {
    assert!(parse_dash_transaction(&json!({"status": "2"})).is_err());
    assert!(parse_dash_transaction(&json!([])).is_err());
}

#[test]
fn money_with_non_integer_wire_value_is_kept_raw_not_float() {
    let parsed = parse_dash_category_sale(&json!({
        "category_id": "11",
        "category_name": "Mains",
        "revenue": 1200.5,
        "profit": "300"
    }))
    .unwrap();
    assert_eq!(parsed.revenue, Some(RawNumber::Raw(json!(1200.5))));
    assert_eq!(parsed.profit, Some(RawNumber::Integer(300)));
}

#[test]
fn parse_transaction_product_numeric_ids_from_transactions_products() {
    let parsed = parse_dash_transaction_product(&json!({
        "transaction_id": 388678,
        "product_id": 42,
        "product_name": "Soup",
        "modification_id": 0,
        "modificator_name": null,
        "num": "2",
        "fiscal": 1,
        "payed_sum": "8000"
    }))
    .unwrap();
    assert_eq!(parsed.transaction_id.as_deref(), Some("388678"));
    assert_eq!(parsed.product_id.as_deref(), Some("42"));
    assert_eq!(parsed.num, Some(RawNumber::Integer(2)));
    assert_eq!(parsed.fiscal, Some(RawNumber::Integer(1)));
    assert_eq!(parsed.payed_sum, Some(RawNumber::Integer(8000)));
    assert_eq!(parsed.modificator_name, None);
}

#[test]
fn parse_history_and_writeoff_preserve_unknown_fields_in_extra() {
    let history = parse_dash_transaction_history(&json!({
        "transaction_id": "388678",
        "type_history": "open",
        "time": "1735000000000",
        "value": "x",
        "value_text": "hello",
        "amount": "15000"
    }))
    .unwrap();
    assert_eq!(history.amount, Some(RawNumber::Integer(15000)));
    let writeoff = parse_dash_transaction_writeoff(&json!({
        "transaction_id": "388678",
        "product_id": "42",
        "cost": "1200",
        "weight": 2,
        "type": "1",
        "unseen_field": true
    }))
    .unwrap();
    assert_eq!(writeoff.cost, Some(RawNumber::Integer(1200)));
    assert_eq!(writeoff.weight, Some(RawNumber::Integer(2)));
    assert_eq!(writeoff.extra["unseen_field"], json!(true));
}

#[test]
fn parse_analytics_default_object_envelope() {
    let parsed = parse_dash_analytics(&json!({
        "data": [100, 200],
        "data_hourly": [1, 2, 3],
        "data_weekday": [10, 20],
        "counters": {"revenue": 300, "transactions": "2", "visitors": "5", "future": "kept"}
    }))
    .unwrap();
    let DashAnalytics::Summary(summary) = parsed else {
        panic!("expected summary object");
    };
    assert_eq!(summary.data.len(), 2);
    assert_eq!(summary.data[0], RawNumber::Integer(100));
    let counters = summary.counters.unwrap();
    assert_eq!(counters.revenue, Some(RawNumber::Integer(300)));
    assert_eq!(counters.transactions.as_deref(), Some("2"));
    assert_eq!(counters.extra["future"], json!("kept"));
}

#[test]
fn parse_analytics_waiters_array_envelope() {
    let parsed = parse_dash_analytics(&json!([
        {"user_id": "7", "name": "Waiter", "revenue": "9000", "profit": 100, "clients": 2}
    ]))
    .unwrap();
    let DashAnalytics::Rows(rows) = parsed else {
        panic!("expected rows array");
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].revenue, Some(RawNumber::Integer(9000)));
    assert_eq!(rows[0].profit, Some(RawNumber::Integer(100)));
    assert_eq!(
        parse_dash_analytics(&json!([])).unwrap(),
        DashAnalytics::Rows(Vec::new())
    );
}

#[test]
fn parse_sales_rows_string_and_number_shapes() {
    let product = parse_dash_product_sale(&json!({
        "product_id": "42", "product_name": "Soup", "payed_sum": "8000",
        "product_sum": 8000, "count": "2", "delete": "0"
    }))
    .unwrap();
    assert_eq!(product.payed_sum, Some(RawNumber::Integer(8000)));
    assert_eq!(product.product_sum, Some(RawNumber::Integer(8000)));
    assert_eq!(product.delete_.as_deref(), Some("0"));
    let client = parse_dash_client_sale(&json!({
        "client_id": "9", "sum": "15000", "revenue": 15000, "clients": 1
    }))
    .unwrap();
    assert_eq!(client.sum, Some(RawNumber::Integer(15000)));
    let waiter = parse_dash_waiter_sale(&json!({
        "user_id": "7", "revenue": 9000, "middle_invoice": "4500"
    }))
    .unwrap();
    assert_eq!(waiter.middle_invoice, Some(RawNumber::Integer(4500)));
}

#[test]
fn parse_spots_sales_is_a_single_object() {
    let parsed = parse_dash_spots_sales(&json!({
        "revenue": 300, "profit": 50, "profit_netto": 40, "clients": 2, "middle_invoice": 150
    }))
    .unwrap();
    assert_eq!(parsed.revenue, Some(RawNumber::Integer(300)));
    assert!(parse_dash_spots_sales(&json!([])).is_err());
}

#[test]
fn parse_payments_report_object_with_empty_days() {
    let parsed = parse_dash_payments_report(&json!({
        "days": [],
        "total": {"payed_cash_sum": 100, "payed_card_sum": "200", "payed_sum_sum": 300}
    }))
    .unwrap();
    assert!(parsed.days.is_empty());
    let total = parsed.total.unwrap();
    assert_eq!(total.payed_cash_sum, Some(RawNumber::Integer(100)));
    assert_eq!(total.payed_card_sum, Some(RawNumber::Integer(200)));
    let with_day = parse_dash_payments_report(&json!({
        "days": [{"date": 20261224, "payed_sum_sum": 300}]
    }))
    .unwrap();
    assert_eq!(with_day.days.len(), 1);
    assert_eq!(with_day.days[0].date, Some(RawNumber::Integer(20261224)));
}
