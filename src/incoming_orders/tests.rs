use super::*;
use crate::error::PosterError;
use serde_json::json;

#[test]
fn parses_string_typed_live_fields_and_preserves_unknown() {
    let v = json!({
        "incoming_order_id": "42",
        "type": "1",
        "spot_id": 1,
        "status": "0",
        "client_id": "7",
        "first_name": "Probe",
        "phone": "+380000000000",
        "table_id": null,
        "comment": "PROBE",
        "created_at": "2026-12-24 10:00:00",
        "delivery_price": "1500",
        "products": [{"io_product_id": "9", "product_id": 1, "count": "2", "price": 100, "future": true}],
        "future_field": {"nested": 1}
    });
    let order = parse_incoming_order(&v).unwrap();
    assert_eq!(order.incoming_order_id, 42);
    assert_eq!(order.type_, Some(1));
    assert_eq!(order.spot_id, Some(1));
    assert_eq!(order.status, Some(0));
    assert_eq!(order.client_id, Some(7));
    assert_eq!(order.table_id, None);
    assert_eq!(order.delivery_price, Some(RawNumber::Integer(1500)));
    assert_eq!(order.products.len(), 1);
    assert_eq!(order.products[0].io_product_id, Some(9));
    assert_eq!(order.products[0].count, Some(RawNumber::Integer(2)));
    assert_eq!(order.products[0].price, Some(RawNumber::Integer(100)));
    assert_eq!(order.products[0].extra.get("future"), Some(&json!(true)));
    assert_eq!(order.extra.get("future_field"), Some(&json!({"nested": 1})));
}

#[test]
fn non_integer_money_is_kept_raw_never_float() {
    let order = parse_incoming_order(&json!({
        "incoming_order_id": 1,
        "delivery_price": "12.5",
        "products": [{"product_id": 1, "price": 10.5}]
    }))
    .unwrap();
    assert_eq!(order.delivery_price, Some(RawNumber::Raw(json!("12.5"))));
    assert_eq!(order.products[0].price, Some(RawNumber::Raw(json!(10.5))));
}

#[test]
fn decimal_string_product_count_is_kept_raw() {
    let order = parse_incoming_order(&json!({
        "incoming_order_id": 1,
        "products": [{"product_id": 1, "count": "1.0000000", "m": "2.5000000"}]
    }))
    .unwrap();
    assert_eq!(
        order.products[0].count,
        Some(RawNumber::Raw(json!("1.0000000")))
    );
    assert_eq!(
        order.products[0].m,
        Some(RawNumber::Raw(json!("2.5000000")))
    );
}

#[test]
fn missing_or_non_object_order_is_invalid_response() {
    assert!(matches!(
        parse_incoming_order(&json!({"spot_id": 1})),
        Err(PosterError::InvalidResponse { .. })
    ));
    assert!(matches!(
        parse_incoming_order(&json!([1])),
        Err(PosterError::InvalidResponse { .. })
    ));
    assert!(matches!(
        parse_incoming_order(&json!({"incoming_order_id": "abc"})),
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[test]
fn wrong_typed_optional_fields_are_invalid_response() {
    assert!(matches!(
        parse_incoming_order(&json!({"incoming_order_id": 1, "status": "x"})),
        Err(PosterError::InvalidResponse { .. })
    ));
    assert!(matches!(
        parse_incoming_order(&json!({"incoming_order_id": 1, "products": {}})),
        Err(PosterError::InvalidResponse { .. })
    ));
    assert!(matches!(
        parse_reservation_table(&json!({"table_id": "x"})),
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[test]
fn parses_reservation_table_string_typed_num() {
    let table = parse_reservation_table(&json!({
        "table_id": 5, "table_num": "12", "spot_id": "1", "hall_id": 2, "table_capacity": 4, "extra_field": "yes"
    }))
    .unwrap();
    assert_eq!(table.table_id, Some(5));
    assert_eq!(table.table_num.as_deref(), Some("12"));
    assert_eq!(table.spot_id, Some(1));
    assert_eq!(table.table_capacity, Some(4));
    assert_eq!(table.extra.get("extra_field"), Some(&json!("yes")));
}

#[test]
fn created_ack_decodes_full_order_object() {
    let order = parse_created_incoming_order(
        &json!({"response": {"incoming_order_id": 11, "spot_id": 1, "status": 0}}),
        "incomingOrders.createIncomingOrder",
    )
    .unwrap();
    assert_eq!(order.incoming_order_id, 11);
    assert_eq!(order.status, Some(0));
}

#[test]
fn malformed_created_ack_is_outcome_unknown_never_invalid_response() {
    for envelope in [
        json!({"response": "ok"}),
        json!({"response": 42}),
        json!({"response": [1]}),
        json!({"response": {"spot_id": 1}}),
        json!({"response": null}),
        json!({}),
    ] {
        assert!(
            matches!(
                parse_created_incoming_order(&envelope, "incomingOrders.createIncomingOrder"),
                Err(PosterError::OutcomeUnknown { operation }) if operation == "incomingOrders.createIncomingOrder"
            ),
            "envelope {envelope}"
        );
    }
}

#[test]
fn list_and_single_query_pairs_preserve_omitted_vs_set() {
    assert!(GetIncomingOrdersParams::default().query_pairs().is_empty());
    let pairs = GetIncomingOrdersParams {
        status: Some(1),
        date_from: Some("2017-10-26 14:00:00".into()),
        date_to: Some("2017-10-26 15:00:00".into()),
        timezone: Some("client".into()),
    }
    .query_pairs();
    assert_eq!(
        pairs,
        vec![
            ("status".into(), "1".into()),
            ("date_from".into(), "2017-10-26 14:00:00".into()),
            ("date_to".into(), "2017-10-26 15:00:00".into()),
            ("timezone".into(), "client".into()),
        ]
    );
    assert_eq!(
        GetIncomingOrderParams {
            incoming_order_id: Some(3),
            timezone: Some("client".into()),
        }
        .query_pairs(),
        vec![
            ("incoming_order_id".into(), "3".into()),
            ("timezone".into(), "client".into()),
        ]
    );
}

#[test]
fn tables_query_pairs_emit_required_then_optional() {
    assert_eq!(
        GetTablesForReservationParams {
            spot_id: 1,
            date_reservation: "2026-12-26 19:39:00".into(),
            duration: 7200,
            guests_count: None,
        }
        .query_pairs(),
        vec![
            ("spot_id".into(), "1".into()),
            ("date_reservation".into(), "2026-12-26 19:39:00".into()),
            ("duration".into(), "7200".into()),
        ]
    );
}

#[test]
fn create_json_body_omits_unset_and_encodes_minor_units_as_integers() {
    let params = CreateIncomingOrderParams {
        spot_id: 1,
        phone: Some("+380501000003".into()),
        service_mode: Some(2),
        delivery_price: Some(1500),
        comment: Some("PROBE".into()),
        products: Some(vec![IncomingOrderProductInput {
            product_id: 1,
            count: 1,
            ..Default::default()
        }]),
        ..Default::default()
    };
    assert_eq!(
        params.json_body(),
        json!({
            "spot_id": 1,
            "phone": "+380501000003",
            "service_mode": 2,
            "delivery_price": 1500,
            "comment": "PROBE",
            "products": [{"product_id": 1, "count": 1}]
        })
    );
}

#[test]
fn strict_int_fields_reject_non_integer_strings() {
    let err = parse_incoming_order(&json!({"incoming_order_id": 1, "status": "abc"})).unwrap_err();
    assert!(
        matches!(err, PosterError::InvalidResponse { .. }),
        "{err:?}"
    );
    let err = parse_incoming_order(&json!({"incoming_order_id": 1, "sex": "abc"})).unwrap_err();
    assert!(
        matches!(err, PosterError::InvalidResponse { .. }),
        "{err:?}"
    );
    let err =
        parse_incoming_order(&json!({"incoming_order_id": 1, "duration": "abc"})).unwrap_err();
    assert!(
        matches!(err, PosterError::InvalidResponse { .. }),
        "{err:?}"
    );
}
