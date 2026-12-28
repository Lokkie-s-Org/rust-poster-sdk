mod common;
use common::*;
use poster_api_sdk::{
    CreateIncomingOrderParams, GetIncomingOrderParams, GetIncomingOrdersParams,
    GetOwnIncomingOrderParams, GetOwnIncomingOrdersParams, GetOwnReservationsParams,
    GetReservationsParams, GetTablesForReservationParams, IncomingOrderProductInput, PosterError,
};
use std::sync::Arc;

const ORDER: &str = r#"{"incoming_order_id":"42","type":1,"spot_id":"1","status":"0","client_id":7,"first_name":"Probe","phone":"+380000000000","table_id":null,"comment":"PROBE","created_at":"2026-12-24 10:00:00","delivery_price":"1500","products":[{"io_product_id":"9","product_id":1,"count":"2","price":100}]}"#;
const RESERVATION: &str = r#"{"incoming_order_id":11,"type":2,"spot_id":1,"status":0,"date_reservation":"2026-12-26 19:39:00","duration":"3600","future_field":42}"#;

fn body(mock: &MockServer, index: usize) -> serde_json::Value {
    serde_json::from_slice(&mock.recorded()[index].body).expect("recorded JSON body")
}

#[tokio::test]
async fn create_incoming_order_posts_json_and_decodes_object() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(&format!("{{\"response\":{ORDER}}}")) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let order = client
        .incoming_orders_create_incoming_order(&CreateIncomingOrderParams {
            spot_id: 1,
            phone: Some("+380501000003".into()),
            service_mode: Some(2),
            comment: Some("PROBE-INCOMING".into()),
            products: Some(vec![IncomingOrderProductInput {
                product_id: 1,
                count: 1,
                ..Default::default()
            }]),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(order.incoming_order_id, 42);
    assert_eq!(order.status, Some(0));
    assert_eq!(order.products.len(), 1);
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("POST", "/api/incomingOrders.createIncomingOrder")
    );
    for want in ["format=json", "token=FAKE-TOKEN"] {
        assert!(recorded[0].query.contains(want), "{}", recorded[0].query);
    }
    assert_eq!(
        body(&mock, 0),
        serde_json::json!({
            "spot_id": 1,
            "phone": "+380501000003",
            "service_mode": 2,
            "comment": "PROBE-INCOMING",
            "products": [{"product_id": 1, "count": 1}]
        })
    );
    assert_eq!(recorded.len(), 1);
}

#[tokio::test]
async fn create_incoming_order_malformed_ack_is_outcome_unknown() {
    for ack in [
        "{\"response\":\"ok\"}",
        "{\"response\":42}",
        "{\"response\":null}",
        "{}",
    ] {
        let mock = MockServer::start(Arc::new(move |_| {
            let ack = ack.to_string();
            Box::pin(async move { Reply::ok(&ack) })
        }))
        .await;
        let client = test_client(&mock, 2000);
        assert!(
            matches!(
                client
                    .incoming_orders_create_incoming_order(&CreateIncomingOrderParams {
                        spot_id: 1,
                        ..Default::default()
                    })
                    .await,
                Err(PosterError::OutcomeUnknown { operation }) if operation == "incomingOrders.createIncomingOrder"
            ),
            "ack {ack}"
        );
    }
}

#[tokio::test]
async fn create_incoming_order_flat_error_42_is_outcome_unknown() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"error\":42,\"message\":\"spot_id is undefined\"}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .incoming_orders_create_incoming_order(&CreateIncomingOrderParams {
                spot_id: 999_999_999,
                ..Default::default()
            })
            .await,
        Err(PosterError::OutcomeUnknown { operation }) if operation == "incomingOrders.createIncomingOrder"
    ));
}

#[tokio::test]
async fn get_incoming_orders_returns_list_and_encodes_query() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(&format!("{{\"response\":[{ORDER},{RESERVATION}]}}")) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let items = client
        .incoming_orders_get_incoming_orders(&GetIncomingOrdersParams {
            status: Some(1),
            date_from: Some("2017-10-26 14:00:00".into()),
            date_to: Some("2017-10-26 15:00:00".into()),
            timezone: Some("client".into()),
        })
        .await
        .unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].incoming_order_id, 42);
    assert_eq!(items[1].incoming_order_id, 11);
    assert_eq!(items[1].type_, Some(2));
    assert_eq!(items[1].duration, Some(3600));
    assert_eq!(
        items[1].extra.get("future_field"),
        Some(&serde_json::json!(42))
    );
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("GET", "/api/incomingOrders.getIncomingOrders")
    );
    for want in [
        "status=1",
        "date_from=2017-10-26+14%3A00%3A00",
        "date_to=2017-10-26+15%3A00%3A00",
        "timezone=client",
        "format=json",
        "token=FAKE-TOKEN",
    ] {
        assert!(
            recorded[0].query.contains(want),
            "{} missing {want}",
            recorded[0].query
        );
    }
    assert_eq!(recorded.len(), 1);
}

#[tokio::test]
async fn get_incoming_orders_empty_array_and_wrong_shape() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .incoming_orders_get_incoming_orders(&GetIncomingOrdersParams::default())
        .await
        .unwrap()
        .is_empty());
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .incoming_orders_get_incoming_orders(&GetIncomingOrdersParams::default())
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_incoming_order_returns_single() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(&format!("{{\"response\":{ORDER}}}")) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let order = client
        .incoming_orders_get_incoming_order(&GetIncomingOrderParams {
            incoming_order_id: Some(42),
            timezone: Some("client".into()),
        })
        .await
        .unwrap();
    assert_eq!(order.incoming_order_id, 42);
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("GET", "/api/incomingOrders.getIncomingOrder")
    );
    for want in [
        "incoming_order_id=42",
        "timezone=client",
        "format=json",
        "token=FAKE-TOKEN",
    ] {
        assert!(recorded[0].query.contains(want), "{}", recorded[0].query);
    }
}

#[tokio::test]
async fn get_incoming_order_flat_error_42_is_http() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move {
            Reply::ok("{\"error\":42,\"message\":\"incoming_order_id is undefined\"}")
        })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let err = client
        .incoming_orders_get_incoming_order(&GetIncomingOrderParams {
            incoming_order_id: Some(999_999_999),
            timezone: None,
        })
        .await
        .unwrap_err();
    assert!(
        matches!(
            &err,
            PosterError::Http {
                status: 200,
                code: Some(42),
                ..
            }
        ),
        "{err:?}"
    );
}

#[tokio::test]
async fn get_own_incoming_orders_returns_list() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(&format!("{{\"response\":[{ORDER}]}}")) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let items = client
        .incoming_orders_get_own_incoming_orders(&GetOwnIncomingOrdersParams {
            status: Some(0),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(
        (
            mock.recorded()[0].method.as_str(),
            mock.recorded()[0].path.as_str()
        ),
        ("GET", "/api/incomingOrders.getOwnIncomingOrders")
    );
    assert!(mock.recorded()[0].query.contains("status=0"));
}

#[tokio::test]
async fn get_own_incoming_order_returns_single() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(&format!("{{\"response\":{ORDER}}}")) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let order = client
        .incoming_orders_get_own_incoming_order(&GetOwnIncomingOrderParams {
            incoming_order_id: Some(42),
            timezone: None,
        })
        .await
        .unwrap();
    assert_eq!(order.incoming_order_id, 42);
    assert_eq!(
        (
            mock.recorded()[0].method.as_str(),
            mock.recorded()[0].path.as_str()
        ),
        ("GET", "/api/incomingOrders.getOwnIncomingOrder")
    );
}

#[tokio::test]
async fn get_tables_for_reservation_decodes_free_tables() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move {
            Reply::ok("{\"response\":{\"freeTables\":[{\"table_id\":5,\"table_num\":\"12\",\"spot_id\":1,\"hall_id\":2,\"table_capacity\":4},{\"table_id\":\"6\",\"table_num\":\"13\",\"spot_id\":1,\"hall_id\":2,\"table_capacity\":\"2\"}]}}")
        })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let tables = client
        .incoming_orders_get_tables_for_reservation(&GetTablesForReservationParams {
            spot_id: 1,
            date_reservation: "2026-12-26 19:39:00".into(),
            duration: 7200,
            guests_count: Some(2),
        })
        .await
        .unwrap();
    assert_eq!(tables.len(), 2);
    assert_eq!(tables[0].table_id, Some(5));
    assert_eq!(tables[0].table_num.as_deref(), Some("12"));
    assert_eq!(tables[1].table_id, Some(6));
    assert_eq!(tables[1].table_capacity, Some(2));
    let recorded = mock.recorded();
    assert_eq!(
        (recorded[0].method.as_str(), recorded[0].path.as_str()),
        ("GET", "/api/incomingOrders.getTablesForReservation")
    );
    for want in [
        "spot_id=1",
        "date_reservation=2026-12-26+19%3A39%3A00",
        "duration=7200",
        "guests_count=2",
        "format=json",
        "token=FAKE-TOKEN",
    ] {
        assert!(
            recorded[0].query.contains(want),
            "{} missing {want}",
            recorded[0].query
        );
    }
}

#[tokio::test]
async fn get_tables_for_reservation_missing_free_tables_is_invalid_response() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":{\"other\":[]}}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(matches!(
        client
            .incoming_orders_get_tables_for_reservation(&GetTablesForReservationParams {
                spot_id: 1,
                date_reservation: "2026-12-26 19:39:00".into(),
                duration: 7200,
                guests_count: None,
            })
            .await,
        Err(PosterError::InvalidResponse { .. })
    ));
}

#[tokio::test]
async fn get_reservations_and_own_return_lists() {
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok(&format!("{{\"response\":[{RESERVATION}]}}")) })
    }))
    .await;
    let client = test_client(&mock, 2000);
    let items = client
        .incoming_orders_get_reservations(&GetReservationsParams::default())
        .await
        .unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].type_, Some(2));
    assert_eq!(
        (
            mock.recorded()[0].method.as_str(),
            mock.recorded()[0].path.as_str()
        ),
        ("GET", "/api/incomingOrders.getReservations")
    );
    let mock = MockServer::start(Arc::new(|_| {
        Box::pin(async move { Reply::ok("{\"response\":[]}") })
    }))
    .await;
    let client = test_client(&mock, 2000);
    assert!(client
        .incoming_orders_get_own_reservations(&GetOwnReservationsParams {
            status: Some(1),
            ..Default::default()
        })
        .await
        .unwrap()
        .is_empty());
    assert_eq!(
        (
            mock.recorded()[0].method.as_str(),
            mock.recorded()[0].path.as_str()
        ),
        ("GET", "/api/incomingOrders.getOwnReservations")
    );
    assert!(mock.recorded()[0].query.contains("status=1"));
}
