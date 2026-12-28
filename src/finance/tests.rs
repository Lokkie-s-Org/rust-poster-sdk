use super::*;
use serde_json::json;

#[test]
fn parses_numeric_cash_shift_shape() {
    let v = json!({"cash_shift_id": 42, "spot_id": 3, "timestart": 1700000000, "timeend": 1700003600, "date_start": "2026-12-24 10:00:00", "amount_start": 1000, "amount_end": 2500, "amount_debit": 1500, "amount_sell_cash": 900, "amount_sell_card": 600, "amount_credit": 0, "amount_collection": 100, "user_id_start": 7, "user_id_end": 8, "comment": "note"});
    let shift = parse_cash_shift(&v).unwrap();
    assert_eq!(shift.cash_shift_id, 42);
    assert_eq!(shift.spot_id, Some(3));
    assert_eq!(shift.amount_start, Some(RawNumber::Integer(1000)));
    assert_eq!(shift.amount_sell_card, Some(RawNumber::Integer(600)));
    assert_eq!(shift.user_id_end, Some(8));
    assert_eq!(shift.date_start.as_deref(), Some("2026-12-24 10:00:00"));
    assert!(shift.extra.is_empty());
}

#[test]
fn parses_string_typed_cash_shift_and_keeps_decimal_amount_raw() {
    let v = json!({"cash_shift_id": "43", "spot_id": "3", "timestart": "1700000000", "amount_start": "12.50", "amount_end": "2500", "future_field": true});
    let shift = parse_cash_shift(&v).unwrap();
    assert_eq!(shift.cash_shift_id, 43);
    assert_eq!(shift.spot_id, Some(3));
    assert_eq!(shift.amount_start, Some(RawNumber::Raw(json!("12.50"))));
    assert_eq!(shift.amount_end, Some(RawNumber::Integer(2500)));
    assert_eq!(shift.extra.get("future_field"), Some(&json!(true)));
}

#[test]
fn parse_cash_shift_rejects_bad_shapes() {
    assert!(parse_cash_shift(&json!({"spot_id": 1})).is_err());
    assert!(parse_cash_shift(&json!([1])).is_err());
    assert!(parse_cash_shift(&json!({"cash_shift_id": 1, "spot_id": "abc"})).is_err());
}

#[test]
fn parses_string_typed_transaction_list_shape() {
    let v = json!({"shift_tr_id": "11", "shift_id": "42", "time": "1700000100", "type": "2", "tr_amount": "500", "user_id": "7", "comment": "in", "shift_tr_id_edit": "0", "user_id_edit": "0", "edit_time": "0", "edit": "0", "delete": "0", "is_fiscal": "0"});
    let tr = parse_cash_shift_transaction(&v).unwrap();
    assert_eq!(tr.shift_tr_id, 11);
    assert_eq!(tr.shift_id, Some(42));
    assert_eq!(tr.time, Some(1700000100));
    assert_eq!(tr.type_, Some(2));
    assert_eq!(tr.tr_amount, Some(RawNumber::Integer(500)));
    assert_eq!(tr.deleted, Some(0));
}

#[test]
fn parses_numeric_transaction_shape_and_keeps_decimal_amount_raw() {
    let v = json!({"shift_tr_id": 12, "shift_id": 42, "time": 1700000200, "type": 3, "tr_amount": "10.50", "user_id": 7, "comment": "out", "shift_tr_id_edit": 0, "user_id_edit": 0, "edit_time": 0, "edit": 1, "delete": 0, "is_fiscal": 1, "future_field": "x"});
    let tr = parse_cash_shift_transaction(&v).unwrap();
    assert_eq!(tr.shift_tr_id, 12);
    assert_eq!(tr.tr_amount, Some(RawNumber::Raw(json!("10.50"))));
    assert_eq!(tr.edit, Some(1));
    assert_eq!(tr.is_fiscal, Some(1));
    assert_eq!(tr.extra.get("future_field"), Some(&json!("x")));
}

#[test]
fn parse_cash_shift_transaction_rejects_bad_shapes() {
    assert!(parse_cash_shift_transaction(&json!({"shift_id": 1})).is_err());
    assert!(parse_cash_shift_transaction(&json!([1])).is_err());
    assert!(parse_cash_shift_transaction(&json!({"shift_tr_id": 1, "type": "abc"})).is_err());
}

#[test]
fn query_pairs_preserve_wire_names_and_omit_unset() {
    assert!(GetCashShiftsParams::default().query_pairs().is_empty());
    assert_eq!(
        GetCashShiftsParams {
            spot_id: Some(3),
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
            timezones: Some("client".into()),
        }
        .query_pairs(),
        vec![
            ("spot_id".to_string(), "3".to_string()),
            ("dateFrom".to_string(), "20261201".to_string()),
            ("dateTo".to_string(), "20261224".to_string()),
            ("timezones".to_string(), "client".to_string()),
        ]
    );
    assert_eq!(
        GetCashShiftParams { cash_shift_id: 42 }.query_pairs(),
        vec![("cash_shift_id".to_string(), "42".to_string())]
    );
    assert_eq!(
        GetCashShiftTransactionsParams { shift_id: 42 }.query_pairs(),
        vec![("shift_id".to_string(), "42".to_string())]
    );
    assert_eq!(
        GetCashShiftTransactionParams {
            cash_shift_transaction_id: 11
        }
        .query_pairs(),
        vec![("cash_shift_transaction_id".to_string(), "11".to_string())]
    );
}

#[test]
fn json_bodies_match_recorded_wire_shape() {
    assert_eq!(
        OpenCashShiftParams {
            spot_id: 3,
            user_id: 7,
            amount: RawNumber::Integer(100),
            time: "2026-12-24 10:00".into(),
            is_fiscal: None
        }
        .json_body(),
        json!({"spot_id": 3, "user_id": 7, "amount": 100, "time": "2026-12-24 10:00"})
    );
    assert_eq!(
        CloseCashShiftParams {
            cash_shift_id: 42,
            user_id: 8,
            amount: RawNumber::Integer(101),
            time: "2026-12-24 11:00".into(),
            is_fiscal: Some(1),
            comment: Some("done".into())
        }
        .json_body(),
        json!({"cash_shift_id": 42, "user_id": 8, "amount": 101, "time": "2026-12-24 11:00", "is_fiscal": 1, "comment": "done"})
    );
    assert_eq!(
        CreateCashShiftTransactionParams {
            cash_shift_id: 42,
            type_id: 2,
            category_id: 9,
            user_id: 7,
            amount: RawNumber::Integer(1),
            time: "2026-12-24 10:01".into(),
            is_fiscal: None,
            comment: Some("PROBE".into())
        }
        .json_body(),
        json!({"cash_shift_id": 42, "type_id": 2, "category_id": 9, "user_id": 7, "amount": 1, "time": "2026-12-24 10:01", "comment": "PROBE"})
    );
    assert_eq!(
        RemoveCashShiftTransactionParams {
            cash_shift_transaction_id: 11
        }
        .json_body(),
        json!({"cash_shift_transaction_id": 11})
    );
}

#[test]
fn ack_parsers_accept_recorded_shapes() {
    assert_eq!(
        parse_response_object_id(
            &json!({"response": {"cash_shift_id": 42}}),
            "finance.openCashShift",
            "cash_shift_id"
        )
        .unwrap(),
        42
    );
    assert_eq!(
        parse_response_object_id(
            &json!({"response": {"cash_shift_transaction_id": "11"}}),
            "finance.createCashShiftTransaction",
            "cash_shift_transaction_id"
        )
        .unwrap(),
        11
    );
    assert!(parse_response_bool_ack(&json!({"response": true}), "finance.closeCashShift").unwrap());
}

#[test]
fn ack_parsers_map_malformed_acks_to_outcome_unknown() {
    for envelope in [
        json!({"response": {}}),
        json!({"response": {"cash_shift_id": "abc"}}),
        json!({"response": 42}),
        json!({}),
    ] {
        assert!(matches!(
            parse_response_object_id(&envelope, "finance.openCashShift", "cash_shift_id"),
            Err(PosterError::OutcomeUnknown { .. })
        ));
    }
    for envelope in [
        json!({"response": "yes"}),
        json!({"response": 1}),
        json!({}),
    ] {
        assert!(matches!(
            parse_response_bool_ack(&envelope, "finance.closeCashShift"),
            Err(PosterError::OutcomeUnknown { .. })
        ));
    }
}

#[test]
fn parses_string_typed_finance_transaction_list_shape() {
    let v = json!({"transaction_id": "901", "account_id": "5", "user_id": "7", "category_id": "16", "type": "1", "amount": "10000", "balance": "25000", "date": "2026-12-24 10:00:00", "recipient_type": "1", "recipient_id": "9", "binding_type": "1", "binding_id": "3", "comment": "probe", "account_name": "Cash", "category_name": "Income", "currency_symbol": "UAH", "agreement_date": "2026-12-24 10:00:00", "supplier_name": null});
    let tr = parse_finance_transaction(&v).unwrap();
    assert_eq!(tr.transaction_id, 901);
    assert_eq!(tr.account_id, Some(5));
    assert_eq!(tr.category_id, Some(16));
    assert_eq!(tr.type_, Some(1));
    assert_eq!(tr.amount, Some(RawNumber::Integer(10000)));
    assert_eq!(tr.balance, Some(RawNumber::Integer(25000)));
    assert_eq!(tr.category_name.as_deref(), Some("Income"));
    assert_eq!(tr.supplier_name, None);
    assert!(tr.extra.is_empty());
}

#[test]
fn parses_numeric_finance_transaction_single_shape_and_preserves_unknown() {
    let v = json!({"transaction_id": 902, "account_id": 5, "user_id": 7, "category_id": 16, "type": 1, "amount": 10000, "balance": 25000, "date": "2026-12-24 10:00:00", "recipient_type": 1, "recipient_id": 9, "binding_type": 1, "binding_id": 3, "comment": "probe", "account_name": "Cash", "category_name": "Income", "currency_symbol": "UAH", "agreement_date": "2026-12-24 10:00:00", "supplier_name": "Acme", "future_field": [1, 2]});
    let tr = parse_finance_transaction(&v).unwrap();
    assert_eq!(tr.transaction_id, 902);
    assert_eq!(tr.amount, Some(RawNumber::Integer(10000)));
    assert_eq!(tr.supplier_name.as_deref(), Some("Acme"));
    assert_eq!(tr.extra.get("future_field"), Some(&json!([1, 2])));
}

#[test]
fn parses_decimal_amount_raw_and_legacy_category_nam_fallback() {
    let v = json!({"transaction_id": 903, "amount": "12.50", "balance": 100.5, "category_nam": "Legacy"});
    let tr = parse_finance_transaction(&v).unwrap();
    assert_eq!(tr.amount, Some(RawNumber::Raw(json!("12.50"))));
    assert_eq!(tr.balance, Some(RawNumber::Raw(json!(100.5))));
    assert_eq!(tr.category_name.as_deref(), Some("Legacy"));
}

#[test]
fn parse_finance_transaction_rejects_bad_shapes() {
    assert!(parse_finance_transaction(&json!({"account_id": 5})).is_err());
    assert!(parse_finance_transaction(&json!([1])).is_err());
    assert!(parse_finance_transaction(&json!({"transaction_id": 1, "type": "abc"})).is_err());
}

#[test]
fn get_transactions_query_pairs_preserve_wire_names_and_omit_unset() {
    assert!(GetTransactionsParams::default().query_pairs().is_empty());
    assert_eq!(
        GetTransactionsParams {
            account_id: Some(5),
            category_id: Some(16),
            type_: Some(1),
            account_type: Some("3".into()),
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
            pretty: Some("1".into()),
            timezone: Some("client".into()),
        }
        .query_pairs(),
        vec![
            ("account_id".to_string(), "5".to_string()),
            ("category_id".to_string(), "16".to_string()),
            ("type".to_string(), "1".to_string()),
            ("account_type".to_string(), "3".to_string()),
            ("dateFrom".to_string(), "20261201".to_string()),
            ("dateTo".to_string(), "20261224".to_string()),
            ("pretty".to_string(), "1".to_string()),
            ("timezone".to_string(), "client".to_string()),
        ]
    );
    assert_eq!(
        GetTransactionParams {
            transaction_id: Some(901)
        }
        .query_pairs(),
        vec![("transaction_id".to_string(), "901".to_string())]
    );
    assert!(GetTransactionParams::default().query_pairs().is_empty());
}

#[test]
fn create_and_update_transactions_json_bodies_match_recorded_wire_shape() {
    assert_eq!(
        CreateTransactionsParams {
            id: None,
            type_: 1,
            category: "16".into(),
            user_id: Some(7),
            date: Some("2026-12-24 10:00:00".into()),
            comment: Some("PROBE".into()),
            agreement_date: None,
            amount_from: None,
            account_from: None,
            amount_to: RawNumber::Integer(100),
            account_to: "5".into(),
        }
        .json_body(),
        json!({"type": 1, "category": "16", "user_id": 7, "date": "2026-12-24 10:00:00", "comment": "PROBE", "amount_to": 100, "account_to": "5"})
    );
    assert_eq!(
        CreateTransactionsParams {
            id: Some(2),
            type_: 2,
            category: "16".into(),
            user_id: None,
            date: None,
            comment: None,
            agreement_date: Some("2026-12-24 10:00:00".into()),
            amount_from: Some(RawNumber::Integer(50)),
            account_from: Some("4".into()),
            amount_to: RawNumber::Raw(json!("12.50")),
            account_to: "5".into(),
        }
        .json_body(),
        json!({"id": 2, "type": 2, "category": "16", "agreement_date": "2026-12-24 10:00:00", "amount_from": 50, "account_from": "4", "amount_to": "12.50", "account_to": "5"})
    );
    assert_eq!(
        UpdateTransactionsParams {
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
        }
        .json_body(),
        json!({"transaction_id": 901, "type": 1, "category": "16", "date": "2026-12-24 11:00:00", "comment": "updated", "amount_to": 101, "account_to": "5"})
    );
    assert_eq!(
        UpdateTransactionsParams {
            transaction_id: 901,
            ..Default::default()
        }
        .json_body(),
        json!({"transaction_id": 901})
    );
}

#[test]
fn response_number_id_accepts_numeric_and_string_acks_only() {
    assert_eq!(
        parse_response_number_id(&json!({"response": 901}), "finance.createTransactions").unwrap(),
        901
    );
    assert_eq!(
        parse_response_number_id(&json!({"response": "901"}), "finance.updateTransactions")
            .unwrap(),
        901
    );
    for envelope in [
        json!({"response": {}}),
        json!({"response": "abc"}),
        json!({"response": true}),
        json!({"response": null}),
        json!({}),
    ] {
        assert!(
            matches!(
                parse_response_number_id(&envelope, "finance.createTransactions"),
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{envelope}"
        );
    }
}

#[test]
fn parses_string_typed_finance_account_with_spots() {
    let v = json!({"account_id": "3", "name": "Cash", "currency_id": "1", "type": "3", "balance": "1250", "balance_start": "1000", "percent_acquiring": "2.5", "currency_symbol": "h", "currency_code_iso": "UAH", "currency_code": "980", "spots": [{"spot_id": 1}, {"spot_id": "2"}], "future_field": 1});
    let account = parse_finance_account(&v).unwrap();
    assert_eq!(account.account_id, 3);
    assert_eq!(account.type_, Some(3));
    assert_eq!(account.balance, Some(RawNumber::Integer(1250)));
    assert_eq!(
        account.percent_acquiring,
        Some(RawNumber::Raw(json!("2.5")))
    );
    assert_eq!(account.spots.as_ref().map(Vec::len), Some(2));
    assert_eq!(account.extra.get("future_field"), Some(&json!(1)));
}

#[test]
fn parses_numeric_finance_account_without_spots() {
    let v = json!({"account_id": 4, "name": "Card", "type": 2, "balance": 900, "balance_start": 0, "currency_id": 1, "currency_name": "Hryvnia"});
    let account = parse_finance_account(&v).unwrap();
    assert_eq!(account.balance, Some(RawNumber::Integer(900)));
    assert_eq!(account.spots, None);
    assert_eq!(account.currency_name.as_deref(), Some("Hryvnia"));
}

#[test]
fn parse_finance_account_rejects_bad_shapes() {
    assert!(parse_finance_account(&json!({"name": "x"})).is_err());
    assert!(parse_finance_account(&json!([1])).is_err());
    assert!(parse_finance_account(&json!({"account_id": 1, "spots": 3})).is_err());
    assert!(parse_finance_account(&json!({"account_id": 1, "type": "abc"})).is_err());
}

#[test]
fn parses_finance_category_plural_operations() {
    let v = json!({"category_id": "9", "name": "Costs", "parent_id": "0", "operations": "2", "action": "14", "visible_pnl": "1", "pnl_group": "2", "delete": "0"});
    let category = parse_finance_category(&v).unwrap();
    assert_eq!(category.category_id, 9);
    assert_eq!(category.operations, Some(2));
    assert_eq!(category.action, Some(14));
    assert_eq!(category.deleted, Some(0));
}

#[test]
fn parses_finance_category_singular_operation_fallback() {
    let v =
        json!({"category_id": 10, "name": "Income", "parent_id": 0, "operation": 1, "action": 0});
    let category = parse_finance_category(&v).unwrap();
    assert_eq!(category.operations, Some(1));
}

#[test]
fn parse_finance_category_rejects_bad_shapes() {
    assert!(parse_finance_category(&json!({"name": "x"})).is_err());
    assert!(parse_finance_category(&json!([1])).is_err());
    assert!(parse_finance_category(&json!({"category_id": 1, "operations": "abc"})).is_err());
}

#[test]
fn parses_finance_report_periods_and_categories() {
    let v = json!({
        "periods": [{"title": "2026-12", "start": 1767225600, "end": 1769904000}],
        "categories": {
            "2": {"category_id": "2", "name": "Income", "parent_id": "0", "operations": "3", "action": "0", "delete": "0", "left": "1", "right": "8", "level": "0", "visible_pnl": "1", "pnl_group": "1", "currency_symbol": "h", "amounts": {"2026-12": 12300}, "future_field": true}
        }
    });
    let report = parse_finance_report(&v).unwrap();
    assert_eq!(report.periods.len(), 1);
    assert_eq!(report.periods[0].title.as_deref(), Some("2026-12"));
    assert_eq!(report.periods[0].start, Some(1767225600));
    let category = &report.categories["2"];
    assert_eq!(category.category_id, 2);
    assert_eq!(category.operations, Some(3));
    assert_eq!(category.left, Some(1));
    assert_eq!(category.amounts, Some(json!({"2026-12": 12300})));
    assert_eq!(category.extra.get("future_field"), Some(&json!(true)));
}

#[test]
fn parses_finance_report_category_id_from_map_key() {
    let v = json!({"periods": [], "categories": {"7": {"name": "Costs", "operations": "2"}}});
    let report = parse_finance_report(&v).unwrap();
    assert_eq!(report.categories["7"].category_id, 7);
}

#[test]
fn parse_finance_report_rejects_bad_shapes() {
    assert!(parse_finance_report(&json!({"categories": {}})).is_err());
    assert!(parse_finance_report(&json!({"periods": []})).is_err());
    assert!(parse_finance_report(&json!([1])).is_err());
}

#[test]
fn new_query_pairs_preserve_wire_names_and_omit_unset() {
    assert_eq!(
        GetAccountsParams { type_: Some(2) }.query_pairs(),
        vec![("type".to_string(), "2".to_string())]
    );
    assert!(GetAccountsParams::default().query_pairs().is_empty());
    assert_eq!(
        GetAccountParams {
            account_id: 3,
            type_: Some(1)
        }
        .query_pairs(),
        vec![
            ("type".to_string(), "1".to_string()),
            ("account_id".to_string(), "3".to_string())
        ]
    );
    assert!(GetFinanceCategoriesParams.query_pairs().is_empty());
    assert_eq!(
        GetReportParams {
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
            account_id: Some(3),
            period: Some("3".into()),
        }
        .query_pairs(),
        vec![
            ("dateFrom".to_string(), "20261201".to_string()),
            ("dateTo".to_string(), "20261224".to_string()),
            ("account_id".to_string(), "3".to_string()),
            ("period".to_string(), "3".to_string()),
        ]
    );
    assert!(GetReportParams::default().query_pairs().is_empty());
}

#[test]
fn new_json_bodies_match_recorded_wire_shape() {
    assert_eq!(
        CreateAccountParams {
            account_name: "Cash".into(),
            type_: 3,
            balance_start: Some(RawNumber::Integer(1000)),
            currency_id: 1,
        }
        .json_body(),
        json!({"account_name": "Cash", "type": 3, "balance_start": 1000, "currency_id": 1})
    );
    assert_eq!(
        UpdateAccountParams {
            account_id: 3,
            account_name: Some("Cash 2".into()),
            type_: None,
            balance_start: Some(RawNumber::Raw(json!("10.50"))),
            currency_id: None,
        }
        .json_body(),
        json!({"account_id": 3, "account_name": "Cash 2", "balance_start": "10.50"})
    );
    assert_eq!(
        CreateFinanceCategoryParams {
            category_name: "Costs".into(),
            category_parent: Some(0),
            operations_in: Some(1),
            operations_out: Some(1),
            visible_pnl: Some(1),
            pnl_group: Some(2),
        }
        .json_body(),
        json!({"category_name": "Costs", "category_parent": 0, "operations_in": 1, "operations_out": 1, "visible_pnl": 1, "pnl_group": 2})
    );
    assert_eq!(
        UpdateFinanceCategoryParams {
            category_id: 9,
            category_name: "Costs".into(),
            category_parent: None,
            operations_in: None,
            operations_out: Some(1),
            visible_pnl: None,
            pnl_group: Some(2),
        }
        .json_body(),
        json!({"category_id": 9, "category_name": "Costs", "operations_out": 1, "pnl_group": 2})
    );
}

#[test]
fn bare_id_ack_accepts_number_and_string_shapes() {
    assert_eq!(
        parse_response_bare_id(&json!({"response": 42}), "finance.createAccount").unwrap(),
        42
    );
    assert_eq!(
        parse_response_bare_id(&json!({"response": "77"}), "finance.updateAccount").unwrap(),
        77
    );
}

#[test]
fn bare_id_ack_maps_malformed_acks_to_outcome_unknown() {
    for envelope in [
        json!({"response": {}}),
        json!({"response": {"account_id": 42}}),
        json!({"response": "abc"}),
        json!({"response": true}),
        json!({}),
    ] {
        assert!(matches!(
            parse_response_bare_id(&envelope, "finance.createAccount"),
            Err(PosterError::OutcomeUnknown { .. })
        ));
    }
}

#[test]
fn parses_numeric_tax_shape() {
    let v = json!({"tax_id": 3, "country": "UA", "tax_name": "VAT", "tax_value": 20, "type": 3, "fixed": 0, "fiscal": 0, "fiscal_program": 0, "item_type": 1, "delete": 0});
    let tax = parse_finance_tax(&v).unwrap();
    assert_eq!(tax.tax_id, 3);
    assert_eq!(tax.country.as_deref(), Some("UA"));
    assert_eq!(tax.tax_name.as_deref(), Some("VAT"));
    assert_eq!(tax.tax_value, Some(RawNumber::Integer(20)));
    assert_eq!(tax.type_, Some(3));
    assert_eq!(tax.fiscal_program, Some(0));
    assert_eq!(tax.item_type, Some(1));
    assert_eq!(tax.deleted, Some(0));
    assert!(tax.extra.is_empty());
}

#[test]
fn parses_string_typed_tax_and_keeps_decimal_value_raw() {
    let v = json!({"tax_id": "4", "country": "UA", "tax_name": "Sales", "tax_value": "20.5", "type": "1", "fiscal": "1", "fiscal_program": "2", "fixed": "0", "delete": "0", "future_field": true});
    let tax = parse_finance_tax(&v).unwrap();
    assert_eq!(tax.tax_id, 4);
    assert_eq!(tax.tax_value, Some(RawNumber::Raw(json!("20.5"))));
    assert_eq!(tax.type_, Some(1));
    assert_eq!(tax.fiscal, Some(1));
    assert_eq!(tax.fiscal_program, Some(2));
    assert_eq!(tax.deleted, Some(0));
    assert_eq!(tax.extra.get("future_field"), Some(&json!(true)));
}

#[test]
fn parse_finance_tax_rejects_bad_shapes() {
    assert!(parse_finance_tax(&json!({"tax_name": "VAT"})).is_err());
    assert!(parse_finance_tax(&json!([1])).is_err());
    assert!(parse_finance_tax(&json!({"tax_id": "abc"})).is_err());
    assert!(parse_finance_tax(&json!({"tax_id": 1, "type": "abc"})).is_err());
}

#[test]
fn tax_query_pairs_preserve_wire_names() {
    assert!(GetTaxesParams.query_pairs().is_empty());
    assert_eq!(
        GetTaxParams { tax_id: 3 }.query_pairs(),
        vec![("tax_id".to_string(), "3".to_string())]
    );
}

#[test]
fn tax_json_bodies_match_recorded_wire_shape() {
    assert_eq!(
        CreateTaxParams {
            name: "VAT".into(),
            value: RawNumber::Integer(20),
            type_: 3,
            fiscal: Some(0),
            fiscal_program: Some(RawNumber::Raw(json!("0"))),
        }
        .json_body(),
        json!({"name": "VAT", "value": 20, "type": 3, "fiscal": 0, "fiscal_program": "0"})
    );
    assert_eq!(
        CreateTaxParams {
            name: "Sales".into(),
            value: RawNumber::Raw(json!(7.5)),
            type_: 1,
            fiscal: None,
            fiscal_program: None,
        }
        .json_body(),
        json!({"name": "Sales", "value": 7.5, "type": 1})
    );
    assert_eq!(
        UpdateTaxParams {
            tax_id: 3,
            name: "VAT renamed".into(),
            value: RawNumber::Integer(21),
            type_: 3,
            fiscal: Some(1),
            fiscal_program: Some(RawNumber::Integer(2)),
        }
        .json_body(),
        json!({"tax_id": 3, "name": "VAT renamed", "value": 21, "type": 3, "fiscal": 1, "fiscal_program": 2})
    );
    assert_eq!(
        RemoveTaxParams { tax_id: 3 }.json_body(),
        json!({"tax_id": 3})
    );
}

#[test]
fn tax_object_id_ack_accepts_number_and_string_shapes() {
    assert_eq!(
        parse_response_object_id(
            &json!({"response": {"tax_id": 42}}),
            "finance.createTax",
            "tax_id"
        )
        .unwrap(),
        42
    );
    assert_eq!(
        parse_response_object_id(
            &json!({"response": {"tax_id": "77"}}),
            "finance.updateTax",
            "tax_id"
        )
        .unwrap(),
        77
    );
}

#[test]
fn tax_object_id_ack_maps_malformed_acks_to_outcome_unknown() {
    for envelope in [
        json!({"response": 42}),
        json!({"response": "42"}),
        json!({"response": {"tax_name": "VAT"}}),
        json!({"response": {}}),
        json!({}),
    ] {
        assert!(matches!(
            parse_response_object_id(&envelope, "finance.createTax", "tax_id"),
            Err(PosterError::OutcomeUnknown { .. })
        ));
    }
}

#[test]
fn remove_tax_bool_ack_maps_malformed_acks_to_outcome_unknown() {
    assert!(parse_response_bool_ack(&json!({"response": true}), "finance.removeTax").unwrap());
    for envelope in [
        json!({"response": 1}),
        json!({"response": "true"}),
        json!({}),
    ] {
        assert!(matches!(
            parse_response_bool_ack(&envelope, "finance.removeTax"),
            Err(PosterError::OutcomeUnknown { .. })
        ));
    }
}
