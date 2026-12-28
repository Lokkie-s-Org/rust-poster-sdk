use super::*;
use serde_json::json;

#[test]
fn query_pairs_use_contract_names() {
    assert_eq!(
        GetAllSettingsParams.query_pairs(),
        Vec::<(String, String)>::new()
    );
    assert_eq!(
        GetOrderSourcesParams.query_pairs(),
        Vec::<(String, String)>::new()
    );
    assert_eq!(
        GetOrderSourceParams { id: 3 }.query_pairs(),
        vec![("id".to_string(), "3".to_string())]
    );
    assert_eq!(
        GetPaymentMethodParams {
            payment_method_id: 7
        }
        .query_pairs(),
        vec![("payment_method_id".to_string(), "7".to_string())]
    );
}

#[test]
fn payment_methods_query_pairs_omit_unset_filters() {
    assert_eq!(
        GetPaymentMethodsParams::default().query_pairs(),
        Vec::<(String, String)>::new()
    );
    assert_eq!(
        GetPaymentMethodsParams {
            money_type: Some(2),
            payment_type: None
        }
        .query_pairs(),
        vec![("money_type".to_string(), "2".to_string())]
    );
    assert_eq!(
        GetPaymentMethodsParams {
            money_type: Some(2),
            payment_type: Some(7)
        }
        .query_pairs(),
        vec![
            ("money_type".to_string(), "2".to_string()),
            ("payment_type".to_string(), "7".to_string())
        ]
    );
}

#[test]
fn parse_account_settings_tolerates_string_and_number_scalars() {
    let settings = parse_account_settings(&json!({"COMPANY_ID": "Sample Cafe", "uses_tables": "1", "uses_bookkeeping": 0, "tip_amount": "10", "company_type": "1", "currency": {"currency_id": "980"}, "country": "UA"})).unwrap();
    assert_eq!(settings.uses_tables, Some(RawNumber::Integer(1)));
    assert_eq!(settings.uses_bookkeeping, Some(RawNumber::Integer(0)));
    assert_eq!(settings.tip_amount, Some(RawNumber::Integer(10)));
    assert_eq!(settings.currency.unwrap()["currency_id"], json!("980"));
    assert!(settings.extra.is_empty());
}

#[test]
fn parse_account_settings_preserves_unknown_fields() {
    let settings =
        parse_account_settings(&json!({"uses_tables": 1, "future_flag": "yes"})).unwrap();
    assert_eq!(settings.extra["future_flag"], json!("yes"));
}

#[test]
fn parse_account_settings_rejects_non_object() {
    assert!(parse_account_settings(&json!([1, 2])).is_err());
}

#[test]
fn parse_order_source_tolerates_string_numbers() {
    let source =
        parse_order_source(&json!({"id": "1", "name": "POS", "visible": "1", "type": "0"}))
            .unwrap();
    assert_eq!(source.id, Some(1));
    assert_eq!(source.visible, Some(1));
    assert_eq!(source.type_, Some(0));
}

#[test]
fn parse_order_source_rejects_bad_integer() {
    assert!(parse_order_source(&json!({"id": "not-a-number"})).is_err());
}

#[test]
fn parse_payment_method_tolerates_strings_and_fractional_percent() {
    let method = parse_payment_method(&json!({"payment_method_id": "12", "title": "PROBE-PM", "money_type": "2", "payment_type": 7, "is_active": "1", "percents_acquiring": [{"spot_id": "1", "percent_acquiring": 1.5}]})).unwrap();
    assert_eq!(method.payment_method_id, Some(12));
    let entry = &method.percents_acquiring.as_ref().unwrap()[0];
    assert_eq!(entry.spot_id, Some(1));
    assert_eq!(entry.percent_acquiring, Some(RawNumber::Raw(json!(1.5))));
}

#[test]
fn parse_payment_method_keeps_missing_percents_and_extra() {
    let method = parse_payment_method(&json!({"payment_method_id": 1, "future": true})).unwrap();
    assert_eq!(method.percents_acquiring, None);
    assert_eq!(method.extra["future"], json!(true));
}

#[test]
fn create_body_omits_unset_optionals() {
    let body = CreatePaymentMethodParams {
        title: "PROBE-PM".to_string(),
        money_type: 2,
        color: None,
        is_active: None,
        percent_acquiring: None,
    }
    .json_body();
    assert_eq!(body, json!({"title": "PROBE-PM", "money_type": 2}));
}

#[test]
fn update_body_includes_only_set_fields() {
    let body = UpdatePaymentMethodParams {
        payment_method_id: 12,
        title: Some("PROBE-PM-UPDATED".to_string()),
        money_type: None,
        color: Some("blue".to_string()),
        is_active: Some(0),
        percent_acquiring: None,
    }
    .json_body();
    assert_eq!(
        body,
        json!({"payment_method_id": 12, "title": "PROBE-PM-UPDATED", "color": "blue", "is_active": 0})
    );
}

#[test]
fn remove_and_change_settings_bodies_use_contract_names() {
    assert_eq!(
        RemovePaymentMethodParams {
            payment_method_id: 7
        }
        .json_body(),
        json!({"payment_method_id": 7})
    );
    assert_eq!(
        ChangeSettingsParams {
            uses_taxes: Some(1),
            timezones: Some("Europe/Kyiv".to_string()),
            ..Default::default()
        }
        .json_body(),
        json!({"uses_taxes": 1, "timezones": "Europe/Kyiv"})
    );
}

#[test]
fn ack_parsers_map_malformed_acks_to_outcome_unknown() {
    assert!(matches!(
        parse_response_number_id(&json!({}), "settings.createPaymentMethod"),
        Err(PosterError::OutcomeUnknown { .. })
    ));
    assert!(matches!(
        parse_response_number_id(&json!({"response": "nope"}), "settings.createPaymentMethod"),
        Err(PosterError::OutcomeUnknown { .. })
    ));
    assert_eq!(
        parse_response_number_id(&json!({"response": 11}), "settings.createPaymentMethod").unwrap(),
        11
    );
    assert!(matches!(
        parse_response_bool_ack(&json!({"response": null}), "settings.removePaymentMethod"),
        Err(PosterError::OutcomeUnknown { .. })
    ));
    assert!(
        parse_response_bool_ack(&json!({"response": true}), "settings.removePaymentMethod")
            .unwrap()
    );
}
