use super::*;
use serde_json::json;

#[test]
fn parses_string_typed_live_fields_and_preserves_unknown() {
    let v = json!({
        "client_id": "42",
        "firstname": "Probe",
        "lastname": "Client",
        "discount_per": "5",
        "bonus": "1200",
        "total_payed_sum": 90000,
        "date_activale": "2026-12-24",
        "phone": "+380000000000",
        "client_sex": "1",
        "delete": "0",
        "ewallet": "250",
        "addresses": [{"id": 7, "city": "Kyiv"}],
        "future_field": {"nested": true}
    });
    let c = parse_client(&v).unwrap();
    assert_eq!(c.client_id, 42);
    assert_eq!(c.firstname.as_deref(), Some("Probe"));
    assert_eq!(c.discount_per, Some(RawNumber::Integer(5)));
    assert_eq!(c.bonus, Some(RawNumber::Integer(1200)));
    assert_eq!(c.total_payed_sum, Some(RawNumber::Integer(90000)));
    assert_eq!(c.client_sex, Some(1));
    assert_eq!(c.deleted, Some(0));
    assert_eq!(c.ewallet, Some(RawNumber::Integer(250)));
    assert_eq!(c.addresses.as_ref().map(Vec::len), Some(1));
    assert_eq!(c.extra.get("future_field"), Some(&json!({"nested": true})));
}

#[test]
fn non_integer_money_is_kept_raw_never_float() {
    let c = parse_client(&json!({"client_id": 1, "bonus": "12.5", "ewallet": 10.5})).unwrap();
    assert_eq!(c.bonus, Some(RawNumber::Raw(json!("12.5"))));
    assert_eq!(c.ewallet, Some(RawNumber::Raw(json!(10.5))));
}

#[test]
fn missing_or_non_object_client_is_invalid_response() {
    assert!(parse_client(&json!({"firstname": "X"})).is_err());
    assert!(parse_client(&json!([1])).is_err());
    assert!(parse_client(&json!({"client_id": "abc"})).is_err());
}

#[test]
fn wrong_typed_optional_fields_are_invalid_response() {
    assert!(parse_client(&json!({"client_id": 1, "client_sex": "x"})).is_err());
    assert!(parse_client(&json!({"client_id": 1, "addresses": {}})).is_err());
}

#[test]
fn get_clients_query_pairs_preserve_omitted_vs_set() {
    assert!(GetClientsParams::default().query_pairs().is_empty());
    let pairs = GetClientsParams {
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
    }
    .query_pairs();
    assert_eq!(
        pairs,
        vec![
            ("num".into(), "5".into()),
            ("offset".into(), "0".into()),
            ("group_id".into(), "2".into()),
            ("phone".into(), "+380000000000".into()),
            ("birthday".into(), "01-02".into()),
            ("client_id_only".into(), "true".into()),
            ("1c".into(), "true".into()),
            ("order_by".into(), "client_id".into()),
            ("sort".into(), "asc".into()),
            ("loyalty_type".into(), "1".into()),
        ]
    );
    assert!(GetClientsParams {
        client_id_only: Some(false),
        one_c: Some(false),
        ..Default::default()
    }
    .query_pairs()
    .is_empty());
}

#[test]
fn get_client_query_pairs_use_wire_1c() {
    assert_eq!(
        GetClientParams {
            client_id: Some(6),
            one_c: Some(true)
        }
        .query_pairs(),
        vec![
            ("client_id".into(), "6".into()),
            ("1c".into(), "true".into())
        ]
    );
}

#[test]
fn create_client_body_omits_none_and_keeps_integer_minor_units() {
    let body = CreateClientParams {
        client_name: Some("PROBE-CLIENT".into()),
        client_groups_id_client: Some(1),
        client_sex: Some(0),
        bonus: Some(100),
        total_payed_sum: Some(2000),
        skip_phone_validation: Some(false),
        ..Default::default()
    }
    .json_body();
    assert_eq!(
        body,
        json!({
            "client_name": "PROBE-CLIENT",
            "client_groups_id_client": 1,
            "client_sex": 0,
            "bonus": 100,
            "total_payed_sum": 2000,
            "skip_phone_validation": false
        })
    );
}

#[test]
fn create_clients_body_is_json_array() {
    let body = CreateClientsParams {
        clients: vec![
            CreateClientParams {
                client_name: Some("A".into()),
                client_groups_id_client: Some(1),
                ..Default::default()
            },
            CreateClientParams {
                client_name: Some("B".into()),
                client_groups_id_client: Some(2),
                client_sex: Some(1),
                ..Default::default()
            },
        ],
    }
    .json_body();
    assert_eq!(
        body,
        json!([
            {"client_name": "A", "client_groups_id_client": 1},
            {"client_name": "B", "client_groups_id_client": 2, "client_sex": 1}
        ])
    );
}

#[test]
fn update_client_body_includes_client_id_first_fields() {
    let body = UpdateClientParams {
        client_id: Some(4),
        comment: Some("PROBE-UPDATED".into()),
        bonus: Some(0),
        ..Default::default()
    }
    .json_body();
    assert_eq!(
        body,
        json!({"client_id": 4, "comment": "PROBE-UPDATED", "bonus": 0})
    );
}

#[test]
fn remove_clients_body_uses_ids_form_not_client_id() {
    let body = RemoveClientsParams { ids: vec![6, 7] }.json_body();
    assert_eq!(body, json!({"ids": [6, 7]}));
    assert!(!body.as_object().unwrap().contains_key("client_id"));
}

#[test]
fn remove_client_body_uses_client_id() {
    assert_eq!(
        RemoveClientParams { client_id: 4 }.json_body(),
        json!({"client_id": 4})
    );
}

#[test]
fn change_balance_bodies_carry_signed_count() {
    assert_eq!(
        ChangeClientBonusParams {
            client_id: 5,
            count: -1,
            block_webhook: Some(true),
        }
        .json_body(),
        json!({"client_id": 5, "count": -1, "block_webhook": true})
    );
    assert_eq!(
        ChangeClientPayedSumParams {
            client_id: 4,
            count: 100,
            block_webhook: None,
        }
        .json_body(),
        json!({"client_id": 4, "count": 100})
    );
}

#[test]
fn set1c_body_wraps_entries_under_id() {
    assert_eq!(
        Set1cClientIdParams {
            entries: vec![Set1cClientIdEntry {
                client_id: 4,
                id_1c: "PROBE-1C".into(),
            }],
        }
        .json_body(),
        json!({"id": [{"client_id": 4, "id_1c": "PROBE-1C"}]})
    );
}

#[test]
fn set1c_ack_requires_numeric_success_one_or_zero() {
    assert!(parse_set1c_ack(&json!({"success": 1}), "clients.set1cClientId").unwrap());
    assert!(!parse_set1c_ack(&json!({"success": 0}), "clients.set1cClientId").unwrap());
    assert!(parse_set1c_ack(&json!({"success": "1"}), "clients.set1cClientId").unwrap());
    assert!(parse_set1c_ack(&json!({"response": true}), "clients.set1cClientId").is_err());
    assert!(parse_set1c_ack(&json!({}), "clients.set1cClientId").is_err());
}

#[test]
fn debug_redacts_client_strings() {
    let c = parse_client(&json!({
        "client_id": 1, "firstname": "Probe", "phone": "+380000000000", "email": "a@example.test"
    }))
    .unwrap();
    let rendered = format!("{c:?}");
    assert!(!rendered.contains("Probe"));
    assert!(!rendered.contains("+380000000000"));
    assert!(!rendered.contains("a@example.test"));
}

#[test]
fn parses_accumulation_string_and_number_fields_and_preserves_unknown() {
    let a = parse_client_accumulation(&json!({
        "accumulation_product_id": "11",
        "tr_product_id": 12,
        "promotion_id": "3",
        "client_id": 42,
        "product_id": "7",
        "modification_id": 0,
        "status": "1",
        "num": 2,
        "product_sum": "1500",
        "prize_product_id": 9,
        "date_add": "2026-12-24 10:00:00",
        "date_close": null,
        "weight_flag": "1",
        "future_field": true
    }))
    .unwrap();
    assert_eq!(a.accumulation_product_id, Some(11));
    assert_eq!(a.tr_product_id, Some(12));
    assert_eq!(a.client_id, Some(42));
    assert_eq!(a.status, Some(1));
    assert_eq!(a.product_sum, Some(RawNumber::Integer(1500)));
    assert_eq!(a.date_add.as_deref(), Some("2026-12-24 10:00:00"));
    assert_eq!(a.date_close, None);
    assert_eq!(a.extra.get("future_field"), Some(&json!(true)));
}

#[test]
fn accumulation_non_integer_product_sum_is_kept_raw() {
    let a = parse_client_accumulation(&json!({"product_sum": 12.5})).unwrap();
    assert_eq!(a.product_sum, Some(RawNumber::Raw(json!(12.5))));
    assert!(parse_client_accumulation(&json!({"status": "x"})).is_err());
    assert!(parse_client_accumulation(&json!([1])).is_err());
}

#[test]
fn get_clients_accumulations_query_pairs() {
    assert!(GetClientsAccumulationsParams::default()
        .query_pairs()
        .is_empty());
    assert_eq!(
        GetClientsAccumulationsParams {
            num: Some(5),
            offset: Some(0)
        }
        .query_pairs(),
        vec![("num".into(), "5".into()), ("offset".into(), "0".into())]
    );
}

#[test]
fn parses_prize_string_and_number_fields_and_preserves_unknown() {
    let p = parse_client_prize(&json!({
        "prize_product_id": "21",
        "transaction_id": 22,
        "promotion_id": "3",
        "client_id": 42,
        "status": "1",
        "tr_product_id": 23,
        "num": "1",
        "date_accrual": "2026-12-24",
        "date_issuance": null,
        "master_id": "99",
        "weight_flag": 0,
        "conditions": {"min": 5},
        "bonus_products": [{"id": 8}],
        "bonus_products_condition_type": "1",
        "bonus_products_condition_value": "25",
        "type": 1,
        "id": "31",
        "future_field": [1]
    }))
    .unwrap();
    assert_eq!(p.prize_product_id, Some(21));
    assert_eq!(p.transaction_id, Some(22));
    assert_eq!(p.status, Some(1));
    assert_eq!(p.num, Some(1));
    assert_eq!(p.master_id, Some(99));
    assert_eq!(p.conditions, Some(json!({"min": 5})));
    assert_eq!(p.bonus_products.as_ref().map(Vec::len), Some(1));
    assert_eq!(
        p.bonus_products_condition_value,
        Some(RawNumber::Integer(25))
    );
    assert_eq!(p.type_, Some(1));
    assert_eq!(p.id, Some(31));
    assert_eq!(p.extra.get("future_field"), Some(&json!([1])));
}

#[test]
fn prize_non_integer_condition_value_is_kept_raw_and_wrong_types_fail() {
    let p = parse_client_prize(&json!({"bonus_products_condition_value": 2.5})).unwrap();
    assert_eq!(
        p.bonus_products_condition_value,
        Some(RawNumber::Raw(json!(2.5)))
    );
    assert!(parse_client_prize(&json!({"status": "x"})).is_err());
    assert!(parse_client_prize(&json!({"bonus_products": {}})).is_err());
    assert!(parse_client_prize(&json!("nope")).is_err());
}

#[test]
fn get_clients_prizes_query_pairs() {
    assert!(GetClientsPrizesParams::default().query_pairs().is_empty());
    assert_eq!(
        GetClientsPrizesParams { prize_id: Some(21) }.query_pairs(),
        vec![("prize_id".into(), "21".into())]
    );
}

#[test]
fn parses_feedbacks_stats_bare_envelope() {
    let stats = parse_feedbacks_stats(&json!({"count": 7, "averageRating": null})).unwrap();
    assert_eq!(stats.count, Some(7));
    assert_eq!(stats.average_rating, None);
    assert!(stats.extra.is_empty());
    let stats =
        parse_feedbacks_stats(&json!({"count": "3", "averageRating": 4.5, "other": 1})).unwrap();
    assert_eq!(stats.count, Some(3));
    assert_eq!(stats.average_rating, Some(RawNumber::Raw(json!(4.5))));
    assert_eq!(stats.extra.get("other"), Some(&json!(1)));
}

#[test]
fn parses_feedbacks_stats_response_wrapped_and_rejects_bad_shapes() {
    let stats =
        parse_feedbacks_stats(&json!({"response": {"count": 2, "averageRating": "4"}})).unwrap();
    assert_eq!(stats.count, Some(2));
    assert_eq!(stats.average_rating, Some(RawNumber::Integer(4)));
    assert!(parse_feedbacks_stats(&json!([1])).is_err());
    assert!(parse_feedbacks_stats(&json!({"response": [1]})).is_err());
    assert!(parse_feedbacks_stats(&json!({"count": "x"})).is_err());
    assert!(GetFeedbacksStatsParams::default().query_pairs().is_empty());
}

#[test]
fn parses_client_group_string_typed_fields_and_preserves_unknown() {
    let g = parse_client_group(&json!({
        "client_groups_id": "2",
        "client_groups_name": "PROBE-GROUP",
        "client_groups_discount": "0",
        "loyalty_type": "1",
        "birthday_bonus": "500",
        "count_groups_clients": "3",
        "use_ewallet": "1",
        "delete": "0",
        "future_field": 9
    }))
    .unwrap();
    assert_eq!(g.client_groups_id, 2);
    assert_eq!(g.client_groups_name.as_deref(), Some("PROBE-GROUP"));
    assert_eq!(g.client_groups_discount, Some(RawNumber::Integer(0)));
    assert_eq!(g.loyalty_type, Some(1));
    assert_eq!(g.birthday_bonus, Some(RawNumber::Integer(500)));
    assert_eq!(g.count_groups_clients, Some(3));
    assert_eq!(g.use_ewallet, Some(1));
    assert_eq!(g.deleted, Some(0));
    assert_eq!(g.extra.get("future_field"), Some(&json!(9)));
}

#[test]
fn client_group_missing_id_or_bad_int_is_invalid_response() {
    assert!(parse_client_group(&json!({"client_groups_name": "X"})).is_err());
    assert!(parse_client_group(&json!({"client_groups_id": 1, "loyalty_type": "x"})).is_err());
    assert!(parse_client_group(&json!([1])).is_err());
}

#[test]
fn group_query_pairs_use_group_id_wire_name() {
    assert_eq!(
        GetGroupParams { group_id: Some(2) }.query_pairs(),
        vec![("group_id".into(), "2".into())]
    );
    assert!(GetGroupsParams.query_pairs().is_empty());
    assert!(GetGroupParams::default().query_pairs().is_empty());
}

#[test]
fn create_and_update_group_bodies_omit_none() {
    assert_eq!(
        CreateGroupParams {
            client_groups_name: Some("PROBE-GROUP".into()),
            loyalty_type: Some(1),
            client_groups_discount: Some(0),
            birthday_bonus: Some(0),
            use_ewallet: Some(1),
        }
        .json_body(),
        json!({"client_groups_name": "PROBE-GROUP", "loyalty_type": 1, "client_groups_discount": 0, "birthday_bonus": 0, "use_ewallet": 1})
    );
    assert_eq!(
        UpdateGroupParams {
            client_groups_id: Some(2),
            client_groups_name: Some("UPD".into()),
            ..Default::default()
        }
        .json_body(),
        json!({"client_groups_id": 2, "client_groups_name": "UPD"})
    );
    assert_eq!(
        RemoveGroupParams { group_id: 2 }.json_body(),
        json!({"group_id": 2})
    );
}

#[test]
fn parses_promotion_string_typed_fields_and_preserves_raw_collections() {
    let p = parse_promotion(&json!({
        "promotion_id": "13",
        "name": "PROBE-PROMO",
        "position": "1",
        "accrual_bonuses": 0,
        "date_start": "2026:01:01 00:00:00",
        "auto_apply": "1",
        "conditions_rule": "or",
        "week_days": [1, 0, 1],
        "clients_groups": [2],
        "sum": "1000",
        "price": 250,
        "bonus_products_condition_value": "12.5",
        "unknown_future": {"x": true}
    }))
    .unwrap();
    assert_eq!(p.promotion_id, Some(13));
    assert_eq!(p.position, Some(1));
    assert_eq!(p.accrual_bonuses, Some(0));
    assert_eq!(p.auto_apply, Some(1));
    assert_eq!(p.week_days, Some(json!([1, 0, 1])));
    assert_eq!(p.clients_groups, Some(json!([2])));
    assert_eq!(p.sum, Some(RawNumber::Integer(1000)));
    assert_eq!(p.price, Some(RawNumber::Integer(250)));
    assert_eq!(
        p.bonus_products_condition_value,
        Some(RawNumber::Raw(json!("12.5")))
    );
    assert_eq!(p.extra.get("unknown_future"), Some(&json!({"x": true})));
}

#[test]
fn promotion_non_object_or_bad_int_is_invalid_response() {
    assert!(parse_promotion(&json!([1])).is_err());
    assert!(parse_promotion(&json!({"position": "x"})).is_err());
}

#[test]
fn promotion_and_loyalty_query_pairs() {
    assert_eq!(
        GetPromotionsParams {
            promotion_id: Some(13)
        }
        .query_pairs(),
        vec![("promotion_id".into(), "13".into())]
    );
    assert!(GetPromotionsParams::default().query_pairs().is_empty());
    assert_eq!(
        GetLoyaltyRulesParams {
            loyalty_type: Some(1)
        }
        .query_pairs(),
        vec![("loyalty_type".into(), "1".into())]
    );
    assert!(GetLoyaltyRulesParams::default().query_pairs().is_empty());
}

#[test]
fn blocked_promotion_param_bodies() {
    assert_eq!(
        GetPromotionParams {
            promotion_id: Some(13)
        }
        .query_pairs(),
        vec![("promotion_id".into(), "13".into())]
    );
    assert_eq!(
        RemovePromotionParams { promotion_id: 13 }.json_body(),
        json!({"promotion_id": 13})
    );
}

#[test]
fn parses_loyalty_rule_string_typed_and_preserves_unknown() {
    let r = parse_loyalty_rule(&json!({"rule_id": "7", "loyalty_type": "1", "value": "1000", "group_id": "2", "extra_k": 1})).unwrap();
    assert_eq!(r.rule_id, 7);
    assert_eq!(r.loyalty_type, Some(1));
    assert_eq!(r.value, Some(RawNumber::Integer(1000)));
    assert_eq!(r.group_id, Some(2));
    assert_eq!(r.extra.get("extra_k"), Some(&json!(1)));
    assert!(parse_loyalty_rule(&json!({"loyalty_type": 1})).is_err());
    assert!(parse_loyalty_rule(&json!({"rule_id": "x"})).is_err());
}

#[test]
fn loyalty_rules_bodies_wrap_rules_and_omit_none() {
    assert_eq!(
        CreateLoyaltyRulesParams {
            rules: vec![CreateLoyaltyRuleInput {
                loyalty_type: Some(1),
                value: Some(1000),
                group_id: Some(2)
            }]
        }
        .json_body(),
        json!({"rules": [{"loyalty_type": 1, "value": 1000, "group_id": 2}]})
    );
    assert_eq!(
        UpdateLoyaltyRulesParams {
            rules: vec![UpdateLoyaltyRuleInput {
                rule_id: Some(7),
                value: Some(1200),
                group_id: Some(2)
            }]
        }
        .json_body(),
        json!({"rules": [{"rule_id": 7, "value": 1200, "group_id": 2}]})
    );
    assert_eq!(
        RemoveLoyaltyRulesParams {
            rule_ids: vec![7, 8]
        }
        .json_body(),
        json!({"rule_ids": [7, 8]})
    );
}

#[test]
fn strict_int_fields_reject_non_integer_strings() {
    let err = parse_client(&json!({"client_id": 1, "client_sex": "abc"})).unwrap_err();
    assert!(
        matches!(err, PosterError::InvalidResponse { .. }),
        "{err:?}"
    );
    let err = parse_client(&json!({"client_id": 1, "loyalty_type": "abc"})).unwrap_err();
    assert!(
        matches!(err, PosterError::InvalidResponse { .. }),
        "{err:?}"
    );
}
