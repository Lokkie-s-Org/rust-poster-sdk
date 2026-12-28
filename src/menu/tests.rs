use super::*;
use serde_json::json;

#[test]
fn parses_string_typed_live_fields() {
    let v = json!({"category_id":"5","category_name":"Coffee","category_hidden":"0","parent_category":"0","fiscal":"1","sort_order":"3","category_tag":null,"category_photo_origin":"x.jpg","visible":[{"a":1}]});
    let c = parse_category(&v).unwrap();
    assert_eq!(c.category_id, 5);
    assert_eq!(c.category_hidden, Some(0));
    assert_eq!(c.fiscal, Some(1));
    assert_eq!(c.category_tag, None);
    assert_eq!(
        c.extra.get("category_photo_origin").unwrap(),
        &json!("x.jpg")
    );
    assert!(c.extra.contains_key("visible"));
}

#[test]
fn parses_numeric_fields() {
    let c = parse_category(&json!({"category_id":7,"category_name":"Tea","level":2})).unwrap();
    assert_eq!(c.category_id, 7);
    assert_eq!(c.level, Some(2));
}

#[test]
fn missing_required_fields_is_invalid_response() {
    assert!(parse_category(&json!({"category_name":"X"})).is_err());
    assert!(parse_category(&json!({"category_id":1})).is_err());
    assert!(parse_category(&json!([1])).is_err());
}

#[test]
fn query_pairs_preserve_omitted_vs_set() {
    assert!(GetCategoriesParams::default().query_pairs().is_empty());
    assert_eq!(
        GetCategoriesParams {
            fiscal: Some(0),
            id_1c: None
        }
        .query_pairs(),
        vec![("fiscal".into(), "0".into())]
    );
    assert!(GetCategoriesParams {
        fiscal: None,
        id_1c: Some(false)
    }
    .query_pairs()
    .is_empty());
    assert_eq!(
        GetCategoriesParams {
            fiscal: None,
            id_1c: Some(true)
        }
        .query_pairs(),
        vec![("id_1c".into(), "true".into())]
    );
}

#[test]
fn out_of_range_integers_fail_instead_of_saturating() {
    // 2^63 as a JSON number and an over-long integer string must not clamp.
    assert!(
        parse_category(&json!({"category_id": 9223372036854775808u64, "category_name": "X"}))
            .is_err()
    );
    assert!(parse_category(
        &json!({"category_id": "9999999999999999999999", "category_name": "X"})
    )
    .is_err());
    assert_eq!(
        parse_category(&json!({"category_id": 9223372036854775807i64, "category_name": "X"}))
            .unwrap()
            .category_id,
        i64::MAX
    );
}

#[test]
fn present_but_unparseable_optional_int_fails() {
    assert!(
        parse_category(&json!({"category_id": 1, "category_name": "X", "fiscal": "abc"})).is_err()
    );
    assert!(parse_category(
        &json!({"category_id": 1, "category_name": "X", "tax_id": 9223372036854775808u64})
    )
    .is_err());
    let ok =
        parse_category(&json!({"category_id": 1, "category_name": "X", "fiscal": null})).unwrap();
    assert_eq!(ok.fiscal, None);
}

#[test]
fn debug_does_not_print_unknown_field_keys_or_values() {
    let cat =
        parse_category(&json!({"category_id": 1, "category_name": "X", "leaked": "SECRET-VALUE"}))
            .unwrap();
    let shown = format!("{cat:?}");
    assert!(!shown.contains("SECRET-VALUE"), "{shown}");
    assert!(!shown.contains("leaked"), "{shown}");
    assert!(shown.contains("extra_len: 1"), "{shown}");
    assert!(shown.contains("category_id: 1"), "{shown}");
}

#[test]
fn debug_redacts_string_field_values() {
    let cat = parse_category(&json!({"category_id": 1, "category_name": "SECRET-NAME", "category_photo": "https://cdn.example/p?token=TOKEN-XYZ"})).unwrap();
    let shown = format!("{cat:?}");
    assert!(
        !shown.contains("TOKEN-XYZ")
            && !shown.contains("SECRET-NAME")
            && !shown.contains("cdn.example"),
        "{shown}"
    );
}

#[test]
fn get_category_query_pairs_use_1c_wire_name() {
    assert!(GetCategoryParams::default().query_pairs().is_empty());
    assert_eq!(
        GetCategoryParams {
            category_id: Some(5),
            one_c: Some(true)
        }
        .query_pairs(),
        vec![
            ("category_id".into(), "5".into()),
            ("1c".into(), "true".into())
        ]
    );
    assert_eq!(
        GetCategoryParams {
            category_id: Some(5),
            one_c: Some(false)
        }
        .query_pairs(),
        vec![("category_id".into(), "5".into())]
    );
}

#[test]
fn create_body_omits_unset_fields_and_keeps_numbers_numeric() {
    assert_eq!(CreateCategoryParams::default().json_body(), json!({}));
    let body = CreateCategoryParams {
        category_name: Some("Coffee".into()),
        parent_category: Some(0),
        category_color: Some("yellow".into()),
        category_hidden: Some(1),
        tax_id: Some(0),
    }
    .json_body();
    assert_eq!(
        body,
        json!({"category_name":"Coffee","parent_category":0,"category_color":"yellow","category_hidden":1,"tax_id":0})
    );
}

#[test]
fn update_body_omits_unset_fields() {
    assert_eq!(
        UpdateCategoryParams {
            category_id: Some(5),
            ..Default::default()
        }
        .json_body(),
        json!({"category_id":5})
    );
    let body = UpdateCategoryParams {
        category_id: Some(5),
        category_name: Some("Tea".into()),
        parent_category: None,
        category_color: Some("red".into()),
        category_hidden: Some(0),
        tax_id: Some(2),
    }
    .json_body();
    assert_eq!(
        body,
        json!({"category_id":5,"category_name":"Tea","category_color":"red","category_hidden":0,"tax_id":2})
    );
}

#[test]
fn remove_and_recover_bodies_use_category_id() {
    assert_eq!(
        RemoveCategoryParams { category_id: 7 }.json_body(),
        json!({"category_id":7})
    );
    let recover = RecoverCategoryParams {
        category_id: 7,
        parent_category_id: None,
    }
    .json_body();
    assert_eq!(recover, json!({"category_id":7}));
    assert!(!recover.as_object().unwrap().contains_key("category"));
    assert_eq!(
        RecoverCategoryParams {
            category_id: 7,
            parent_category_id: Some(0)
        }
        .json_body(),
        json!({"category_id":7,"parent_category_id":0})
    );
}

#[test]
fn response_id_tolerates_string_and_rejects_wrong_shape() {
    assert_eq!(
        parse_response_id(&json!({"response":42}), "menu.createCategory").unwrap(),
        42
    );
    assert_eq!(
        parse_response_id(&json!({"response":"42"}), "menu.createCategory").unwrap(),
        42
    );
    assert!(
        parse_response_id(&json!({"response":true}), "menu.createCategory")
            .unwrap_err()
            .is_outcome_unknown()
    );
    assert!(parse_response_id(&json!({}), "menu.createCategory")
        .unwrap_err()
        .is_outcome_unknown());
}

#[test]
fn response_bool_requires_json_boolean() {
    assert!(parse_response_bool(&json!({"response":true}), "menu.removeCategory").unwrap());
    assert!(!parse_response_bool(&json!({"response":false}), "menu.removeCategory").unwrap());
    assert!(
        parse_response_bool(&json!({"response":"true"}), "menu.removeCategory")
            .unwrap_err()
            .is_outcome_unknown()
    );
    assert!(
        parse_response_bool(&json!({"response":1}), "menu.removeCategory")
            .unwrap_err()
            .is_outcome_unknown()
    );
}

#[test]
fn parse_product_tolerates_string_fields_master_id_and_price_objects() {
    let v = json!({
        "product_id": "6", "product_name": "PROBE", "barcode": "4820",
        "category_name": "Cat", "unit": "p", "cost": "100", "cost_netto": "90",
        "fiscal": "1", "menu_category_id": "0", "workshop": "1", "nodiscount": "1",
        "photo": "", "product_code": "SKU-1", "sort_order": "3", "tax_id": "1",
        "product_tax_id": "0", "type": "3", "weight_flag": "0", "color": "white",
        "hidden": "0", "ingredient_id": "23", "master_id": "6", "out": 0,
        "price": {"1": "55500"}, "profit": {"1": 55400, "2": "100"},
        "spots": [{"spot_id": "1", "price": "55500", "visible": "1"}],
        "unknown_future": [1, 2]
    });
    let p = parse_product(&v).unwrap();
    assert_eq!(p.product_id, 6);
    assert_eq!(p.cost, Some(100));
    assert_eq!(p.master_id, Some(6));
    assert_eq!(p.out, Some(0));
    assert_eq!(
        p.price,
        Some(PerSpotValue::BySpot(
            [("1".to_string(), 55500)].into_iter().collect()
        ))
    );
    assert_eq!(
        p.profit,
        Some(PerSpotValue::BySpot(
            [("1".to_string(), 55400), ("2".to_string(), 100)]
                .into_iter()
                .collect()
        ))
    );
    assert_eq!(p.spots.as_ref().unwrap().len(), 1);
    assert_eq!(p.extra.get("unknown_future"), Some(&json!([1, 2])));
    assert!(!format!("{p:?}").contains("PROBE"));
}

#[test]
fn parse_product_scalar_and_non_integer_price_keep_raw_or_scalar() {
    let p = parse_product(&json!({"product_id": 1, "product_name": "X", "price": 3000})).unwrap();
    assert_eq!(p.price, Some(PerSpotValue::Scalar(3000)));
    let p = parse_product(&json!({"product_id": 1, "product_name": "X", "price": {"1": 55.5}}))
        .unwrap();
    assert_eq!(p.price, Some(PerSpotValue::Raw(json!({"1": 55.5}))));
}

#[test]
fn parse_product_rejects_missing_required_and_bad_money() {
    assert!(parse_product(&json!({"product_name": "X"})).is_err());
    assert!(parse_product(&json!({"product_id": 1})).is_err());
    assert!(parse_product(&json!({"product_id": 1, "product_name": "X", "cost": "abc"})).is_err());
    assert!(parse_product(&json!({"product_id": 1, "product_name": "X", "spots": {}})).is_err());
}

#[test]
fn product_query_pairs_omit_unset() {
    assert!(GetProductsParams::default().query_pairs().is_empty());
    assert_eq!(
        GetProductsParams {
            category_id: Some(15),
            type_filter: Some("products".into())
        }
        .query_pairs(),
        vec![
            ("category_id".into(), "15".into()),
            ("type".into(), "products".into())
        ]
    );
    assert_eq!(
        GetProductParams {
            product_id: Some(6)
        }
        .query_pairs(),
        vec![("product_id".into(), "6".into())]
    );
    assert!(GetProductParams::default().query_pairs().is_empty());
}

#[test]
fn create_and_update_product_bodies_use_wire_names() {
    let body = CreateProductParams {
        product_name: Some("PROBE".into()),
        menu_category_id: Some(0),
        workshop: Some(1),
        weight_flag: Some(0),
        color: Some("white".into()),
        different_spots_prices: Some(0),
        modifications: Some(1),
        modificator_name: Some("size [0]".into()),
        cost: Some(100),
        price: Some(PerSpotValue::scalar(100)),
        visible: Some(PerSpotValue::scalar(1)),
        ..Default::default()
    }
    .json_body();
    assert_eq!(
        body,
        json!({"product_name":"PROBE","menu_category_id":0,"workshop":1,"weight_flag":0,"color":"white","different_spots_prices":0,"modifications":1,"modificator_name":"size [0]","cost":100,"price":100,"visible":1})
    );
    let body = UpdateProductParams {
        id: Some(6),
        product_name: Some("PROBE-UPD".into()),
        workshop: Some(1),
        price: Some(PerSpotValue::by_spot(
            [("1".to_string(), 3100), ("2".to_string(), 3200)]
                .into_iter()
                .collect(),
        )),
        modifications: Some(1),
        modificator_id: Some(0),
        modificator_name: Some("size [0]".into()),
        visible: Some(PerSpotValue::scalar(1)),
        ..Default::default()
    }
    .json_body();
    assert_eq!(
        body,
        json!({"id":6,"product_name":"PROBE-UPD","workshop":1,"modifications":1,"modificator_id":0,"modificator_name":"size [0]","price":{"1":3100,"2":3200},"visible":1})
    );
    assert!(!body.as_object().unwrap().contains_key("product_id"));
}

#[test]
fn recover_product_and_dish_bodies_use_menu_category_id() {
    let p = RecoverProductParams {
        product_id: 6,
        menu_category_id: 0,
        workshop: Some(1),
        tax_id: Some(0),
    }
    .json_body();
    assert_eq!(
        p,
        json!({"product_id":6,"menu_category_id":0,"workshop":1,"tax_id":0})
    );
    assert!(!p.as_object().unwrap().contains_key("menu_category"));
    let d = RecoverDishParams {
        product_id: 8,
        menu_category_id: 0,
        workshop: None,
        tax_id: None,
    }
    .json_body();
    assert_eq!(d, json!({"product_id":8,"menu_category_id":0}));
}

#[test]
fn dish_bodies_serialize_ingredient_and_raw_modificationgroup() {
    let ingredient = DishIngredient {
        id: Some(23),
        type_: Some(1),
        brutto: Some(1),
        netto: Some(1),
        lock: Some(1),
        clear: Some(0),
        cook: Some(0),
        fry: Some(0),
        stew: Some(0),
        bake: Some(0),
        ..Default::default()
    };
    let body = CreateDishParams {
        product_name: Some("PROBE-DISH".into()),
        menu_category_id: Some(0),
        workshop: Some(1),
        weight_flag: Some(0),
        product_color: Some("white".into()),
        nodiscount: Some(1),
        price: Some(PerSpotValue::scalar(100)),
        visible: Some(PerSpotValue::scalar(1)),
        ingredient: Some(vec![ingredient]),
        modificationgroup: Some(vec![json!({"type": 1, "minNum": 1, "name": "G"})]),
        ..Default::default()
    }
    .json_body();
    assert_eq!(body["workshop"], json!(1));
    assert!(!body.as_object().unwrap().contains_key("workshop_id"));
    assert_eq!(body["ingredient"][0]["id"], json!(23));
    assert_eq!(body["modificationgroup"][0]["name"], json!("G"));
    let body = UpdateDishParams {
        dish_id: Some(8),
        price: Some(PerSpotValue::by_spot(
            [("1".to_string(), 55)].into_iter().collect(),
        )),
        ..Default::default()
    }
    .json_body();
    assert_eq!(body, json!({"dish_id":8,"price":{"1":55}}));
    assert_eq!(
        RemoveProductParams { product_id: 6 }.json_body(),
        json!({"product_id":6})
    );
    assert_eq!(
        RemoveDishParams { dish_id: 8 }.json_body(),
        json!({"dish_id":8})
    );
}

#[test]
fn parse_prepack_tolerates_string_and_number_fields() {
    let v = json!({
        "product_id": "4", "ingredient_id": "0", "product_name": "Dough",
        "cost": "6443", "cost_netto": 6437, "out": 1490, "unit": "kg",
        "product_production_description": "", "id_1c": "9",
        "ingredients": [{"structure_id": "1", "ingredient_id": "23", "structure_type": "1"}],
        "future_field": true
    });
    let p = parse_prepack(&v).unwrap();
    assert_eq!(p.product_id, 4);
    assert_eq!(p.ingredient_id, Some(0));
    assert_eq!(p.cost, Some(6443));
    assert_eq!(p.cost_netto, Some(6437));
    assert_eq!(p.out, Some(1490));
    assert_eq!(p.unit.as_deref(), Some("kg"));
    assert_eq!(p.ingredients.as_ref().unwrap().len(), 1);
    assert_eq!(p.extra.get("future_field"), Some(&json!(true)));
    let v2 = json!({"product_id": 4, "product_name": "Dough", "cost": "6443", "out": "1490"});
    assert_eq!(parse_prepack(&v2).unwrap().out, Some(1490));
}

#[test]
fn parse_prepack_rejects_missing_required_bad_money_and_non_array_ingredients() {
    assert!(parse_prepack(&json!({"product_name": "X"})).is_err());
    assert!(parse_prepack(&json!({"product_id": 1})).is_err());
    assert!(parse_prepack(&json!([1])).is_err());
    assert!(parse_prepack(&json!({"product_id": 1, "product_name": "X", "cost": "abc"})).is_err());
    assert!(parse_prepack(&json!({"product_id": 1, "product_name": "X", "cost": 1.5})).is_err());
    assert!(
        parse_prepack(&json!({"product_id": 1, "product_name": "X", "ingredients": {}})).is_err()
    );
    assert!(parse_prepack(&json!({"product_id": true, "product_name": "X"})).is_err());
}

#[test]
fn prepack_debug_redacts_names_and_unknown_fields() {
    let p = parse_prepack(&json!({"product_id": 1, "product_name": "SECRET-NAME", "unit": "kg", "leaked": "SECRET-VALUE"})).unwrap();
    let shown = format!("{p:?}");
    assert!(
        !shown.contains("SECRET-NAME") && !shown.contains("SECRET-VALUE"),
        "{shown}"
    );
    assert!(!shown.contains("leaked"), "{shown}");
    assert!(shown.contains("extra_len: 1"), "{shown}");
}

#[test]
fn prepack_query_pairs_use_1c_wire_name() {
    assert!(GetPrepacksParams::default().query_pairs().is_empty());
    assert_eq!(
        GetPrepacksParams { one_c: Some(true) }.query_pairs(),
        vec![("1c".into(), "true".into())]
    );
    assert!(GetPrepacksParams { one_c: Some(false) }
        .query_pairs()
        .is_empty());
    assert_eq!(
        GetPrepackParams {
            product_id: Some(7),
            one_c: Some(true)
        }
        .query_pairs(),
        vec![
            ("product_id".into(), "7".into()),
            ("1c".into(), "true".into())
        ]
    );
    assert_eq!(
        GetPrepackParams {
            product_id: Some(7),
            one_c: None
        }
        .query_pairs(),
        vec![("product_id".into(), "7".into())]
    );
    assert!(GetPrepackParams::default().query_pairs().is_empty());
}

#[test]
fn prepack_bodies_use_singular_ingredient_and_prepack_id() {
    fn elem(id: i64, brutto: i64, netto: i64) -> PrepackIngredient {
        PrepackIngredient {
            id: Some(id),
            type_: Some(1),
            brutto: Some(brutto),
            netto: Some(netto),
            lock: Some(0),
            clear: Some(0),
            cook: Some(0),
            fry: Some(0),
            stew: Some(0),
            bake: Some(0),
        }
    }
    let body = CreatePrepackParams {
        product_name: Some("PROBE".into()),
        ingredient: Some(vec![elem(23, 1, 1)]),
        product_production_description: Some("mix".into()),
    }
    .json_body();
    assert_eq!(
        body,
        json!({"product_name":"PROBE","ingredient":[{"id":23,"type":1,"brutto":1,"netto":1,"lock":0,"clear":0,"cook":0,"fry":0,"stew":0,"bake":0}],"product_production_description":"mix"})
    );
    assert!(!body.as_object().unwrap().contains_key("ingredients"));
    assert_eq!(CreatePrepackParams::default().json_body(), json!({}));
    let body = UpdatePrepackParams {
        prepack_id: Some(7),
        product_name: Some("PROBE-UPD".into()),
        product_production_description: None,
        ingredient: Some(vec![elem(23, 2, 2)]),
    }
    .json_body();
    assert_eq!(body["prepack_id"], json!(7));
    assert!(!body.as_object().unwrap().contains_key("product_id"));
    assert_eq!(
        RemovePrepackParams { prepack_id: 7 }.json_body(),
        json!({"prepack_id":7})
    );
}

#[test]
fn parse_ingredient_tolerates_string_and_number_fields() {
    let v = json!({
        "ingredient_id": "12", "ingredient_name": "Sugar", "ingredient_barcode": "4601",
        "category_id": 2, "ingredient_left": "10", "limit_value": 5,
        "time_notif": "1700000000", "ingredient_unit": "kg", "ingredient_weight": "100",
        "ingredients_losses_clear": "1", "ingredients_losses_cook": 2,
        "ingredients_losses_fry": 3, "ingredients_losses_stew": 4,
        "ingredients_losses_bake": 5, "ingredients_type": "1",
        "partial_write_off": 0, "prime_cost": "100", "prime_cost_netto": 90,
        "future_field": true
    });
    let ing = parse_ingredient(&v).unwrap();
    assert_eq!(ing.ingredient_id, 12);
    assert_eq!(ing.category_id, Some(2));
    assert_eq!(ing.ingredient_left, Some(10));
    assert_eq!(ing.ingredient_weight, Some(100));
    assert_eq!(ing.prime_cost, Some(100));
    assert_eq!(ing.extra.get("future_field"), Some(&json!(true)));
    // Without 1c=true the live response omits these; absence is not an error.
    assert_eq!(ing.id_1c, None);
    assert_eq!(ing.delete, None);
    assert_eq!(ing.hidden, None);
    let v2 = json!({
        "ingredient_id": 12, "ingredient_name": "Sugar",
        "id_1c": "GUID-1", "delete": "0", "hidden": 1
    });
    let ing2 = parse_ingredient(&v2).unwrap();
    assert_eq!(ing2.id_1c.as_deref(), Some("GUID-1"));
    assert_eq!(ing2.delete, Some(0));
    assert_eq!(ing2.hidden, Some(1));
}

#[test]
fn parse_ingredient_rejects_missing_required_bad_int_and_float_cost() {
    assert!(parse_ingredient(&json!({"ingredient_name": "X"})).is_err());
    assert!(parse_ingredient(&json!({"ingredient_id": 1})).is_err());
    assert!(parse_ingredient(&json!([1])).is_err());
    assert!(parse_ingredient(
        &json!({"ingredient_id": 1, "ingredient_name": "X", "category_id": "abc"})
    )
    .is_err());
    assert!(parse_ingredient(
        &json!({"ingredient_id": 1, "ingredient_name": "X", "prime_cost": 1.5})
    )
    .is_err());
    assert!(parse_ingredient(&json!({"ingredient_id": true, "ingredient_name": "X"})).is_err());
}

#[test]
fn ingredient_debug_redacts_names_and_unknown_fields() {
    let ing = parse_ingredient(&json!({"ingredient_id": 1, "ingredient_name": "SECRET-NAME", "ingredient_unit": "kg", "leaked": "SECRET-VALUE"})).unwrap();
    let shown = format!("{ing:?}");
    assert!(
        !shown.contains("SECRET-NAME") && !shown.contains("SECRET-VALUE"),
        "{shown}"
    );
    assert!(!shown.contains("leaked"), "{shown}");
    assert!(shown.contains("extra_len: 1"), "{shown}");
}

#[test]
fn ingredient_query_pairs_use_distinct_wire_names() {
    assert!(GetIngredientsParams::default().query_pairs().is_empty());
    assert_eq!(
        GetIngredientsParams { id_1c: Some(true) }.query_pairs(),
        vec![("id_1c".into(), "true".into())]
    );
    assert!(GetIngredientsParams { id_1c: Some(false) }
        .query_pairs()
        .is_empty());
    assert_eq!(
        GetIngredientParams {
            ingredient_id: Some(12),
            one_c: Some(true)
        }
        .query_pairs(),
        vec![
            ("ingredient_id".into(), "12".into()),
            ("1c".into(), "true".into())
        ]
    );
    assert_eq!(
        GetIngredientParams {
            ingredient_id: Some(12),
            one_c: None
        }
        .query_pairs(),
        vec![("ingredient_id".into(), "12".into())]
    );
    assert!(GetIngredientParams::default().query_pairs().is_empty());
}

#[test]
fn ingredient_bodies_single_object_vs_batch_array() {
    let single = CreateIngredientParams {
        ingredient_name: Some("Sugar".into()),
        category_id: Some(2),
        type_: Some("kg".into()),
        weight_ingredient: Some(100),
        loss_clear: Some(1),
        ..Default::default()
    };
    assert_eq!(
        single.json_body(),
        json!({"ingredient_name":"Sugar","category_id":2,"type":"kg","weight_ingredient":100,"loss_clear":1})
    );
    assert_eq!(CreateIngredientParams::default().json_body(), json!({}));
    let batch = CreateIngredientsParams {
        ingredients: vec![
            single.clone(),
            CreateIngredientParams {
                ingredient_name: Some("Salt".into()),
                type_: Some("p".into()),
                ..Default::default()
            },
        ],
    };
    let body = batch.json_body();
    assert!(body.is_array());
    assert_eq!(body.as_array().unwrap().len(), 2);
    assert_eq!(body[1], json!({"ingredient_name":"Salt","type":"p"}));
    assert_eq!(CreateIngredientsParams::default().json_body(), json!([]));

    let upd = UpdateIngredientParams {
        id: Some(12),
        ingredient_name: Some("Sugar-UPD".into()),
        type_: Some("kg".into()),
        ..Default::default()
    };
    assert_eq!(
        upd.json_body(),
        json!({"id":12,"ingredient_name":"Sugar-UPD","type":"kg"})
    );
    let ubatch = UpdateIngredientsParams {
        ingredients: vec![upd],
    };
    assert_eq!(
        ubatch.json_body(),
        json!([{"id":12,"ingredient_name":"Sugar-UPD","type":"kg"}])
    );
    assert_eq!(
        RemoveIngredientParams { ingredient_id: 12 }.json_body(),
        json!({"ingredient_id":12})
    );
}

#[test]
fn parse_response_id_array_tolerates_strings_and_rejects_bad_shapes() {
    assert_eq!(
        parse_response_id_array(&json!({"response":[20, "21"]}), "menu.createIngredients").unwrap(),
        vec![20, 21]
    );
    assert_eq!(
        parse_response_id_array(&json!({"response":[]}), "menu.createIngredients").unwrap(),
        Vec::<i64>::new()
    );
    for bad in [
        json!({"response":20}),
        json!({"response":[20, "abc"]}),
        json!({"response":[1.5]}),
        json!({"response":"abc"}),
        json!({"response":null}),
        json!({}),
    ] {
        assert!(
            matches!(
                parse_response_id_array(&bad, "menu.createIngredients"),
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{bad}"
        );
    }
}

#[test]
fn ingredient_category_query_pairs_use_wire_names() {
    assert!(GetCategoriesIngredientsParams::default()
        .query_pairs()
        .is_empty());
    assert_eq!(
        GetCategoriesIngredientsParams { one_c: Some(true) }.query_pairs(),
        vec![("1c".into(), "true".into())]
    );
    assert!(GetCategoriesIngredientsParams { one_c: Some(false) }
        .query_pairs()
        .is_empty());
    assert_eq!(
        GetCategoryIngredientsParams {
            category_id: Some(2),
            one_c: Some(true)
        }
        .query_pairs(),
        vec![
            ("category_id".into(), "2".into()),
            ("1c".into(), "true".into())
        ]
    );
    assert_eq!(
        GetCategoryIngredientsParams {
            category_id: Some(2),
            one_c: None
        }
        .query_pairs(),
        vec![("category_id".into(), "2".into())]
    );
}

#[test]
fn parses_ingredient_category_live_and_documented_name_fields() {
    let live = parse_ingredient_category(&json!({
        "category_id": "2", "name": "Vegetables", "future_field": 42
    }))
    .unwrap();
    assert_eq!(live.category_id, 2);
    assert_eq!(live.name, "Vegetables");
    assert_eq!(live.id_1c, None);
    assert_eq!(live.extra.get("future_field"), Some(&json!(42)));
    let documented = parse_ingredient_category(&json!({
        "category_id": 3, "category_name": "Fruits", "id_1c": "GUID-9"
    }))
    .unwrap();
    assert_eq!(documented.name, "Fruits");
    assert_eq!(documented.id_1c.as_deref(), Some("GUID-9"));
    assert!(!documented.extra.contains_key("category_name"));
    assert!(parse_ingredient_category(&json!({"name": "X"})).is_err());
    assert!(parse_ingredient_category(&json!({"category_id": 1})).is_err());
    assert!(parse_ingredient_category(&json!([1])).is_err());
}

#[test]
fn ingredient_category_bodies() {
    assert_eq!(
        CreateCategoryIngredientsParams {
            category_name: Some("Vegetables".into())
        }
        .json_body(),
        json!({"category_name": "Vegetables"})
    );
    assert_eq!(
        CreateCategoryIngredientsParams::default().json_body(),
        json!({})
    );
    assert_eq!(
        UpdateCategoryIngredientsParams {
            category_id: Some(2),
            category_name: Some("Fruits".into())
        }
        .json_body(),
        json!({"category_id": 2, "category_name": "Fruits"})
    );
    assert_eq!(
        RemoveCategoryIngredientsParams {
            category_id: 2,
            with_ingredients: Some(0)
        }
        .json_body(),
        json!({"category_id": 2, "with_ingredients": 0})
    );
    assert_eq!(
        RemoveCategoryIngredientsParams {
            category_id: 2,
            with_ingredients: None
        }
        .json_body(),
        json!({"category_id": 2})
    );
}

#[test]
fn parse_success_ack_requires_string_success() {
    assert!(parse_success_ack(
        &json!({"success": "removed"}),
        "menu.removeCategoryIngredients"
    )
    .unwrap());
    for bad in [
        json!({"success": null}),
        json!({"success": 1}),
        json!({"success": true}),
        json!({"success": []}),
        json!({"response": true}),
        json!({"success": false}),
        json!({"success": ""}),
        json!({"success": "error"}),
        json!({"response": {}}),
        json!({}),
    ] {
        assert!(
            matches!(
                parse_success_ack(&bad, "menu.removeCategoryIngredients"),
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{bad}"
        );
    }
}

#[test]
fn parses_workshop_string_typed_live_fields() {
    let w = parse_workshop(
        &json!({"workshop_id": "3", "workshop_name": "Grill", "delete": "0", "future_field": 42}),
    )
    .unwrap();
    assert_eq!(w.workshop_id, 3);
    assert_eq!(w.workshop_name, "Grill");
    assert_eq!(w.deleted, Some(0));
    assert_eq!(w.extra.get("future_field"), Some(&json!(42)));
}

#[test]
fn parses_workshop_numeric_fields_and_removed_flag() {
    let w =
        parse_workshop(&json!({"workshop_id": 4, "workshop_name": "Bar", "delete": 1})).unwrap();
    assert_eq!(w.workshop_id, 4);
    assert_eq!(w.deleted, Some(1));
    let no_flag = parse_workshop(&json!({"workshop_id": 4, "workshop_name": "Bar"})).unwrap();
    assert_eq!(no_flag.deleted, None);
}

#[test]
fn workshop_parse_rejects_missing_or_bad_fields() {
    assert!(parse_workshop(&json!({"workshop_name": "X"})).is_err());
    assert!(parse_workshop(&json!({"workshop_id": 1})).is_err());
    assert!(parse_workshop(&json!([1])).is_err());
    assert!(
        parse_workshop(&json!({"workshop_id": 1, "workshop_name": "X", "delete": "abc"})).is_err()
    );
}

#[test]
fn workshop_query_pairs() {
    assert!(GetWorkshopsParams.query_pairs().is_empty());
    assert!(GetWorkshopParams::default().query_pairs().is_empty());
    assert_eq!(
        GetWorkshopParams {
            workshop_id: Some(3)
        }
        .query_pairs(),
        vec![("workshop_id".to_string(), "3".to_string())]
    );
    assert_eq!(
        GetWorkshopParams {
            workshop_id: Some(0)
        }
        .query_pairs(),
        vec![("workshop_id".to_string(), "0".to_string())]
    );
}

#[test]
fn workshop_bodies() {
    assert_eq!(
        CreateWorkshopParams {
            workshop_name: Some("Grill".into())
        }
        .json_body(),
        json!({"workshop_name": "Grill"})
    );
    assert_eq!(CreateWorkshopParams::default().json_body(), json!({}));
    assert_eq!(
        UpdateWorkshopParams {
            workshop_id: Some(3),
            workshop_name: Some("Grill-UPD".into())
        }
        .json_body(),
        json!({"workshop_id": 3, "workshop_name": "Grill-UPD"})
    );
    assert_eq!(
        UpdateWorkshopParams {
            workshop_id: Some(3),
            workshop_name: None
        }
        .json_body(),
        json!({"workshop_id": 3})
    );
    let updated = UpdateWorkshopParams {
        workshop_id: Some(3),
        workshop_name: Some("X".into()),
    }
    .json_body();
    assert!(!updated.as_object().unwrap().contains_key("product_name"));
    assert_eq!(
        RemoveWorkshopParams { workshop_id: 3 }.json_body(),
        json!({"workshop_id": 3})
    );
}

#[test]
fn update_product_price_single_body_passes_integer_through_as_string() {
    // The server multiplies the supplied integer by 100; the wire value
    // must stay exactly as given (300, not 30000).
    let body = UpdateProductPriceParams {
        spot_id: Some(1),
        price: Some(300),
        product_id: Some(6),
        modificator_id: Some(0),
        ..Default::default()
    }
    .json_body();
    assert_eq!(
        body,
        json!({"spot_id": 1, "price": "300", "product_id": 6, "modificator_id": 0})
    );
}

#[test]
fn update_product_price_batch_and_modification_bodies() {
    let body = UpdateProductPriceParams {
        products: Some(vec![ProductPriceItem {
            id: Some(9),
            spot_id: Some(1),
            price: Some(555),
        }]),
        modifications: Some(vec![ProductPriceItem {
            id: Some(2),
            spot_id: Some(1),
            price: Some(700),
        }]),
        ..Default::default()
    }
    .json_body();
    assert_eq!(
        body,
        json!({"products": [{"id": 9, "spot_id": 1, "price": "555"}], "modifications": [{"id": 2, "spot_id": 1, "price": "700"}]})
    );
    assert_eq!(UpdateProductPriceParams::default().json_body(), json!({}));
    assert_eq!(
        ProductPriceItem {
            id: Some(9),
            spot_id: None,
            price: Some(555)
        }
        .json_body(),
        json!({"id": 9, "price": "555"})
    );
}

#[test]
fn parse_product_price_ack_requires_numeric_success_one() {
    assert!(parse_product_price_ack(&json!({"success": 1}), "menu.updateProductPrice").unwrap());
    for bad in [
        json!({"success": 0}),
        json!({"success": "1"}),
        json!({"success": true}),
        json!({"success": null}),
        json!({"success": []}),
        json!({"response": true}),
        json!({}),
    ] {
        assert!(
            matches!(
                parse_product_price_ack(&bad, "menu.updateProductPrice"),
                Err(PosterError::OutcomeUnknown { .. })
            ),
            "{bad}"
        );
    }
}

#[test]
fn workshop_debug_redacts_name() {
    let w = parse_workshop(
        &json!({"workshop_id": 1, "workshop_name": "SECRET-NAME", "leaked": "SECRET-VALUE"}),
    )
    .unwrap();
    let shown = format!("{w:?}");
    assert!(
        !shown.contains("SECRET-NAME") && !shown.contains("SECRET-VALUE"),
        "{shown}"
    );
    assert!(
        !shown.contains("leaked")
            && shown.contains("extra_len: 1")
            && shown.contains("workshop_id: 1"),
        "{shown}"
    );
}

#[test]
fn ingredient_category_name_falls_back_when_name_is_null_or_non_string() {
    let null_name = parse_ingredient_category(
        &json!({"category_id": 7, "name": null, "category_name": "Fallback"}),
    )
    .unwrap();
    assert_eq!(null_name.name, "Fallback");
    let bool_name = parse_ingredient_category(
        &json!({"category_id": 8, "name": true, "category_name": "AlsoFallback"}),
    )
    .unwrap();
    assert_eq!(bool_name.name, "AlsoFallback");
}

#[test]
fn debug_does_not_print_unknown_field_names() {
    let cat =
        parse_category(&json!({"category_id": 1, "category_name": "X", "SECRET-FIELD-NAME": "v"}))
            .unwrap();
    let shown = format!("{cat:?}");
    assert!(!shown.contains("SECRET-FIELD-NAME"), "{shown}");
    assert!(shown.contains("extra_len: 1"), "{shown}");
}
