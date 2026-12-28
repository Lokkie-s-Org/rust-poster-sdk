use super::*;
use serde_json::json;

#[test]
fn parses_string_typed_list_shape() {
    let v = json!({"manufacture_id":"12","storage_name":"Main","storage_id":"3","user_id":"7","date":"2026-12-24","sum":"12345","products":[{"ingredient_id":"1","product_id":"9","product_name":"Dish","product_num":"1","type":"2","delete":"0","future":true}]});
    let m = parse_manufacture(&v).unwrap();
    assert_eq!(m.manufacture_id, 12);
    assert_eq!(m.storage_id, Some(3));
    assert_eq!(m.user_id, Some(7));
    assert_eq!(m.sum, Some(RawNumber::Integer(12345)));
    assert_eq!(m.products.len(), 1);
    assert_eq!(m.products[0].product_num, Some(RawNumber::Integer(1)));
    assert_eq!(m.products[0].type_, Some(2));
    assert_eq!(m.products[0].deleted, Some(0));
    assert_eq!(m.products[0].extra.get("future"), Some(&json!(true)));
}

#[test]
fn parses_numeric_single_shape_and_keeps_decimal_string_raw() {
    let v = json!({"manufacture_id":13,"storage_name":"Main","storage_id":3,"user_id":7,"date":"2026-12-24","comment":"note","sum":"12.50","sum_netto":1100,"products":[]});
    let m = parse_manufacture(&v).unwrap();
    assert_eq!(m.manufacture_id, 13);
    assert_eq!(m.sum, Some(RawNumber::Raw(json!("12.50"))));
    assert_eq!(m.sum_netto, Some(RawNumber::Integer(1100)));
    assert_eq!(m.comment.as_deref(), Some("note"));
}

#[test]
fn parse_manufacture_rejects_bad_shapes() {
    assert!(parse_manufacture(&json!({"storage_name":"x"})).is_err());
    assert!(parse_manufacture(&json!([1])).is_err());
    assert!(parse_manufacture(&json!({"manufacture_id":1,"products":{}})).is_err());
    assert!(parse_manufacture(&json!({"manufacture_id":1,"storage_id":"abc"})).is_err());
}

#[test]
fn parses_write_offs_nested_shape() {
    let v = json!({"count":1,"page":{"per_page":10,"page":1,"count":1},"data":[{"manufacture_id":12,"storage_id":3,"date":"2026-12-24","products":[{"product_id":9,"type":2,"num":1,"sum":1000,"sum_netto":"900","is_fiscal":0,"write_offs":[{"ingredient_id":1,"type":4,"weight":"0.5"}]}]}]});
    let w = parse_manufactures_write_offs(&v).unwrap();
    assert_eq!(w.count, Some(1));
    assert_eq!(w.page.as_ref().unwrap().per_page, Some(10));
    assert_eq!(w.data.len(), 1);
    let p = &w.data[0].products[0];
    assert_eq!(p.sum, Some(RawNumber::Integer(1000)));
    assert_eq!(p.sum_netto, Some(RawNumber::Integer(900)));
    assert_eq!(p.write_offs[0].weight, Some(RawNumber::Raw(json!("0.5"))));
}

#[test]
fn write_offs_empty_and_bad_shapes() {
    let w = parse_manufactures_write_offs(
        &json!({"count":0,"page":{"per_page":100,"page":1,"count":0},"data":[]}),
    )
    .unwrap();
    assert!(w.data.is_empty());
    assert!(parse_manufactures_write_offs(&json!([1])).is_err());
    assert!(parse_manufactures_write_offs(&json!({"data":{}})).is_err());
}

#[test]
fn query_pairs_omit_unset_and_preserve_wire_names() {
    assert!(GetManufacturesParams::default().query_pairs().is_empty());
    assert_eq!(
        GetManufacturesParams {
            num: Some(5),
            offset: Some(2)
        }
        .query_pairs(),
        vec![("num".into(), "5".into()), ("offset".into(), "2".into())]
    );
    assert_eq!(
        GetManufactureParams {
            manufacture_id: Some(4)
        }
        .query_pairs(),
        vec![("manufacture_id".into(), "4".into())]
    );
    assert!(GetManufactureParams::default().query_pairs().is_empty());
    assert_eq!(
        GetManufacturesWriteOffsParams {
            date_from: Some("2026-12-24".into()),
            date_to: Some("2026-12-24".into()),
            per_page: Some(10),
            page: Some(1)
        }
        .query_pairs(),
        vec![
            ("date_from".into(), "2026-12-24".into()),
            ("date_to".into(), "2026-12-24".into()),
            ("per_page".into(), "10".into()),
            ("page".into(), "1".into())
        ]
    );
}

#[test]
fn json_bodies_match_recorded_wire_shape() {
    let product = ManufactureProductInput {
        id: Some(9),
        type_: Some(2),
        num: Some(1),
        ..Default::default()
    };
    assert_eq!(
        CreateManufactureParams {
            date: Some("2026-12-24".into()),
            storage_id: Some(3),
            products: Some(vec![product.clone()]),
        }
        .json_body(),
        json!({"date":"2026-12-24","storage_id":3,"products":[{"id":9,"type":2,"num":1}]})
    );
    assert_eq!(
        UpdateManufactureParams {
            manufacture_id: Some(12),
            date: Some("2026-12-25".into()),
            storage_id: Some(3),
            products: Some(vec![product]),
        }
        .json_body(),
        json!({"manufacture_id":12,"date":"2026-12-25","storage_id":3,"products":[{"id":9,"type":2,"num":1}]})
    );
    assert_eq!(
        DeleteManufactureParams { manufacture_id: 12 }.json_body(),
        json!({"manufacture_id":12})
    );
}

#[test]
fn debug_redacts_string_field_values() {
    let m = parse_manufacture(
        &json!({"manufacture_id":1,"storage_name":"SECRET-STORAGE","date":"2026-12-24"}),
    )
    .unwrap();
    let shown = format!("{m:?}");
    assert!(!shown.contains("SECRET-STORAGE"), "{shown}");
}

#[test]
fn extra_input_fields_preserved_in_product_body() {
    let mut extra = BTreeMap::new();
    extra.insert("note".to_string(), json!("x"));
    let p = ManufactureProductInput {
        id: Some(9),
        type_: Some(2),
        num: Some(1),
        extra,
    };
    assert_eq!(p.json_body(), json!({"id":9,"type":2,"num":1,"note":"x"}));
}

#[test]
fn parses_move_string_typed_shape_with_ingredients() {
    let v = json!({"moving_id":"42","date":"2026-12-24 12:00:00","from_storage":"4","from_storage_name":"From","to_storage":"5","to_storage_name":"To","user_id":"7","user_name":"User","sum":"10.50","sum_netto":"1000","comment":"note","delete":"0","future":true,"ingredients":[{"link_id":"1","ingredient_id":"11","product_id":"9","ingredient_num":"1","ingredient_sum":"10.50","ingredient_sum_netto":"1000","type":"4","packing_id":"2","extra_field":"x"}]});
    let m = parse_move(&v).unwrap();
    assert_eq!(m.moving_id, 42);
    assert_eq!(m.from_storage, Some(4));
    assert_eq!(m.to_storage, Some(5));
    assert_eq!(m.user_id, Some(7));
    assert_eq!(m.sum, Some(RawNumber::Raw(json!("10.50"))));
    assert_eq!(m.sum_netto, Some(RawNumber::Integer(1000)));
    assert_eq!(m.deleted, Some(0));
    assert_eq!(m.extra.get("future"), Some(&json!(true)));
    assert_eq!(m.ingredients.len(), 1);
    assert_eq!(m.ingredients[0].ingredient_id, Some(11));
    assert_eq!(m.ingredients[0].ingredient_num, Some(RawNumber::Integer(1)));
    assert_eq!(m.ingredients[0].type_, Some(4));
    assert_eq!(m.ingredients[0].extra.get("extra_field"), Some(&json!("x")));
}

#[test]
fn parses_move_numeric_shape_and_missing_ingredients() {
    let v = json!({"moving_id":43,"date":"2026-12-24","from_storage":4,"to_storage":5,"sum":2500,"sum_netto":2200});
    let m = parse_move(&v).unwrap();
    assert_eq!(m.moving_id, 43);
    assert_eq!(m.sum, Some(RawNumber::Integer(2500)));
    assert!(m.ingredients.is_empty());
    assert_eq!(m.from_storage_name, None);
}

#[test]
fn parse_move_rejects_bad_shapes() {
    assert!(parse_move(&json!({"date":"2026-12-24"})).is_err());
    assert!(parse_move(&json!([1])).is_err());
    assert!(parse_move(&json!({"moving_id":1,"ingredients":{}})).is_err());
    assert!(parse_move(&json!({"moving_id":1,"from_storage":"abc"})).is_err());
    assert!(parse_move(&json!({"moving_id":1,"ingredients":[{"ingredient_id":"abc"}]})).is_err());
}

#[test]
fn move_query_pairs_omit_unset_and_preserve_wire_names() {
    assert!(GetMovesParams::default().query_pairs().is_empty());
    assert_eq!(
        GetMovesParams {
            date_from: Some("2026-12-01".into()),
            date_to: Some("2026-12-24".into()),
        }
        .query_pairs(),
        vec![
            ("dateFrom".into(), "2026-12-01".into()),
            ("dateTo".into(), "2026-12-24".into())
        ]
    );
    assert_eq!(
        GetMoveParams {
            move_id: Some(42),
            timezone: Some("client".into()),
        }
        .query_pairs(),
        vec![
            ("move_id".into(), "42".into()),
            ("timezone".into(), "client".into())
        ]
    );
    assert!(GetMoveParams::default().query_pairs().is_empty());
}

fn moving_ingredient() -> MovingIngredientInput {
    MovingIngredientInput {
        id: Some(11),
        type_: Some(4),
        num: Some(RawNumber::Integer(1)),
        sum: Some(RawNumber::Integer(1)),
        ..Default::default()
    }
}

#[test]
fn moving_bodies_use_nested_moving_from_and_to_storage() {
    let create = CreateMovingParams {
        moving: MovingInput {
            date: Some("2026-12-24 12:00:00".into()),
            from_storage: Some(4),
            to_storage: Some(5),
            comment: Some("synthetic".into()),
            ..Default::default()
        },
        ingredient: Some(vec![moving_ingredient()]),
    };
    assert_eq!(
        create.json_body(),
        json!({"moving":{"date":"2026-12-24 12:00:00","from_storage":4,"to_storage":5,"comment":"synthetic"},"ingredient":[{"id":11,"type":4,"num":1,"sum":1}]})
    );
    let body = create.json_body();
    assert!(!body.to_string().contains("from_storage_id"));
    assert!(!body.to_string().contains("to_storage_id"));

    let update = UpdateMovingParams {
        moving: MovingInput {
            moving_id: Some(42),
            date: Some("2026-12-25 12:00:00".into()),
            from_storage: Some(4),
            to_storage: Some(5),
            ..Default::default()
        },
        ingredient: Some(vec![moving_ingredient()]),
    };
    assert_eq!(
        update.json_body(),
        json!({"moving":{"moving_id":42,"date":"2026-12-25 12:00:00","from_storage":4,"to_storage":5},"ingredient":[{"id":11,"type":4,"num":1,"sum":1}]})
    );
    assert_eq!(
        DeleteMovingParams { moving_id: 42 }.json_body(),
        json!({"moving_id":42})
    );
}

#[test]
fn moving_ingredient_sum_keeps_raw_decimal_and_extras_preserved() {
    let mut ingredient_extra = BTreeMap::new();
    ingredient_extra.insert("note".to_string(), json!("x"));
    let ingredient = MovingIngredientInput {
        id: Some(11),
        type_: Some(4),
        num: Some(RawNumber::Integer(1)),
        sum: Some(RawNumber::Raw(json!("0.50"))),
        extra: ingredient_extra,
        ..Default::default()
    };
    assert_eq!(
        ingredient.json_body(),
        json!({"id":11,"type":4,"num":1,"sum":"0.50","note":"x"})
    );
    let mut moving_extra = BTreeMap::new();
    moving_extra.insert("future".to_string(), json!(true));
    let moving = MovingInput {
        date: Some("2026-12-24".into()),
        extra: moving_extra,
        ..Default::default()
    };
    assert_eq!(
        moving.json_body(),
        json!({"date":"2026-12-24","future":true})
    );
}

#[test]
fn moving_ack_helpers_require_decodable_success_and_id() {
    assert_eq!(
        parse_success_id_ack(&json!({"success":1,"response":42}), "storage.createMoving").unwrap(),
        42
    );
    assert_eq!(
        parse_success_id_ack(
            &json!({"success":1,"response":"42"}),
            "storage.updateMoving"
        )
        .unwrap(),
        42
    );
    for bad in [
        json!({"success":0,"response":42}),
        json!({"success":1}),
        json!({"success":1,"response":{}}),
        json!({"success":"yes","response":42}),
        json!({"success":null,"response":42}),
        json!({"response":42}),
        json!({"response":"abc"}),
    ] {
        assert!(
            matches!(
                parse_success_id_ack(&bad, "storage.createMoving"),
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{bad}"
        );
    }
    assert!(parse_success_bool_ack(&json!({"success":1}), "storage.deleteMoving").unwrap());
    assert!(!parse_success_bool_ack(&json!({"success":0}), "storage.deleteMoving").unwrap());
    for bad in [
        json!({"success":2}),
        json!({"success":"yes"}),
        json!({"success":null}),
        json!({"response":true}),
        json!({}),
    ] {
        assert!(
            matches!(
                parse_success_bool_ack(&bad, "storage.deleteMoving"),
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{bad}"
        );
    }
}

#[test]
fn move_debug_redacts_string_field_values() {
    let m = parse_move(
        &json!({"moving_id":1,"from_storage_name":"SECRET-FROM","user_name":"SECRET-USER","comment":"SECRET-NOTE","date":"2026-12-24"}),
    )
    .unwrap();
    let shown = format!("{m:?}");
    assert!(!shown.contains("SECRET"), "{shown}");
}

#[test]
fn parses_supply_list_string_shape() {
    let v = json!({"supply_id":"46","storage_id":"3","supplier_id":"8","date":"2026-12-24","account_id":null,"supply_sum":"12345","supply_sum_netto":"11000","supply_comment":"note","storage_name":"Main","supplier_name":"Supplier","delete":"0","future":true});
    let s = parse_supply(&v).unwrap();
    assert_eq!(s.supply_id, 46);
    assert_eq!(s.storage_id, Some(3));
    assert_eq!(s.account_id, None);
    assert_eq!(s.supply_sum, Some(RawNumber::Integer(12345)));
    assert_eq!(s.deleted, Some(0));
    assert_eq!(s.extra.get("future"), Some(&json!(true)));
    assert_eq!(s.supply_comment.as_deref(), Some("note"));
    assert_eq!(s.supplier_id, Some(8));
}

#[test]
fn parses_supply_list_numeric_shape_and_decimal_raw() {
    let v = json!({"supply_id":47,"storage_id":3,"supplier_id":8,"date":"2026-12-24","account_id":2,"supply_sum":"12.50","supply_sum_netto":1100,"delete":"1"});
    let s = parse_supply(&v).unwrap();
    assert_eq!(s.supply_sum, Some(RawNumber::Raw(json!("12.50"))));
    assert_eq!(s.supply_sum_netto, Some(RawNumber::Integer(1100)));
    assert_eq!(s.account_id, Some(2));
    assert_eq!(s.deleted, Some(1));
}

#[test]
fn supply_comment_reads_supply_comment_not_supplier_comment() {
    let v = json!({"supply_id":46,"supply_comment":"real","supplier_comment":"foreign"});
    let s = parse_supply(&v).unwrap();
    assert_eq!(s.supply_comment.as_deref(), Some("real"));
    assert_eq!(s.extra.get("supplier_comment"), Some(&json!("foreign")));
    let d = parse_supply_detail(
        &json!({"supply_id":46,"supply_comment":"real-d","supplier_comment":"foreign-d"}),
    )
    .unwrap();
    assert_eq!(d.supply_comment.as_deref(), Some("real-d"));
    assert_eq!(d.extra.get("supplier_comment"), Some(&json!("foreign-d")));
    // Absence of supply_comment must not fall back to supplier_comment.
    let only_foreign = parse_supply(&json!({"supply_id":46,"supplier_comment":"foreign"})).unwrap();
    assert_eq!(only_foreign.supply_comment, None);
}

#[test]
fn parse_supply_rejects_bad_shapes() {
    assert!(parse_supply(&json!({"storage_id":3})).is_err());
    assert!(parse_supply(&json!([1])).is_err());
    assert!(parse_supply(&json!({"supply_id":1,"storage_id":"abc"})).is_err());
}

#[test]
fn parses_supply_detail_numeric_shape_with_ingredients() {
    let v = json!({"supply_id":46,"in_inventory":"1","storage_id":3,"supplier_id":8,"date":"2026-12-24 12:00:00","account_id":2,"supply_sum":12345,"supply_comment":"note","storage_name":"Main","supplier_name":"Supplier","ingredients":[{"ingredient_id":11,"product_id":9,"supply_ingredient_num":1,"supply_ingredient_sum":12345,"ingredient_name":"Flour","ingredient_unit":"kg","pack_id":2,"type":4,"ing_delete":"0","tax_id":3,"future":"x"}]});
    let s = parse_supply_detail(&v).unwrap();
    assert_eq!(s.supply_id, 46);
    assert_eq!(s.in_inventory, Some(1));
    assert_eq!(s.supply_sum, Some(RawNumber::Integer(12345)));
    assert_eq!(s.ingredients.len(), 1);
    assert_eq!(s.ingredients[0].ingredient_id, Some(11));
    assert_eq!(
        s.ingredients[0].supply_ingredient_num,
        Some(RawNumber::Integer(1))
    );
    assert_eq!(s.ingredients[0].type_, Some(4));
    assert_eq!(s.ingredients[0].ing_delete, Some(0));
    assert_eq!(s.ingredients[0].extra.get("future"), Some(&json!("x")));
    assert_eq!(s.supply_comment.as_deref(), Some("note"));
}

#[test]
fn parse_supply_detail_missing_ingredients_and_bad_shapes() {
    let s = parse_supply_detail(&json!({"supply_id":"46","supply_sum":"99"})).unwrap();
    assert!(s.ingredients.is_empty());
    assert_eq!(s.supply_sum, Some(RawNumber::Integer(99)));
    assert!(parse_supply_detail(&json!({"date":"2026-12-24"})).is_err());
    assert!(parse_supply_detail(&json!([1])).is_err());
    assert!(parse_supply_detail(&json!({"supply_id":1,"ingredients":{}})).is_err());
}

#[test]
fn parses_supply_ingredient_entry_string_and_numeric_shapes() {
    let v = json!({"ingredient_id":"11","supply_ingredient_num":"2","supply_ingredient_sum":"1000","supply_ingredient_sum_netto":"900","ingredient_name":"Flour","ingredient_unit":"kg","tax_id":3});
    let e = parse_supply_ingredient_entry(&v).unwrap();
    assert_eq!(e.ingredient_id, Some(11));
    assert_eq!(e.supply_ingredient_num, Some(RawNumber::Integer(2)));
    assert_eq!(e.supply_ingredient_sum_netto, Some(RawNumber::Integer(900)));
    assert_eq!(e.tax_id, Some(3));
    let v2 = json!({"ingredient_id":11,"supply_ingredient_num":"0.5","supply_ingredient_sum":1000,"tax_id":"3"});
    let e2 = parse_supply_ingredient_entry(&v2).unwrap();
    assert_eq!(e2.supply_ingredient_num, Some(RawNumber::Raw(json!("0.5"))));
    assert!(parse_supply_ingredient_entry(&json!([1])).is_err());
    assert!(parse_supply_ingredient_entry(&json!({"tax_id":"abc"})).is_err());
}

#[test]
fn parses_supplier_string_shape_and_preserves_unknown() {
    let v = json!({"supplier_id":"8","supplier_name":"Supplier","supplier_phone":"+380000000000","supplier_adress":"Street 1","supplier_comment":"note","supplier_code":"12345678","supplier_tin":"1234567890","delete":"0","future":1});
    let s = parse_supplier(&v).unwrap();
    assert_eq!(s.supplier_id, 8);
    assert_eq!(s.supplier_adress.as_deref(), Some("Street 1"));
    assert_eq!(s.supplier_code.as_deref(), Some("12345678"));
    assert_eq!(s.deleted, Some(0));
    assert_eq!(s.extra.get("future"), Some(&json!(1)));
    let numeric = parse_supplier(&json!({"supplier_id":9,"delete":1})).unwrap();
    assert_eq!(numeric.deleted, Some(1));
    assert!(parse_supplier(&json!({"supplier_name":"x"})).is_err());
    assert!(parse_supplier(&json!([1])).is_err());
}

#[test]
fn supply_query_pairs_preserve_wire_names() {
    assert!(GetSuppliesParams::default().query_pairs().is_empty());
    assert_eq!(
        GetSuppliesParams {
            date_from: Some("2026-12-01".into()),
            date_to: Some("2026-12-24".into()),
            limit: Some(10),
            offset: Some(2),
        }
        .query_pairs(),
        vec![
            ("dateFrom".into(), "2026-12-01".into()),
            ("dateTo".into(), "2026-12-24".into()),
            ("limit".into(), "10".into()),
            ("offset".into(), "2".into()),
        ]
    );
    assert_eq!(
        GetSupplyParams {
            supply_id: Some(46)
        }
        .query_pairs(),
        vec![("supply_id".into(), "46".into())]
    );
    assert!(GetSupplyParams::default().query_pairs().is_empty());
    assert_eq!(
        GetSupplyIngredientsParams {
            supply_id: Some(46)
        }
        .query_pairs(),
        vec![("supply_id".into(), "46".into())]
    );
    assert!(GetSuppliersParams::default().query_pairs().is_empty());
    assert_eq!(
        GetSuppliersParams { id_1c: Some(true) }.query_pairs(),
        vec![("id_1c".into(), "true".into())]
    );
    assert!(GetSuppliersParams { id_1c: Some(false) }
        .query_pairs()
        .is_empty());
}

fn supply_ingredient_input() -> SupplyIngredientInput {
    SupplyIngredientInput {
        id: Some(11),
        type_: Some(4),
        num: Some(RawNumber::Integer(1)),
        sum: Some(RawNumber::Integer(1)),
        ..Default::default()
    }
}

#[test]
fn supply_bodies_use_nested_supply_and_ingredient() {
    let create = CreateSupplyParams {
        supply: SupplyInput {
            date: Some("2026-12-24 12:00:00".into()),
            supplier_id: Some(8),
            storage_id: Some(3),
            supply_comment: Some("synthetic".into()),
            ..Default::default()
        },
        ingredient: Some(vec![supply_ingredient_input()]),
    };
    assert_eq!(
        create.json_body(),
        json!({"supply":{"date":"2026-12-24 12:00:00","supplier_id":8,"storage_id":3,"supply_comment":"synthetic"},"ingredient":[{"id":11,"type":4,"num":1,"sum":1}]})
    );
    let update = UpdateSupplyParams {
        supply: SupplyInput {
            supply_id: Some(46),
            date: Some("2026-12-25 12:00:00".into()),
            supplier_id: Some(8),
            storage_id: Some(3),
            ..Default::default()
        },
        ingredient: Some(vec![supply_ingredient_input()]),
    };
    assert_eq!(
        update.json_body(),
        json!({"supply":{"supply_id":46,"date":"2026-12-25 12:00:00","supplier_id":8,"storage_id":3},"ingredient":[{"id":11,"type":4,"num":1,"sum":1}]})
    );
    assert_eq!(
        DeleteSupplyParams { supply_id: 46 }.json_body(),
        json!({"supply_id":46})
    );
}

#[test]
fn fractional_num_serializes_exactly_in_supply_and_moving_bodies() {
    let supply = SupplyIngredientInput {
        id: Some(11),
        type_: Some(4),
        num: Some(RawNumber::Raw(json!("0.5"))),
        sum: Some(RawNumber::Integer(1)),
        ..Default::default()
    };
    assert_eq!(
        supply.json_body(),
        json!({"id":11,"type":4,"num":"0.5","sum":1})
    );
    let create = CreateSupplyParams {
        supply: SupplyInput {
            supplier_id: Some(8),
            ..Default::default()
        },
        ingredient: Some(vec![supply.clone()]),
    };
    assert_eq!(
        create.json_body().pointer("/ingredient/0/num"),
        Some(&json!("0.5"))
    );
    let update = UpdateSupplyParams {
        supply: SupplyInput {
            supply_id: Some(46),
            ..Default::default()
        },
        ingredient: Some(vec![supply]),
    };
    assert_eq!(
        update.json_body().pointer("/ingredient/0/num"),
        Some(&json!("0.5"))
    );
    let moving = MovingIngredientInput {
        id: Some(11),
        type_: Some(4),
        num: Some(RawNumber::Raw(json!("0.5"))),
        sum: Some(RawNumber::Integer(1)),
        ..Default::default()
    };
    assert_eq!(
        moving.json_body(),
        json!({"id":11,"type":4,"num":"0.5","sum":1})
    );
    let create = CreateMovingParams {
        moving: MovingInput::default(),
        ingredient: Some(vec![moving]),
    };
    assert_eq!(
        create.json_body().pointer("/ingredient/0/num"),
        Some(&json!("0.5"))
    );
    // Integer forms still serialize as integers.
    let int = SupplyIngredientInput {
        num: Some(RawNumber::Integer(2)),
        ..Default::default()
    };
    assert_eq!(int.json_body(), json!({"num":2}));
}

#[test]
fn supply_ingredient_input_keeps_raw_decimal_and_extras() {
    let mut extra = BTreeMap::new();
    extra.insert("note".to_string(), json!("x"));
    let input = SupplyIngredientInput {
        id: Some(11),
        type_: Some(4),
        num: Some(RawNumber::Integer(1)),
        sum: Some(RawNumber::Raw(json!("0.50"))),
        packing: Some(2),
        tax_id: Some(3),
        extra,
    };
    assert_eq!(
        input.json_body(),
        json!({"id":11,"type":4,"num":1,"sum":"0.50","packing":2,"tax_id":3,"note":"x"})
    );
}

#[test]
fn create_supplier_body_uses_flat_wire_names() {
    assert_eq!(
        CreateSupplierParams {
            supplier_name: Some("Supplier".into()),
            supplier_adress: Some("Street 1".into()),
            supplier_phone: Some("+380000000000".into()),
            supplier_code: Some("12345678".into()),
            supplier_tin: Some("1234567890".into()),
            supplier_comment: Some("note".into()),
        }
        .json_body(),
        json!({"supplier_name":"Supplier","supplier_adress":"Street 1","supplier_phone":"+380000000000","supplier_code":"12345678","supplier_tin":"1234567890","supplier_comment":"note"})
    );
    assert_eq!(CreateSupplierParams::default().json_body(), json!({}));
}

#[test]
fn supply_debug_redacts_string_field_values() {
    let s = parse_supply(
        &json!({"supply_id":1,"date":"2026-12-24","supply_comment":"SECRET-NOTE","storage_name":"SECRET-STORAGE","supplier_name":"SECRET-SUPPLIER"}),
    )
    .unwrap();
    assert_eq!(s.supply_comment.as_deref(), Some("SECRET-NOTE"));
    let shown = format!("{s:?}");
    assert!(!shown.contains("SECRET"), "{shown}");
    let sup = parse_supplier(
        &json!({"supplier_id":1,"supplier_name":"SECRET-SUPPLIER","supplier_phone":"SECRET-PHONE","supplier_code":"SECRET-CODE"}),
    )
    .unwrap();
    let shown = format!("{sup:?}");
    assert!(!shown.contains("SECRET"), "{shown}");
}

#[test]
fn supply_account_id_empty_string_is_absent_and_decimal_sum_stays_raw() {
    let s = parse_supply_detail(
        &json!({"supply_id":27,"account_id":"","supply_sum":"1.30","ingredients":[{"ingredient_id":12,"type":10,"supply_ingredient_sum":"1.30"}]}),
    )
    .unwrap();
    assert_eq!(s.account_id, None);
    assert_eq!(s.supply_sum, Some(RawNumber::Raw(json!("1.30"))));
    assert_eq!(s.ingredients[0].type_, Some(10));
    let listed = parse_supply(&json!({"supply_id":27,"account_id":"","supply_sum":"200"})).unwrap();
    assert_eq!(listed.account_id, None);
}

#[test]
fn parses_ingredient_write_off_string_shape_and_preserves_unknown() {
    let v = json!({"write_off_id":"77","transaction_id":"900","storage_id":"3","to_storage":"0","ingredient_id":"11","product_id":"9","modificator_id":"0","prepack_id":"2","tr_product_id":"5","weight":"1.50","cost":"12345","cost_netto":11000,"user_id":"7","type":"2","time":"1700000000","date":"2026-12-24","unit":"kg","product_name":"Dish","name":"Waiter","reason":"note","future":true});
    let row = parse_ingredient_write_off(&v).unwrap();
    assert_eq!(row.write_off_id, 77);
    assert_eq!(row.ingredient_id, Some(11));
    assert_eq!(row.weight, Some(RawNumber::Raw(json!("1.50"))));
    assert_eq!(row.cost, Some(RawNumber::Integer(12345)));
    assert_eq!(row.cost_netto, Some(RawNumber::Integer(11000)));
    assert_eq!(row.type_, Some(2));
    assert_eq!(row.extra.get("future"), Some(&json!(true)));
}

#[test]
fn parse_ingredient_write_off_rejects_bad_shapes() {
    assert!(parse_ingredient_write_off(&json!({"storage_id":3})).is_err());
    assert!(parse_ingredient_write_off(&json!([1])).is_err());
    assert!(parse_ingredient_write_off(&json!({"write_off_id":1,"storage_id":"abc"})).is_err());
}

#[test]
fn write_off_query_pairs_preserve_wire_names() {
    assert!(GetIngredientWriteOffParams::default()
        .query_pairs()
        .is_empty());
    assert_eq!(
        GetIngredientWriteOffParams {
            date_from: Some("2026-12-01".into()),
            date_to: Some("2026-12-24".into()),
            storage_id: Some(3),
            ingredient_id: Some(11),
        }
        .query_pairs(),
        vec![
            ("dateFrom".into(), "2026-12-01".into()),
            ("dateTo".into(), "2026-12-24".into()),
            ("storage_id".into(), "3".into()),
            ("ingredient_id".into(), "11".into()),
        ]
    );
    assert!(GetWastesParams::default().query_pairs().is_empty());
    assert_eq!(
        GetWastesParams {
            date_from: Some("2026-12-01".into()),
            date_to: Some("2026-12-24".into()),
            id_1c: Some(true),
        }
        .query_pairs(),
        vec![
            ("dateFrom".into(), "2026-12-01".into()),
            ("dateTo".into(), "2026-12-24".into()),
            ("1c_id".into(), "true".into()),
        ]
    );
    assert!(!GetWastesParams {
        id_1c: Some(false),
        ..Default::default()
    }
    .query_pairs()
    .iter()
    .any(|(k, _)| k == "1c_id"));
    assert_eq!(
        GetWasteParams { waste_id: Some(5) }.query_pairs(),
        vec![("waste_id".into(), "5".into())]
    );
    assert!(GetWasteReasonsParams::default().query_pairs().is_empty());
}

#[test]
fn parses_waste_summary_string_and_numeric_shapes() {
    let row = parse_waste_summary(
        &json!({"waste_id":"5","total_sum":"100","total_sum_netto":"90.50","user_id":"7","storage_id":"3","date":"2026-12-24","reason_id":"2","reason_name":"Expired","delete":"1","future":1}),
    )
    .unwrap();
    assert_eq!(row.waste_id, 5);
    assert_eq!(row.total_sum, Some(RawNumber::Integer(100)));
    assert_eq!(row.total_sum_netto, Some(RawNumber::Raw(json!("90.50"))));
    assert_eq!(row.deleted, Some(1));
    assert_eq!(row.extra.get("future"), Some(&json!(1)));
    let numeric =
        parse_waste_summary(&json!({"waste_id":6,"total_sum":200,"reason_name":null,"delete":0}))
            .unwrap();
    assert_eq!(numeric.waste_id, 6);
    assert_eq!(numeric.reason_name, None);
    assert!(parse_waste_summary(&json!({"total_sum":1})).is_err());
}

#[test]
fn parses_waste_detail_with_elements_and_ingredients() {
    let v = json!({"waste_id":"5","total_sum":"100","user_id":7,"storage_id":"3","date":"2026-12-24","reason_id":2,"reason_name":"Expired","elements":[{"type":4,"product_id":9,"modificator_id":0,"ingredient_id":"11","count":"1","ingredients":[{"write_off_id":5,"ingredient_id":"11","product_id":9,"modificator_id":0,"prepack_id":2,"weight":"1.50","unit":"kg","cost":"100","cost_netto":90}]}],"future":true});
    let detail = parse_waste_detail(&v).unwrap();
    assert_eq!(detail.waste_id, 5);
    assert_eq!(detail.elements.len(), 1);
    assert_eq!(detail.elements[0].type_, Some(4));
    assert_eq!(detail.elements[0].count, Some(RawNumber::Integer(1)));
    assert_eq!(detail.elements[0].ingredients[0].ingredient_id, Some(11));
    assert_eq!(
        detail.elements[0].ingredients[0].weight,
        Some(RawNumber::Raw(json!("1.50")))
    );
    assert_eq!(
        detail.elements[0].ingredients[0].cost_netto,
        Some(RawNumber::Integer(90))
    );
    assert_eq!(detail.extra.get("future"), Some(&json!(true)));
    let bare = parse_waste_detail(&json!({"waste_id":6})).unwrap();
    assert!(bare.elements.is_empty());
    assert!(parse_waste_detail(&json!({"waste_id":6,"elements":{}})).is_err());
    assert!(parse_waste_detail(&json!([1])).is_err());
}

#[test]
fn parses_waste_reason_shapes() {
    let reason =
        parse_waste_reason(&json!({"reason_id":"2","name":"Expired","future":true})).unwrap();
    assert_eq!(reason.reason_id, 2);
    assert_eq!(reason.name.as_deref(), Some("Expired"));
    assert_eq!(reason.extra.get("future"), Some(&json!(true)));
    let numeric = parse_waste_reason(&json!({"reason_id":3})).unwrap();
    assert_eq!(numeric.reason_id, 3);
    assert_eq!(numeric.name, None);
    assert!(parse_waste_reason(&json!({"name":"x"})).is_err());
}

#[test]
fn write_off_bodies_match_recorded_wire_shape() {
    let ingredient = WriteOffIngredientInput {
        id: Some(11),
        type_: Some(4),
        weight: Some(RawNumber::Integer(1)),
        sum: Some(RawNumber::Integer(1)),
        ..Default::default()
    };
    assert_eq!(
        CreateWriteOffParams {
            write_off: WriteOffInput {
                date: Some("2026-12-22 12:00:00".into()),
                storage_id: Some(4),
                ..Default::default()
            },
            ingredient: Some(vec![ingredient.clone()]),
        }
        .json_body(),
        json!({"write_off":{"date":"2026-12-22 12:00:00","storage_id":4},"ingredient":[{"id":11,"type":4,"weight":1,"sum":1}]})
    );
    assert_eq!(
        UpdateWriteOffParams {
            write_off: WriteOffInput {
                id: Some(5),
                date: Some("2026-12-23 12:00:00".into()),
                storage_id: Some(4),
                reason_id: Some(2),
                ..Default::default()
            },
            ingredient: Some(vec![ingredient]),
        }
        .json_body(),
        json!({"write_off":{"id":5,"date":"2026-12-23 12:00:00","storage_id":4,"reason_id":2},"ingredient":[{"id":11,"type":4,"weight":1,"sum":1}]})
    );
    assert_eq!(
        DeleteWriteOffParams { write_off_id: 5 }.json_body(),
        json!({"write_off_id":5})
    );
}

#[test]
fn write_off_ingredient_preserves_decimal_raw_and_extra() {
    let mut extra = BTreeMap::new();
    extra.insert("note".to_string(), json!("x"));
    let input = WriteOffIngredientInput {
        id: Some(11),
        type_: Some(4),
        weight: Some(RawNumber::Raw(json!("0.50"))),
        sum: Some(RawNumber::Raw(json!("1.30"))),
        packing: Some(2),
        reason: Some("note".into()),
        extra,
    };
    assert_eq!(
        input.json_body(),
        json!({"id":11,"type":4,"weight":"0.50","sum":"1.30","packing":2,"reason":"note","note":"x"})
    );
}

#[test]
fn write_off_debug_redacts_string_field_values() {
    let row = parse_ingredient_write_off(
        &json!({"write_off_id":1,"date":"2026-12-24","product_name":"SECRET-DISH","name":"SECRET-WAITER"}),
    )
    .unwrap();
    let shown = format!("{row:?}");
    assert!(!shown.contains("SECRET"), "{shown}");
    let detail = parse_waste_detail(
        &json!({"waste_id":1,"date":"2026-12-24","reason_name":"SECRET-REASON"}),
    )
    .unwrap();
    assert!(!format!("{detail:?}").contains("SECRET"));
}

#[test]
fn parses_storage_string_and_numeric_shapes() {
    let v = json!({"storage_id":"4","storage_name":"Main","storage_adress":"scratch","delete":"0","future":1});
    let s = parse_storage(&v).unwrap();
    assert_eq!(s.storage_id, 4);
    assert_eq!(s.storage_name.as_deref(), Some("Main"));
    assert_eq!(s.storage_adress.as_deref(), Some("scratch"));
    assert_eq!(s.deleted, Some(0));
    assert_eq!(s.extra.get("future"), Some(&json!(1)));
    let v = json!({"storage_id":5,"storage_name":"Other","storage_adress":"elsewhere","delete":1});
    let s = parse_storage(&v).unwrap();
    assert_eq!(s.storage_id, 5);
    assert_eq!(s.deleted, Some(1));
}

#[test]
fn parse_storage_rejects_bad_shapes() {
    assert!(parse_storage(&json!({"storage_name":"x"})).is_err());
    assert!(parse_storage(&json!([1])).is_err());
    assert!(parse_storage(&json!({"storage_id":1,"delete":"abc"})).is_err());
}

#[test]
fn storage_query_and_body_shapes() {
    assert!(GetStoragesParams::default().query_pairs().is_empty());
    assert_eq!(
        GetStorageParams {
            storage_id: Some(4)
        }
        .query_pairs(),
        vec![("storage_id".into(), "4".into())]
    );
    assert!(GetStorageParams::default().query_pairs().is_empty());
    assert_eq!(
        CreateStorageParams {
            storage_name: Some("Main".into()),
            storage_adress: Some("scratch".into()),
        }
        .json_body(),
        json!({"storage_name":"Main","storage_adress":"scratch"})
    );
    assert_eq!(CreateStorageParams::default().json_body(), json!({}));
    assert_eq!(
        UpdateStorageParams {
            storage_id: Some(4),
            storage_name: Some("Main-UPD".into()),
            storage_adress: Some("scratch-upd".into()),
        }
        .json_body(),
        json!({"storage_id":4,"storage_name":"Main-UPD","storage_adress":"scratch-upd"})
    );
    assert_eq!(
        UpdateStorageParams {
            storage_id: Some(4),
            ..Default::default()
        }
        .json_body(),
        json!({"storage_id":4})
    );
}

#[test]
fn parses_pack_string_and_numeric_shapes_keeping_decimal_count_raw() {
    let v = json!({"pack_id":"7","name":"Box","unit":"kg","count":0.5,"type":"1","future":true});
    let pack = parse_pack(&v).unwrap();
    assert_eq!(pack.pack_id, 7);
    assert_eq!(pack.name.as_deref(), Some("Box"));
    assert_eq!(pack.unit.as_deref(), Some("kg"));
    assert_eq!(pack.count, Some(RawNumber::Raw(json!(0.5))));
    assert_eq!(pack.type_, Some(1));
    assert_eq!(pack.extra.get("future"), Some(&json!(true)));
    let v = json!({"pack_id":8,"name":"Pcs","unit":"p","count":"2","type":0});
    let pack = parse_pack(&v).unwrap();
    assert_eq!(pack.count, Some(RawNumber::Integer(2)));
    assert_eq!(pack.type_, Some(0));
}

#[test]
fn parse_pack_rejects_bad_shapes() {
    assert!(parse_pack(&json!({"name":"x"})).is_err());
    assert!(parse_pack(&json!("x")).is_err());
    assert!(parse_pack(&json!({"pack_id":1,"type":"abc"})).is_err());
}

#[test]
fn pack_query_and_body_shapes() {
    assert!(GetPacksParams::default().query_pairs().is_empty());
    assert_eq!(
        GetPackParams { pack_id: Some(7) }.query_pairs(),
        vec![("pack_id".into(), "7".into())]
    );
    assert!(GetPackParams::default().query_pairs().is_empty());
    assert_eq!(
        CreatePackParams {
            name: Some("Box".into()),
            unit: Some("kg".into()),
            count: Some(RawNumber::Raw(json!(0.5))),
        }
        .json_body(),
        json!({"name":"Box","unit":"kg","count":0.5})
    );
    assert_eq!(
        CreatePackParams {
            name: Some("Pcs".into()),
            unit: Some("p".into()),
            count: Some(RawNumber::Integer(2)),
        }
        .json_body(),
        json!({"name":"Pcs","unit":"p","count":2})
    );
    assert_eq!(CreatePackParams::default().json_body(), json!({}));
}

#[test]
fn parses_storage_inventory_string_and_numeric_shapes() {
    let v = json!({"inventory_id":"9","storage_id":"4","date_start":"2026-12-01 00:00:00","date_end":"2026-12-24 00:00:00","date_set":"0000-00-00 00:00:00","date_inventory":"2026-12-24 10:00:00","sum":"12345","sum_netto":1100,"inventory_status":"1","future":true});
    let row = parse_storage_inventory(&v).unwrap();
    assert_eq!(row.inventory_id, 9);
    assert_eq!(row.storage_id, Some(4));
    assert_eq!(row.date_set.as_deref(), Some("0000-00-00 00:00:00"));
    assert_eq!(row.sum, Some(RawNumber::Integer(12345)));
    assert_eq!(row.sum_netto, Some(RawNumber::Integer(1100)));
    assert_eq!(row.inventory_status, Some(1));
    assert_eq!(row.extra.get("future"), Some(&json!(true)));
    let v = json!({"inventory_id":10,"storage_id":4,"date_start":"2026-12-01","sum":"12.50","inventory_status":0});
    let row = parse_storage_inventory(&v).unwrap();
    assert_eq!(row.sum, Some(RawNumber::Raw(json!("12.50"))));
    assert_eq!(row.inventory_status, Some(0));
}

#[test]
fn parse_storage_inventory_rejects_bad_shapes() {
    assert!(parse_storage_inventory(&json!({"storage_id":4})).is_err());
    assert!(parse_storage_inventory(&json!([1])).is_err());
    assert!(parse_storage_inventory(&json!({"inventory_id":1,"storage_id":"abc"})).is_err());
}

#[test]
fn storage_inventory_query_omits_unset_storage_id() {
    assert!(GetStorageInventoriesParams::default()
        .query_pairs()
        .is_empty());
    assert_eq!(
        GetStorageInventoriesParams {
            storage_id: Some(4)
        }
        .query_pairs(),
        vec![("storage_id".into(), "4".into())]
    );
}

#[test]
fn parses_inventory_ingredients_keyed_shape_with_charges() {
    let v = json!({
        "ingredients": {
            "115": {"item_id":"11","item":"Flour","startrest":10,"startrestcurrency":1000,"income":2,"charges":1,"writeoff":0,"estimatedrest":-1,"primecost":900,"factrest":"9.5","unit":"kg","db_unit":"g","future":true},
            "116": {"item_id":12,"item":"Sugar","startrest":"5","charges":"0.5"}
        },
        "manufactures": [],
        "prepacks": {
            "930": {"product_id":"30","product_name":"Dish","type":"2","weight_flag":"0","delete":"0","factrest":1,"count":2,"cost":500,"cost_netto":"450","saved":0}
        }
    });
    let parsed = parse_inventory_ingredients(&v).unwrap();
    assert_eq!(parsed.ingredients.len(), 2);
    assert_eq!(parsed.ingredients[0].item_id, Some(11));
    assert_eq!(parsed.ingredients[0].charges, Some(RawNumber::Integer(1)));
    assert_eq!(
        parsed.ingredients[0].estimatedrest,
        Some(RawNumber::Integer(-1))
    );
    assert_eq!(parsed.ingredients[0].factrest.as_deref(), Some("9.5"));
    assert_eq!(
        parsed.ingredients[0].extra.get("future"),
        Some(&json!(true))
    );
    assert_eq!(
        parsed.ingredients[1].charges,
        Some(RawNumber::Raw(json!("0.5")))
    );
    assert!(parsed.manufactures.is_empty());
    assert_eq!(parsed.prepacks.len(), 1);
    assert_eq!(parsed.prepacks[0].product_id, Some(30));
    assert_eq!(parsed.prepacks[0].cost_netto, Some(RawNumber::Integer(450)));
}

#[test]
fn parses_inventory_ingredients_array_shape_and_preserves_manufactures() {
    let v = json!({
        "ingredients": [{"item_id":11,"charges":3}],
        "manufactures": [{"manufacture_id":1,"note":"keep"}],
        "prepacks": [{"product_id":30,"count":2}]
    });
    let parsed = parse_inventory_ingredients(&v).unwrap();
    assert_eq!(parsed.ingredients.len(), 1);
    assert_eq!(parsed.manufactures.len(), 1);
    assert_eq!(parsed.manufactures[0]["note"], json!("keep"));
    assert_eq!(parsed.prepacks.len(), 1);
    let empty =
        parse_inventory_ingredients(&json!({"ingredients":{},"manufactures":[],"prepacks":[]}))
            .unwrap();
    assert!(empty.ingredients.is_empty());
    assert!(empty.prepacks.is_empty());
}

#[test]
fn parse_inventory_ingredients_rejects_bad_shapes() {
    assert!(parse_inventory_ingredients(&json!([1])).is_err());
    assert!(parse_inventory_ingredients(&json!({"ingredients":42})).is_err());
    assert!(parse_inventory_ingredients(&json!({"prepacks":"x"})).is_err());
    assert!(parse_inventory_ingredients(&json!({"ingredients":[{"item_id":"abc"}]})).is_err());
}

#[test]
fn inventory_ingredients_query_keeps_storage_and_inventory_ids() {
    assert!(GetInventoryIngredientsParams::default()
        .query_pairs()
        .is_empty());
    assert_eq!(
        GetInventoryIngredientsParams {
            storage_id: Some(4),
            inventory_id: None
        }
        .query_pairs(),
        vec![("storage_id".into(), "4".into())]
    );
    assert_eq!(
        GetInventoryIngredientsParams {
            storage_id: None,
            inventory_id: Some(9)
        }
        .query_pairs(),
        vec![("inventory_id".into(), "9".into())]
    );
    // Both set: inventory_id is the more specific selector and wins.
    assert_eq!(
        GetInventoryIngredientsParams {
            storage_id: Some(4),
            inventory_id: Some(9)
        }
        .query_pairs(),
        vec![("inventory_id".into(), "9".into())]
    );
}

#[test]
fn parses_leftovers_global_shape_without_storage_fields() {
    let v = json!({"ingredient_id":"11","ingredient_name":"Flour","ingredient_left":"10.5","limit_value":"2","ingredient_unit":"kg","ingredients_type":"1","prime_cost":900,"prime_cost_netto":810,"hidden":"0","future":true});
    let row = parse_storage_leftover(&v).unwrap();
    assert!(matches!(row, StorageLeftover::Global(_)));
    let base = row.base();
    assert_eq!(base.ingredient_id, 11);
    assert_eq!(base.prime_cost, Some(RawNumber::Integer(900)));
    assert_eq!(base.ingredient_left, Some(RawNumber::Raw(json!("10.5"))));
    assert_eq!(base.extra.get("future"), Some(&json!(true)));
}

#[test]
fn parses_leftovers_per_storage_shape_with_string_prices() {
    let v = json!({"ingredient_id":11,"ingredient_name":"Flour","ingredient_left":20,"ingredient_unit":"kg","ingredients_type":1,"prime_cost":"900","prime_cost_netto":"810","storage_ingredient_left":"10.5","storage_ingredient_sum":9000,"storage_ingredient_sum_netto":"8100","hidden":0});
    let row = parse_storage_leftover(&v).unwrap();
    match row {
        StorageLeftover::PerStorage {
            base,
            storage_ingredient_left,
            storage_ingredient_sum_netto,
        } => {
            assert_eq!(base.prime_cost, Some(RawNumber::Integer(900)));
            assert_eq!(storage_ingredient_left, Some(RawNumber::Raw(json!("10.5"))));
            assert_eq!(storage_ingredient_sum_netto, Some(RawNumber::Integer(8100)));
        }
        StorageLeftover::Global(_) => panic!("expected per-storage shape"),
    }
    // Either discriminating field alone selects the per-storage shape.
    let only_left =
        parse_storage_leftover(&json!({"ingredient_id":1,"storage_ingredient_left":3})).unwrap();
    assert!(matches!(only_left, StorageLeftover::PerStorage { .. }));
    let only_netto =
        parse_storage_leftover(&json!({"ingredient_id":1,"storage_ingredient_sum_netto":4}))
            .unwrap();
    assert!(matches!(only_netto, StorageLeftover::PerStorage { .. }));
}

#[test]
fn parse_storage_leftover_rejects_bad_shapes() {
    assert!(parse_storage_leftover(&json!({"ingredient_name":"x"})).is_err());
    assert!(parse_storage_leftover(&json!("x")).is_err());
    assert!(parse_storage_leftover(&json!({"ingredient_id":1,"hidden":"abc"})).is_err());
}

#[test]
fn leftovers_query_preserves_wire_names_and_zero_flag() {
    assert!(GetStorageLeftoversParams::default()
        .query_pairs()
        .is_empty());
    assert_eq!(
        GetStorageLeftoversParams {
            storage_id: Some(4),
            type_: Some(4),
            category_id: Some(2),
            zero_leftovers: Some(true)
        }
        .query_pairs(),
        vec![
            ("storage_id".into(), "4".into()),
            ("type".into(), "4".into()),
            ("category_id".into(), "2".into()),
            ("zero_leftovers".into(), "true".into())
        ]
    );
    assert!(GetStorageLeftoversParams {
        zero_leftovers: Some(false),
        ..Default::default()
    }
    .query_pairs()
    .is_empty());
}

#[test]
fn parses_report_movement_keeping_float_costs_raw() {
    let v = json!({"ingredient_id":"11","ingredient_name":"Flour","cost_start":0.9,"cost_end":"1.10","start":10,"income":"2.5","write_offs":1,"end":11.5,"future":true});
    let row = parse_report_movement(&v).unwrap();
    assert_eq!(row.ingredient_id, 11);
    assert_eq!(row.cost_start, Some(RawNumber::Raw(json!(0.9))));
    assert_eq!(row.cost_end, Some(RawNumber::Raw(json!("1.10"))));
    assert_eq!(row.start, Some(RawNumber::Integer(10)));
    assert_eq!(row.write_offs, Some(RawNumber::Integer(1)));
    assert_eq!(row.extra.get("future"), Some(&json!(true)));
}

#[test]
fn raw_number_preserves_fractional_precision_without_float_coercion() {
    // Parsed from a wire body, fractional values must round-trip
    // byte-exactly (arbitrary_precision), never via f64.
    let v: Value = serde_json::from_str(
        r#"{"ingredient_id":1,"income":"0.5","cost_start":1.25,"cost_end":0.12345678901234567890}"#,
    )
    .unwrap();
    let row = parse_report_movement(&v).unwrap();
    assert_eq!(row.income, Some(RawNumber::Raw(json!("0.5"))));
    assert_eq!(row.cost_start, Some(RawNumber::Raw(json!(1.25))));
    let RawNumber::Raw(inner) = row.cost_end.unwrap() else {
        panic!("expected Raw for high-precision decimal");
    };
    assert_eq!(
        serde_json::to_string(&inner).unwrap(),
        "0.12345678901234567890"
    );
}

#[test]
fn parse_report_movement_rejects_bad_shapes() {
    assert!(parse_report_movement(&json!({"ingredient_name":"x"})).is_err());
    assert!(parse_report_movement(&json!([1])).is_err());
    // Non-number-like values in a numeric field are typed errors, never
    // silently kept as Raw(Value).
    assert!(matches!(
        parse_report_movement(&json!({"ingredient_id":1,"income":{"odd":true}})),
        Err(PosterError::InvalidResponse { .. })
    ));
    assert!(matches!(
        parse_report_movement(&json!({"ingredient_id":1,"income":true})),
        Err(PosterError::InvalidResponse { .. })
    ));
    assert!(matches!(
        parse_report_movement(&json!({"ingredient_id":1,"income":"soon"})),
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[test]
fn report_movement_query_uses_camel_case_dates() {
    assert!(GetReportMovementParams::default().query_pairs().is_empty());
    assert_eq!(
        GetReportMovementParams {
            date_from: Some("20261201".into()),
            date_to: Some("20261224".into()),
            storage_id: Some(4),
            type_: Some(1)
        }
        .query_pairs(),
        vec![
            ("dateFrom".into(), "20261201".into()),
            ("dateTo".into(), "20261224".into()),
            ("storage_id".into(), "4".into()),
            ("type".into(), "1".into())
        ]
    );
}

#[test]
fn get_butcheries_query_uses_rest_camel_case() {
    assert!(GetButcheriesParams::default().query_pairs().is_empty());
    assert_eq!(
        GetButcheriesParams {
            page: Some(2),
            per_page: Some(10),
            date_from: Some("2026-12-01".into()),
            date_to: Some("2026-12-24".into()),
        }
        .query_pairs(),
        vec![
            ("page".into(), "2".into()),
            ("perPage".into(), "10".into()),
            ("dateFrom".into(), "2026-12-01".into()),
            ("dateTo".into(), "2026-12-24".into()),
        ]
    );
}

#[test]
fn manufacture_write_off_debug_redacts_extra() {
    let row = parse_manufactures_write_offs(
        &json!({"count": 1, "page": {"per_page": 10, "SECRET-PAGE-KEY": "x"}, "data": [{"manufacture_id": 3, "storage_id": 4, "date": "2026-12-24", "SECRET-ENTRY-KEY": "y", "products": [{"product_id": 9, "write_offs": [{"ingredient_id": 11, "weight": 1, "SECRET-WRITEOFF-KEY": "z"}], "SECRET-PRODUCT-KEY": "w"}]}], "SECRET-TOP-KEY": "v"}),
    )
    .unwrap();
    let shown = format!("{row:?}");
    for leaked in [
        "SECRET-PAGE-KEY",
        "SECRET-ENTRY-KEY",
        "SECRET-WRITEOFF-KEY",
        "SECRET-PRODUCT-KEY",
        "SECRET-TOP-KEY",
    ] {
        assert!(!shown.contains(leaked), "{shown}");
    }
    assert!(shown.contains("count: Some(1)"), "{shown}");
    assert!(shown.contains("data_len: 1"), "{shown}");
    assert!(shown.contains("extra_len: 1"), "{shown}");
}
