use super::*;
use serde_json::json;

#[test]
fn read_query_pairs_use_contract_names() {
    assert_eq!(
        GetEmployeesParams.query_pairs(),
        Vec::<(String, String)>::new()
    );
    assert_eq!(
        GetTabletsParams.query_pairs(),
        Vec::<(String, String)>::new()
    );
    assert_eq!(
        GetAccessSpotsParams::default().query_pairs(),
        Vec::<(String, String)>::new()
    );
    assert_eq!(
        GetAccessSpotsParams { one_c: Some(false) }.query_pairs(),
        Vec::<(String, String)>::new()
    );
    assert_eq!(
        GetAccessSpotsParams { one_c: Some(true) }.query_pairs(),
        vec![("1c".to_string(), "true".to_string())]
    );
}

#[test]
fn parse_employee_tolerates_live_numeric_shape_and_keeps_login() {
    let e = parse_employee(&json!({"user_id": 11, "name": "Probe Person", "role_id": 2, "role_name": "Waiter", "phone": "+380000000000", "login": "probe@example.com", "access_mask": 255, "user_type": 0, "last_in": "2026-12-24 19:44:08"})).unwrap();
    assert_eq!(e.user_id, 11);
    assert_eq!(e.role_id, Some(2));
    assert_eq!(e.login.as_deref(), Some("probe@example.com"));
    assert_eq!(e.access_mask, Some(255));
    assert!(e.extra.is_empty());
}

#[test]
fn parse_employee_tolerates_string_shaped_fields_and_preserves_unknown() {
    let e = parse_employee(&json!({"user_id": "12", "name": 42, "role_id": "3", "access_mask": "7", "user_type": "2", "future_field": true})).unwrap();
    assert_eq!(e.user_id, 12);
    assert_eq!(e.name.as_deref(), Some("42"));
    assert_eq!(e.role_id, Some(3));
    assert_eq!(e.access_mask, Some(7));
    assert_eq!(e.extra["future_field"], json!(true));
}

#[test]
fn parse_employee_rejects_missing_or_non_integer_id_and_bad_mask() {
    assert!(parse_employee(&json!({"name": "x"})).is_err());
    assert!(parse_employee(&json!({"user_id": "not-a-number"})).is_err());
    assert!(parse_employee(&json!({"user_id": 1, "access_mask": "nope"})).is_err());
    assert!(parse_employee(&json!([1, 2])).is_err());
}

#[test]
fn parse_employee_debug_redacts_personal_fields() {
    let e = parse_employee(&json!({"user_id": 1, "name": "Probe Person", "phone": "+380000000000", "login": "probe@example.com", "last_in": "2026-12-24 19:44:08"})).unwrap();
    let shown = format!("{e:?}");
    assert!(!shown.contains("Probe Person"), "{shown}");
    assert!(!shown.contains("+380000000000"), "{shown}");
    assert!(!shown.contains("probe@example.com"), "{shown}");
    assert!(shown.contains("user_id: 1"), "{shown}");
}

#[test]
fn parse_tablet_tolerates_live_string_shape() {
    let t = parse_tablet(&json!({"tablet_id": "2", "tablet_name": "Probe register", "spot_id": "1", "type": "mobile"})).unwrap();
    assert_eq!(t.tablet_id.as_deref(), Some("2"));
    assert_eq!(t.spot_id.as_deref(), Some("1"));
    assert_eq!(t.type_.as_deref(), Some("mobile"));
    assert!(t.extra.is_empty());
}

#[test]
fn parse_tablet_tolerates_numeric_ids_and_preserves_unknown() {
    let t = parse_tablet(
        &json!({"tablet_id": 2, "spot_id": 1, "type": "default", "future_field": [1]}),
    )
    .unwrap();
    assert_eq!(t.tablet_id.as_deref(), Some("2"));
    assert_eq!(t.extra["future_field"], json!([1]));
    assert!(parse_tablet(&json!([1])).is_err());
}

#[test]
fn parse_access_spot_tolerates_live_shape_with_null_undocumented_fields() {
    let s = parse_access_spot(&json!({"spot_id": "1", "spot_name": "Probe spot", "spot_adress": "Some street", "storages": [{"storage_id": 5, "storage_name": "Main", "storage_adress": "Some street"}], "id_1c": null, "lat": null, "lng": null, "name": null, "region_id": null})).unwrap();
    assert_eq!(s.spot_id.as_deref(), Some("1"));
    assert_eq!(s.storages.len(), 1);
    assert_eq!(s.storages[0].storage_id, Some(5));
    assert_eq!(s.id_1c, None);
    assert_eq!(s.lat, None);
    assert_eq!(s.lng, None);
    assert_eq!(s.name, None);
    assert_eq!(s.region_id, None);
    assert!(s.extra.is_empty());
}

#[test]
fn parse_access_spot_with_1c_and_string_shaped_storage() {
    let s = parse_access_spot(&json!({"spot_id": 1, "spot_name": "Probe spot", "spot_adress": "Some street", "storages": [{"storage_id": "5", "storage_name": "Main", "storage_adress": "Some street", "future": true}], "id_1c": "1c-42", "lat": 50.45, "lng": "30.52", "name": "Probe spot", "region_id": "3", "unknown_top": 1})).unwrap();
    assert_eq!(s.spot_id.as_deref(), Some("1"));
    assert_eq!(s.storages[0].storage_id, Some(5));
    assert_eq!(s.storages[0].extra["future"], json!(true));
    assert_eq!(s.id_1c.as_deref(), Some("1c-42"));
    assert_eq!(s.lat, Some(json!(50.45)));
    assert_eq!(s.lng, Some(json!("30.52")));
    assert_eq!(s.region_id, Some(3));
    assert_eq!(s.extra["unknown_top"], json!(1));
}

#[test]
fn parse_access_spot_defaults_missing_storages_and_rejects_non_array() {
    assert!(parse_access_spot(&json!({"spot_id": "1"}))
        .unwrap()
        .storages
        .is_empty());
    assert!(parse_access_spot(&json!({"spot_id": "1", "storages": null})).is_ok());
    assert!(parse_access_spot(&json!({"spot_id": "1", "storages": {}})).is_err());
    assert!(parse_access_spot(&json!([1])).is_err());
}

#[test]
fn blocked_param_debug_redacts_secrets() {
    let c = CreateEmployeeParams {
        name: "Probe Person".into(),
        user_type: 2,
        pos_pass: Some("PIN-1234".into()),
        login: Some("probe@example.com".into()),
        pass: Some("hunter2".into()),
    };
    let shown = format!("{c:?}");
    assert!(!shown.contains("PIN-1234"), "{shown}");
    assert!(!shown.contains("probe@example.com"), "{shown}");
    assert!(!shown.contains("hunter2"), "{shown}");
    let t = UpdateTabletParams {
        spot_tablet_id: 2,
        spot_id: 1,
        spot_tablet_name: Some("Probe register".into()),
        spot_code: Some("b3ss7m1p".into()),
    };
    assert!(!format!("{t:?}").contains("b3ss7m1p"));
}
