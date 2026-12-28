use super::*;
use crate::error::PosterError;
use serde_json::json;

#[test]
fn query_pairs_encode_required_and_optional() {
    assert_eq!(
        GetTransactionsListParams {
            date_from: "2026-12-24".into(),
            date_to: "2026-12-25".into(),
            per_page: Some(10),
            page: Some(1)
        }
        .query_pairs(),
        vec![
            ("date_from".to_string(), "2026-12-24".to_string()),
            ("date_to".to_string(), "2026-12-25".to_string()),
            ("per_page".to_string(), "10".to_string()),
            ("page".to_string(), "1".to_string())
        ]
    );
    assert_eq!(
        GetTransactionsWriteOffsParams {
            date_from: "2026-12-24".into(),
            date_to: "2026-12-25".into(),
            ..Default::default()
        }
        .query_pairs(),
        vec![
            ("date_from".to_string(), "2026-12-24".to_string()),
            ("date_to".to_string(), "2026-12-25".to_string())
        ]
    );
    assert_eq!(
        GetTransactionDishCompositionParams {
            transaction_id: 6,
            product_id: 3,
            modificator_id: Some(0)
        }
        .query_pairs(),
        vec![
            ("transaction_id".to_string(), "6".to_string()),
            ("product_id".to_string(), "3".to_string()),
            ("modificator_id".to_string(), "0".to_string())
        ]
    );
}

#[test]
fn parses_transactions_page_string_money_and_null_print_fiscal() {
    let product = json!({"product_id": 3, "modification_id": 0, "type": 2, "workshop_id": 1, "num": 1, "product_sum": "10", "payed_sum": "10", "cert_sum": "0", "bonus_sum": "0", "bonus_accrual": "0", "round_sum": "0", "discount": 0, "print_fiscal": 0, "tax_id": 1, "tax_value": 20, "tax_type": 1, "tax_fiscal": 0, "tax_sum": "2", "product_cost": "3"});
    let row = json!({"transaction_id": 4, "table_id": 0, "spot_id": 1, "client_id": null, "sum": "10", "payed_sum": "10", "payed_cash": "10", "payed_card": "0", "payed_cert": "0", "payed_bonus": "0", "payed_third_party": "0", "round_sum": "0", "pay_type": 1, "reason": 0, "tip_sum": "0", "bonus": 0, "discount": 0, "print_fiscal": null, "date_close": "2026-12-24 10:00:00", "payed_card_type": 1, "total_profit": 5, "auto_accept": true, "products": [product]});
    let page = parse_transactions_page(&json!({"count": 1, "page": {"per_page": 10, "page": 1, "count": 1}, "data": [row], "future_top": 1})).unwrap();
    assert_eq!(page.count, Some(1));
    assert_eq!(page.page.as_ref().map(|p| p.per_page), Some(Some(10)));
    let row = &page.data[0];
    assert_eq!(row.transaction_id, Some(4));
    assert_eq!(row.sum, Some(RawNumber::Integer(10)));
    assert_eq!(row.payed_cash, Some(RawNumber::Integer(10)));
    assert_eq!(row.print_fiscal, None);
    assert_eq!(row.client_id, None);
    assert_eq!(row.extra.get("auto_accept"), Some(&json!(true)));
    assert_eq!(row.extra.get("total_profit"), Some(&json!(5)));
    assert_eq!(page.extra.get("future_top"), Some(&json!(1)));
    assert_eq!(row.products[0].product_sum, Some(RawNumber::Integer(10)));
    assert_eq!(row.products[0].extra.get("product_cost"), Some(&json!("3")));
}

#[test]
fn non_integer_money_is_kept_raw_never_float() {
    let page = parse_transactions_page(&json!({"count": 1, "page": {"per_page": 10, "page": 1, "count": 1}, "data": [{"transaction_id": 4, "sum": "10.50", "tip_sum": 0.5, "products": []}]})).unwrap();
    assert_eq!(page.data[0].sum, Some(RawNumber::Raw(json!("10.50"))));
    assert_eq!(page.data[0].tip_sum, Some(RawNumber::Raw(json!(0.5))));
    let comp = parse_dish_composition(&json!({"transaction_id": 6, "product_id": 3, "modificator_id": 0, "num": "1.0000000", "ingredients": [{"ingredient_id": 1, "type": 1, "weight": "2.5000000"}]} )).unwrap();
    assert_eq!(comp.num, Some(RawNumber::Raw(json!("1.0000000"))));
    assert_eq!(
        comp.ingredients[0].weight,
        Some(RawNumber::Raw(json!("2.5000000")))
    );
}

#[test]
fn wrong_shaped_page_and_row_are_invalid_response() {
    assert!(matches!(
        parse_transactions_page(&json!([1])),
        Err(PosterError::InvalidResponse { .. })
    ));
    assert!(matches!(
        parse_transactions_page(&json!({"count": 1, "data": {}})),
        Err(PosterError::InvalidResponse { .. })
    ));
    assert!(matches!(
        parse_transaction_row(&json!({"transaction_id": "x"})),
        Err(PosterError::InvalidResponse { .. })
    ));
    assert!(matches!(
        parse_transactions_write_offs_page(&json!({"data": [{"write_offs": {}}]})),
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[test]
fn parses_write_offs_and_dish_composition() {
    let page = parse_transactions_write_offs_page(&json!({"count": 1, "page": {"per_page": 10, "page": 1, "count": 1}, "data": [{"transaction_id": 4, "write_offs": [{"write_off_id": 1, "storage_id": 1, "product_id": 3, "modificator_id": 0, "ingredient_id": 2, "prepack_id": 0, "cost": "5", "cost_netto": 4, "weight": 2, "unit": "kg", "reason": "spoilage"}]}]})).unwrap();
    assert_eq!(page.data[0].write_offs[0].cost, Some(RawNumber::Integer(5)));
    assert_eq!(page.data[0].write_offs[0].unit.as_deref(), Some("kg"));
    let comp = parse_dish_composition(&json!({"transaction_id": 6, "product_id": 3, "modificator_id": 0, "num": 1, "ingredients": [{"ingredient_id": 1, "type": 2, "weight": 6}]} )).unwrap();
    assert_eq!(comp.ingredients.len(), 1);
    assert_eq!(comp.ingredients[0].type_, Some(2));
}

#[test]
fn create_order_body_uses_rest_camel_case() {
    let body = CreateOrderParams {
        spot_id: 1,
        table_id: None,
        waiter_id: None,
        guests_count: Some(1),
        service_mode: Some(3),
        auto_accept: Some(false),
        client: None,
        comment: Some("PROBE-TXN".into()),
        products: vec![CreateOrderProductInput {
            id: 1,
            count: RawNumber::Integer(1),
            price: None,
            modificator_id: None,
            modification: None,
            comment: None,
        }],
        delivery: None,
        payments: None,
        acquirer_payments: None,
    }
    .json_body();
    assert_eq!(
        body,
        json!({"spotId": 1, "guestsCount": 1, "serviceMode": 3, "autoAccept": false, "comment": "PROBE-TXN", "products": [{"id": 1, "count": 1}]})
    );
}

#[test]
fn parses_created_order_and_rejects_malformed_ack_as_unknown() {
    let order = parse_created_order_ack(&json!({"response": {"id": 4, "status": 1, "payType": 0, "sum": 10, "spotId": 1, "tableId": 0, "waiterId": 0, "guestsCount": 1, "serviceMode": 3, "client": {}, "comment": "PROBE", "products": [{"id": 1, "count": 1, "price": 10}], "delivery": {}}}), "transactions.createOrder").unwrap();
    assert_eq!(order.id, Some(4));
    assert_eq!(order.sum, Some(RawNumber::Integer(10)));
    for ack in [
        json!({"response": "ok"}),
        json!({"response": 42}),
        json!({"response": null}),
        json!({}),
    ] {
        assert!(
            matches!(parse_created_order_ack(&ack, "transactions.createOrder"), Err(PosterError::OutcomeUnknown { operation }) if operation == "transactions.createOrder")
        );
    }
}

#[test]
fn create_transaction_body_and_string_tablet_id() {
    let params = CreateTransactionParams {
        spot_id: 1,
        spot_tablet_id: 1,
        table_id: Some(0),
        user_id: 3,
        guests_count: Some(1),
        service_mode: Some(1),
        time: None,
    };
    assert_eq!(
        params.json_body(),
        json!({"spot_id": 1, "spot_tablet_id": 1, "table_id": 0, "user_id": 3, "guests_count": 1, "service_mode": 1})
    );
    let created = parse_created_transaction_ack(
        &json!({"response": {"transaction_id": 5, "transaction_tablet_id": "1798141399215"}}),
        "transactions.createTransaction",
    )
    .unwrap();
    assert_eq!(created.transaction_id, 5);
    assert_eq!(created.transaction_tablet_id, "1798141399215");
    let numeric = parse_created_transaction_ack(
        &json!({"response": {"transaction_id": 5, "transaction_tablet_id": 1798141399215_i64}}),
        "transactions.createTransaction",
    )
    .unwrap();
    assert_eq!(numeric.transaction_tablet_id, "1798141399215");
    assert!(matches!(
        parse_created_transaction_ack(
            &json!({"response": {"transaction_id": 5}}),
            "transactions.createTransaction"
        ),
        Err(PosterError::OutcomeUnknown { .. })
    ));
}

#[test]
fn mutation_bodies_use_mapped_snake_case_names() {
    assert_eq!(
        AddTransactionProductParams {
            spot_id: 1,
            spot_tablet_id: 1,
            transaction_id: 4,
            product_id: 3,
            modificator_id: Some(0),
            modification: None,
            price: None,
            time: None,
            guest_number: None
        }
        .json_body(),
        json!({"spot_id": 1, "spot_tablet_id": 1, "transaction_id": 4, "product_id": 3, "modificator_id": 0})
    );
    assert_eq!(
        CloseTransactionParams {
            spot_id: 1,
            spot_tablet_id: 1,
            transaction_id: 4,
            payed_cash: Some(RawNumber::Integer(10)),
            payed_card: Some(RawNumber::Integer(0)),
            payed_cert: None,
            tip_included: None,
            tip_sum: None,
            reason: None,
            print_fiscal: Some(0),
            time: None,
            payment_method_id: None,
            acquirer_payments: None
        }
        .json_body(),
        json!({"spot_id": 1, "spot_tablet_id": 1, "transaction_id": 4, "payed_cash": 10, "payed_card": 0, "print_fiscal": 0})
    );
    assert_eq!(
        RemoveTransactionParams {
            spot_tablet_id: 1,
            transaction_id: 4,
            user_id: Some(3),
            time: None
        }
        .json_body(),
        json!({"spot_tablet_id": 1, "transaction_id": 4, "user_id": 3})
    );
    assert_eq!(
        UpdateTransactionParams {
            spot_id: 1,
            spot_tablet_id: 1,
            transaction_id: 4,
            courier_id: None,
            processing_status: None,
            comment: Some("c".into()),
            delivery_price: None
        }
        .json_body(),
        json!({"spot_id": 1, "spot_tablet_id": 1, "transaction_id": 4, "comment": "c"})
    );
    assert_eq!(
        ChangeProductCommentParams {
            spot_id: 1,
            spot_tablet_id: 1,
            transaction_id: 4,
            product_id: 1,
            modificator_id: None,
            modification: None,
            comment: "Without onion".into(),
            time: None,
            guest_number: None
        }
        .json_body(),
        json!({"spot_id": 1, "spot_tablet_id": 1, "transaction_id": 4, "product_id": 1, "comment": "Without onion"})
    );
}

#[test]
fn err_code_ack_accepts_zero_and_update_uses_error_code_key() {
    assert!(parse_err_code_ack(
        &json!({"response": {"err_code": 0}}),
        "transactions.closeTransaction",
        "err_code"
    )
    .unwrap());
    assert!(parse_err_code_ack(
        &json!({"response": {"error_code": 0}}),
        "transactions.updateTransaction",
        "error_code"
    )
    .unwrap());
    for ack in [
        json!({"response": {"err_code": 1}}),
        json!({"response": {}}),
        json!({"response": null}),
        json!({}),
    ] {
        assert!(matches!(
            parse_err_code_ack(&ack, "transactions.closeTransaction", "err_code"),
            Err(PosterError::OutcomeUnknown { .. })
        ));
    }
    assert_eq!(
        parse_added_transaction_product_ack(
            &json!({"response": {"transaction_product": 5}}),
            "transactions.addTransactionProduct"
        )
        .unwrap(),
        5
    );
    assert!(matches!(
        parse_added_transaction_product_ack(
            &json!({"response": {"err_code": 0}}),
            "transactions.addTransactionProduct"
        ),
        Err(PosterError::OutcomeUnknown { .. })
    ));
}

#[test]
fn strict_int_fields_reject_non_integer_strings() {
    let err = parse_transaction_row(&json!({"transaction_id": 1, "table_id": "abc"})).unwrap_err();
    assert!(
        matches!(err, PosterError::InvalidResponse { .. }),
        "{err:?}"
    );
    let err = parse_transaction_row(&json!({"transaction_id": 1, "pay_type": "abc"})).unwrap_err();
    assert!(
        matches!(err, PosterError::InvalidResponse { .. }),
        "{err:?}"
    );
}
