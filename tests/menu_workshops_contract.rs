mod common;
use common::*;
use poster_api_sdk::{
    CreateWorkshopParams, GetWorkshopParams, GetWorkshopsParams, PosterError, ProductPriceItem,
    RemoveWorkshopParams, UpdateProductPriceParams, UpdateWorkshopParams,
};
use std::sync::Arc;

fn recorded_body(mock: &MockServer, index: usize) -> serde_json::Value {
    serde_json::from_slice(&mock.recorded()[index].body).expect("recorded JSON body")
}

fn assert_post_request(mock: &MockServer, index: usize, path: &str) {
    let recorded = &mock.recorded()[index];
    assert_eq!(recorded.method, "POST", "{path}");
    assert_eq!(recorded.path, path);
    for want in ["format=json", "token=FAKE-TOKEN"] {
        assert!(
            recorded.query.contains(want),
            "query {} missing {want}",
            recorded.query
        );
    }
}

const WORKSHOPS: &str = r#"{"response":[{"workshop_id":"1","workshop_name":"Kitchen","delete":"0"},{"workshop_id":2,"workshop_name":"Bar","delete":"1","future_field":42}]}"#;

#[tokio::test]
async fn get_workshops_returns_typed_items_without_params() {
    let mock = MockServer::start(Arc::new(move |_| {
        let body = WORKSHOPS.to_string();
        Box::pin(async move { Reply::ok(&body) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let items = client
        .menu_get_workshops(&GetWorkshopsParams)
        .await
        .unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].workshop_id, 1);
    assert_eq!(items[0].workshop_name, "Kitchen");
    assert_eq!(items[0].deleted, Some(0));
    assert_eq!(items[1].workshop_id, 2);
    assert_eq!(items[1].deleted, Some(1));
    assert_eq!(
        items[1].extra.get("future_field"),
        Some(&serde_json::json!(42))
    );
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("GET", "/api/menu.getWorkshops")
    );
    for want in ["format=json", "token=FAKE-TOKEN"] {
        assert!(
            recorded[0].query.contains(want),
            "query {} missing {want}",
            recorded[0].query
        );
    }
    assert_eq!(recorded.len(), 1);
}

#[tokio::test]
async fn get_workshops_wrong_shape_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client.menu_get_workshops(&GetWorkshopsParams).await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_workshop_returns_single_and_query_encoding() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move {
            Reply::ok("{\"response\":{\"workshop_id\":\"3\",\"workshop_name\":\"Grill\",\"delete\":\"0\"}}")
        })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let found = client
        .menu_get_workshop(&GetWorkshopParams {
            workshop_id: Some(3),
        })
        .await
        .unwrap();
    assert_eq!(found.workshop_id, 3);
    assert_eq!(found.workshop_name, "Grill");
    assert_eq!(found.deleted, Some(0));
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("GET", "/api/menu.getWorkshop")
    );
    for want in ["workshop_id=3", "format=json", "token=FAKE-TOKEN"] {
        assert!(
            recorded[0].query.contains(want),
            "query {} missing {want}",
            recorded[0].query
        );
    }
}

#[tokio::test]
async fn get_workshop_nonexistent_is_flat_error_32() {
    // Live shape: HTTP 200, flat {"error":32,"message":"workshop_id is undefined"}.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(
            async move { Reply::ok("{\"error\":32,\"message\":\"workshop_id is undefined\"}") },
        )
    }))
    .await;
    let client = test_client(&mock, 2000);
    let err = client
        .menu_get_workshop(&GetWorkshopParams {
            workshop_id: Some(999_999),
        })
        .await
        .unwrap_err();
    assert!(
        matches!(
            &err,
            PosterError::Http {
                status: 200,
                code: Some(32),
                ..
            }
        ),
        "{err:?}"
    );
    assert_eq!(mock.recorded().len(), 1);

    // response:false is not the live not-found shape and must not be
    // silently accepted as a missing record.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":false}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .menu_get_workshop(&GetWorkshopParams {
                workshop_id: Some(999_999),
            })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn create_workshop_posts_workshop_name_and_returns_id() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":3}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_create_workshop(&CreateWorkshopParams {
            workshop_name: Some("PROBE-HCA145".into()),
        })
        .await
        .unwrap();
    assert_eq!(id, 3);
    assert_post_request(&mock, 0, "/api/menu.createWorkshop");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"workshop_name": "PROBE-HCA145"})
    );

    // String-typed id ack is tolerated by the shared parser.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":\"3\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert_eq!(
        client
            .menu_create_workshop(&CreateWorkshopParams {
                workshop_name: Some("PROBE-HCA145".into()),
            })
            .await
            .unwrap(),
        3
    );
}

#[tokio::test]
async fn update_workshop_posts_workshop_name_not_product_name() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":3}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let id = client
        .menu_update_workshop(&UpdateWorkshopParams {
            workshop_id: Some(3),
            workshop_name: Some("PROBE-HCA145-UPD".into()),
        })
        .await
        .unwrap();
    assert_eq!(id, 3);
    assert_post_request(&mock, 0, "/api/menu.updateWorkshop");
    let body = recorded_body(&mock, 0);
    assert_eq!(
        body,
        serde_json::json!({"workshop_id": 3, "workshop_name": "PROBE-HCA145-UPD"})
    );
    assert!(!body.as_object().unwrap().contains_key("product_name"));
}

#[tokio::test]
async fn remove_workshop_posts_workshop_id_and_returns_boolean() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":true}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_remove_workshop(&RemoveWorkshopParams { workshop_id: 3 })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.removeWorkshop");
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"workshop_id": 3})
    );
}

#[tokio::test]
async fn update_product_price_single_form_pins_unscaled_wire_value() {
    // Live scale: input 300 is stored as 30000 server-side. The SDK must
    // send the caller-supplied integer unchanged, as "300", never 30000.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":1}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_update_product_price(&UpdateProductPriceParams {
            spot_id: Some(1),
            price: Some(300),
            product_id: Some(6),
            modificator_id: Some(0),
            ..Default::default()
        })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.updateProductPrice");
    let body = recorded_body(&mock, 0);
    assert_eq!(
        body,
        serde_json::json!({"spot_id": 1, "price": "300", "product_id": 6, "modificator_id": 0})
    );
    assert_ne!(body.get("price"), Some(&serde_json::json!("30000")));
    assert_ne!(body.get("price"), Some(&serde_json::json!(30000)));
}

#[tokio::test]
async fn update_product_price_no_price_bearing_entry_is_rejected_without_request() {
    // Poster answers {"success":1} even to a product_id-only no-op, so
    // these must never reach the wire.
    let cases: Vec<UpdateProductPriceParams> = vec![
        UpdateProductPriceParams {
            product_id: Some(999999),
            ..Default::default()
        },
        UpdateProductPriceParams {
            price: Some(100),
            ..Default::default()
        },
        UpdateProductPriceParams {
            products: Some(vec![ProductPriceItem {
                id: Some(9),
                spot_id: Some(1),
                price: None,
            }]),
            ..Default::default()
        },
        // Audit probes: price without the spot/product target the map
        // requires, and batch entries missing id or spot_id.
        UpdateProductPriceParams {
            product_id: Some(999999),
            price: Some(300),
            ..Default::default()
        },
        UpdateProductPriceParams {
            products: Some(vec![ProductPriceItem {
                id: None,
                spot_id: None,
                price: Some(300),
            }]),
            ..Default::default()
        },
        UpdateProductPriceParams {
            modifications: Some(vec![ProductPriceItem {
                id: Some(31),
                spot_id: None,
                price: Some(300),
            }]),
            ..Default::default()
        },
        // Other incomplete shapes implied by the map card.
        UpdateProductPriceParams {
            spot_id: Some(1),
            product_id: Some(6),
            ..Default::default()
        },
        UpdateProductPriceParams {
            products: Some(vec![ProductPriceItem {
                id: Some(9),
                spot_id: None,
                price: Some(555),
            }]),
            ..Default::default()
        },
        UpdateProductPriceParams {
            products: Some(vec![ProductPriceItem {
                id: None,
                spot_id: Some(1),
                price: Some(555),
            }]),
            ..Default::default()
        },
        UpdateProductPriceParams {
            modifications: Some(vec![ProductPriceItem {
                id: None,
                spot_id: Some(1),
                price: Some(700),
            }]),
            ..Default::default()
        },
        UpdateProductPriceParams {
            products: Some(vec![
                ProductPriceItem {
                    id: Some(9),
                    spot_id: Some(1),
                    price: Some(555),
                },
                ProductPriceItem {
                    id: Some(10),
                    spot_id: None,
                    price: Some(600),
                },
            ]),
            ..Default::default()
        },
        // Mixed: an incomplete price-bearing single form blocks even
        // when a complete batch entry is also present.
        UpdateProductPriceParams {
            price: Some(300),
            products: Some(vec![ProductPriceItem {
                id: Some(9),
                spot_id: Some(1),
                price: Some(555),
            }]),
            ..Default::default()
        },
        UpdateProductPriceParams {
            price: Some(300),
            product_id: Some(999999),
            modifications: Some(vec![ProductPriceItem {
                id: Some(31),
                spot_id: Some(1),
                price: Some(700),
            }]),
            ..Default::default()
        },
        UpdateProductPriceParams::default(),
    ];
    for params in cases {
        let mock = MockServer::start(Arc::new(|_| {
            Box::pin(async move { Reply::ok("{\"success\":1}") })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let err = client.menu_update_product_price(&params).await.unwrap_err();
        assert!(
            matches!(err, poster_api_sdk::PosterError::Blocked { .. }),
            "{err:?}"
        );
        assert_eq!(
            mock.recorded().len(),
            0,
            "no-op request must not be sent: {params:?}"
        );
    }
}

#[tokio::test]
async fn update_product_price_valid_update_returns_ok_true() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":1}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_update_product_price(&UpdateProductPriceParams {
            spot_id: Some(1),
            price: Some(300),
            product_id: Some(6),
            ..Default::default()
        })
        .await
        .unwrap());
    assert_eq!(mock.recorded().len(), 1);

    // Single form: spot_id + price alone is a complete target.
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":1}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_update_product_price(&UpdateProductPriceParams {
            spot_id: Some(1),
            price: Some(100),
            ..Default::default()
        })
        .await
        .unwrap());
    assert_eq!(mock.recorded().len(), 1);
}

#[tokio::test]
async fn update_product_price_batch_and_modifications_forms() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":1}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_update_product_price(&UpdateProductPriceParams {
            products: Some(vec![ProductPriceItem {
                id: Some(9),
                spot_id: Some(1),
                price: Some(555),
            }]),
            ..Default::default()
        })
        .await
        .unwrap());
    assert_post_request(&mock, 0, "/api/menu.updateProductPrice");
    let body = recorded_body(&mock, 0);
    assert_eq!(
        body,
        serde_json::json!({"products": [{"id": 9, "spot_id": 1, "price": "555"}]})
    );
    assert_ne!(
        body.pointer("/products/0/price"),
        Some(&serde_json::json!("55500"))
    );

    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"success\":1}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .menu_update_product_price(&UpdateProductPriceParams {
            modifications: Some(vec![ProductPriceItem {
                id: Some(2),
                spot_id: Some(1),
                price: Some(700),
            }]),
            ..Default::default()
        })
        .await
        .unwrap());
    assert_eq!(
        recorded_body(&mock, 0),
        serde_json::json!({"modifications": [{"id": 2, "spot_id": 1, "price": "700"}]})
    );
}

async fn call_mutation(
    client: &poster_api_sdk::Client,
    op: &str,
) -> Result<serde_json::Value, PosterError> {
    match op {
        "createWorkshop" => Ok(serde_json::json!(
            client
                .menu_create_workshop(&CreateWorkshopParams {
                    workshop_name: Some("X".into()),
                })
                .await?
        )),
        "updateWorkshop" => Ok(serde_json::json!(
            client
                .menu_update_workshop(&UpdateWorkshopParams {
                    workshop_id: Some(3),
                    workshop_name: Some("X-UPD".into()),
                })
                .await?
        )),
        "removeWorkshop" => Ok(serde_json::json!(
            client
                .menu_remove_workshop(&RemoveWorkshopParams { workshop_id: 3 })
                .await?
        )),
        "updateProductPrice" => Ok(serde_json::json!(
            client
                .menu_update_product_price(&UpdateProductPriceParams {
                    spot_id: Some(1),
                    price: Some(300),
                    product_id: Some(6),
                    modificator_id: Some(0),
                    ..Default::default()
                })
                .await?
        )),
        _ => panic!("unknown op {op}"),
    }
}

const ALL_MUTATIONS: [&str; 4] = [
    "createWorkshop",
    "updateWorkshop",
    "removeWorkshop",
    "updateProductPrice",
];

const ID_ACK_BAD: [&str; 5] = [
    "{\"response\":{}}",
    "{\"response\":[]}",
    "{\"response\":\"abc\"}",
    "{\"response\":\"true\"}",
    "{\"response\":null}",
];

#[tokio::test]
async fn workshop_mutations_malformed_ack_is_outcome_unknown_once() {
    for op in ["createWorkshop", "updateWorkshop", "removeWorkshop"] {
        for body in ID_ACK_BAD {
            let mock = MockServer::start(Arc::new(move |_| {
                let body = body.to_string();
                Box::pin(async move { Reply::ok(&body) })
            }))
            .await;
            let client = test_client(&mock, 2000);
            let e = call_mutation(&client, op).await.unwrap_err();
            assert!(e.is_outcome_unknown(), "{op} body {body}: {e:?}");
            assert_eq!(mock.recorded().len(), 1, "{op} body {body}");
        }
    }
}

#[tokio::test]
async fn update_product_price_malformed_ack_is_outcome_unknown_once() {
    for body in [
        "{\"success\":0}",
        "{\"success\":\"1\"}",
        "{\"success\":true}",
        "{\"success\":[]}",
        "{\"success\":null}",
        "{\"response\":true}",
        "{\"response\":{}}",
        "{}",
    ] {
        let mock = MockServer::start(Arc::new(move |_| {
            let body = body.to_string();
            Box::pin(async move { Reply::ok(&body) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, "updateProductPrice")
            .await
            .unwrap_err();
        assert!(e.is_outcome_unknown(), "body {body}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "body {body}");
    }
}

#[tokio::test]
async fn every_mutation_http200_flat_error_envelope_is_outcome_unknown() {
    for op in ALL_MUTATIONS {
        let mock = MockServer::start(Arc::new(|_| {
            Box::pin(
                async move { Reply::ok("{\"error\":34,\"message\":\"workshop_name is empty\"}") },
            )
        }))
        .await;
        let client = test_client(&mock, 2000);
        let e = call_mutation(&client, op).await.unwrap_err();
        assert!(e.is_outcome_unknown(), "{op}: {e:?}");
        assert_eq!(mock.recorded().len(), 1, "{op}");
    }
}
