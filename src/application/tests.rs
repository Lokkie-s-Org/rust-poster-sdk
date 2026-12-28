use super::*;
use serde_json::json;

#[test]
fn set_entity_extras_body_uses_contract_param_names() {
    let params = SetEntityExtrasParams {
        entity_type: "product".to_string(),
        entity_id: Some(10),
        extras: BTreeMap::from([
            ("probeMarker".to_string(), json!("PROBE-HCA165")),
            ("count".to_string(), json!(3)),
        ]),
    };
    assert_eq!(
        params.json_body(),
        json!({"entity_type": "product", "entity_id": 10, "extras": {"probeMarker": "PROBE-HCA165", "count": 3}})
    );
}

#[test]
fn set_entity_extras_omits_missing_entity_id() {
    let params = SetEntityExtrasParams {
        entity_type: "settings".to_string(),
        entity_id: None,
        extras: BTreeMap::new(),
    };
    let body = params.json_body();
    assert_eq!(body["entity_type"], json!("settings"));
    assert!(body.get("entity_id").is_none());
    assert_eq!(body["extras"], json!({}));
}

#[test]
fn delete_entity_extras_body_includes_extras_when_present() {
    let params = DeleteEntityExtrasParams {
        entity_type: "product".to_string(),
        entity_id: Some(10),
        extras: Some(BTreeMap::from([("probeMarker".to_string(), json!(""))])),
    };
    assert_eq!(
        params.json_body(),
        json!({"entity_type": "product", "entity_id": 10, "extras": {"probeMarker": ""}})
    );
}

#[test]
fn delete_entity_extras_omits_extras_when_absent() {
    let params = DeleteEntityExtrasParams {
        entity_type: "product".to_string(),
        entity_id: Some(10),
        extras: None,
    };
    let body = params.json_body();
    assert!(body.get("extras").is_none());
    assert_eq!(body["entity_id"], json!(10));
}

#[test]
fn get_info_params_have_no_query_pairs() {
    assert_eq!(GetInfoParams.query_pairs(), Vec::<(String, String)>::new());
}

#[test]
fn change_tariff_body_uses_contract_param_name() {
    let params = ChangeTariffParams {
        tariff_key: Some("shop".to_string()),
    };
    assert_eq!(params.json_body(), json!({"tariff_key": "shop"}));
    assert_eq!(
        ChangeTariffParams { tariff_key: None }.json_body(),
        json!({})
    );
}

#[test]
fn extras_ack_accepts_only_boolean_response() {
    assert!(matches!(
        parse_entity_extras_ack(&json!({"response": true}), "application.setEntityExtras"),
        Ok(true)
    ));
    for body in [
        json!({"response": "yes"}),
        json!({"response": 1}),
        json!({}),
    ] {
        assert!(matches!(
            parse_entity_extras_ack(&body, "application.deleteEntityExtras"),
            Err(PosterError::OutcomeUnknown { operation })
                if operation == "application.deleteEntityExtras"
        ));
    }
}

#[test]
fn application_info_preserves_raw_sections_and_unknown_fields() {
    let parsed = parse_application_info(&json!({
        "user": {"id": "7", "name": "Owner"},
        "ownerInfo": {"name": "Shop"},
        "tariff": {"price": 100, "tariff_id": "3"},
        "unobserved": true
    }))
    .unwrap();
    assert_eq!(parsed.user.as_ref().unwrap()["id"], json!("7"));
    assert_eq!(parsed.tariff.as_ref().unwrap()["price"], json!(100));
    assert_eq!(parsed.tariff.as_ref().unwrap()["tariff_id"], json!("3"));
    assert_eq!(parsed.extra["unobserved"], json!(true));
}

#[test]
fn application_info_rejects_non_objects() {
    assert!(parse_application_info(&json!([])).is_err());
}
