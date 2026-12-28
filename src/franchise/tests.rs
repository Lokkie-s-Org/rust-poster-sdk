use super::*;
use serde_json::json;

#[test]
fn franchise_spots_params_have_no_query_pairs() {
    assert_eq!(
        GetFranchiseSpotsParams.query_pairs(),
        Vec::<(String, String)>::new()
    );
}

#[test]
fn parse_franchise_spot_tolerates_string_and_number_ids() {
    let numeric = parse_franchise_spot(
        &json!({"spot_id": 9, "name": "Franchise spot", "address": "Some street"}),
    )
    .unwrap();
    assert_eq!(numeric.spot_id, Some(9));
    let stringy = parse_franchise_spot(&json!({"spot_id": "9", "name": "Franchise spot"})).unwrap();
    assert_eq!(stringy.spot_id, Some(9));
    assert_eq!(stringy.address, None);
}

#[test]
fn parse_franchise_spot_preserves_unobserved_docs_keys_in_extra() {
    let parsed =
        parse_franchise_spot(&json!({"spot_name": "Docs spot", "spot_adress": "Docs street"}))
            .unwrap();
    assert_eq!(parsed.spot_id, None);
    assert_eq!(parsed.name, None);
    assert_eq!(parsed.extra["spot_name"], json!("Docs spot"));
    assert_eq!(parsed.extra["spot_adress"], json!("Docs street"));
}

#[test]
fn parse_franchise_spot_rejects_non_objects_and_bad_ids() {
    assert!(parse_franchise_spot(&json!([])).is_err());
    assert!(parse_franchise_spot(&json!({"spot_id": "x"})).is_err());
}
