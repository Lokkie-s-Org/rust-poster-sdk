use super::*;
use serde_json::json;

#[test]
fn spot_query_pairs_use_contract_names() {
    assert_eq!(GetSpotsParams.query_pairs(), Vec::<(String, String)>::new());
    assert_eq!(
        GetSpotParams { spot_id: 1 }.query_pairs(),
        vec![("spot_id".to_string(), "1".to_string())]
    );
    assert_eq!(
        GetSpotTablesHallsParams.query_pairs(),
        Vec::<(String, String)>::new()
    );
}

#[test]
fn table_query_pairs_omit_unset_and_keep_hall_id_verbatim() {
    assert_eq!(
        GetTableHallTablesParams::default().query_pairs(),
        Vec::<(String, String)>::new()
    );
    assert_eq!(
        GetTableHallTablesParams {
            spot_id: Some(1),
            hall_id: Some("3".into()),
            without_deleted: Some(1),
        }
        .query_pairs(),
        vec![
            ("spot_id".to_string(), "1".to_string()),
            ("hall_id".to_string(), "3".to_string()),
            ("without_deleted".to_string(), "1".to_string()),
        ]
    );
}

#[test]
fn parse_spot_tolerates_numbers_and_null_coordinates() {
    let spot = parse_spot(&json!({"spot_id": 1, "name": "Sample", "address": "Some street", "lat": null, "lng": null, "spot_delete": 0})).unwrap();
    assert_eq!(spot.spot_id, 1);
    assert_eq!(spot.name.as_deref(), Some("Sample"));
    assert_eq!(spot.lat, None);
    assert_eq!(spot.spot_delete, Some(0));
    assert!(spot.extra.is_empty());
}

#[test]
fn parse_spot_tolerates_string_ids_and_preserves_unknown_fields() {
    let spot = parse_spot(&json!({"spot_id": "7", "name": 42, "region_id": "3", "spot_delete": "1", "future_field": true})).unwrap();
    assert_eq!(spot.spot_id, 7);
    assert_eq!(spot.name.as_deref(), Some("42"));
    assert_eq!(spot.region_id, Some(3));
    assert_eq!(spot.spot_delete, Some(1));
    assert_eq!(spot.extra["future_field"], json!(true));
}

#[test]
fn parse_spot_rejects_missing_or_non_integer_id() {
    assert!(parse_spot(&json!({"name": "x"})).is_err());
    assert!(parse_spot(&json!({"spot_id": "not-a-number"})).is_err());
    assert!(parse_spot(&json!([1, 2])).is_err());
}

#[test]
fn parse_spot_hall_tolerates_string_fields_live_shape() {
    let hall = parse_spot_hall(&json!({"hall_id": "1", "hall_name": "Main", "hall_order": "0", "spot_id": "1", "delete": "0", "last_modified_time": "2026-12-24 19:44:08"})).unwrap();
    assert_eq!(hall.hall_id, Some(1));
    assert_eq!(hall.hall_order, Some(0));
    assert_eq!(hall.spot_id, Some(1));
    assert_eq!(hall.deleted, Some(0));
}

#[test]
fn parse_spot_hall_tolerates_numeric_fields() {
    let hall = parse_spot_hall(&json!({"hall_id": 2, "hall_order": 1, "spot_id": 1, "delete": 1}))
        .unwrap();
    assert_eq!(hall.hall_id, Some(2));
    assert_eq!(hall.deleted, Some(1));
}

#[test]
fn parse_spot_table_tolerates_numbers_live_shape() {
    let table = parse_spot_table(&json!({"table_id": 11, "table_num": "5", "table_title": "Window", "spot_id": 1, "table_shape": "square", "hall_id": 1, "table_x": 10, "table_y": 20, "table_height": 30, "table_width": 40, "is_deleted": 0})).unwrap();
    assert_eq!(table.table_id, Some(11));
    assert_eq!(table.table_x, Some(RawNumber::Integer(10)));
    assert_eq!(table.is_deleted, Some(0));
}

#[test]
fn parse_spot_table_tolerates_strings_and_keeps_fractional_coordinates_raw() {
    let table = parse_spot_table(&json!({"table_id": "12", "spot_id": "1", "hall_id": "1", "table_x": "12.5", "is_deleted": "0", "unknown": [1]})).unwrap();
    assert_eq!(table.table_id, Some(12));
    assert_eq!(table.table_x, Some(RawNumber::Raw(json!("12.5"))));
    assert_eq!(table.extra["unknown"], json!([1]));
}
