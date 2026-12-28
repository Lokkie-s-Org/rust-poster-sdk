mod common;
use common::*;
use poster_api_sdk::GetCategoriesParams;
use std::sync::Arc;

fn assert_clone_send_sync<T: Clone + Send + Sync>() {}

#[tokio::test]
async fn client_is_clone_send_sync() {
    assert_clone_send_sync::<poster_api_sdk::Client>();
}

#[tokio::test]
async fn concurrent_clones_both_in_flight_each_gets_own_response() {
    let barrier = Arc::new(tokio::sync::Barrier::new(2));
    let mock = MockServer::start({
        let barrier = barrier.clone();
        Arc::new(move |req: &RecordedRequest| {
            let barrier = barrier.clone();
            let fiscal_one = req.query.contains("fiscal=1");
            Box::pin(async move {
                // Hold the first request until the second arrives: both must
                // reach the server before either response is produced.
                barrier.wait().await;
                let id = if fiscal_one { "11" } else { "22" };
                Reply::ok(&format!(
                    r#"{{"response":[{{"category_id":"{id}","category_name":"C{id}"}}]}}"#
                ))
            })
        })
    })
    .await;
    let client = test_client(&mock, 3000);
    let first = {
        let c = client.clone();
        tokio::spawn(async move {
            c.menu_get_categories(&GetCategoriesParams {
                fiscal: Some(1),
                id_1c: None,
            })
            .await
        })
    };
    let second = {
        let c = client.clone();
        tokio::spawn(async move { c.menu_get_categories(&GetCategoriesParams::default()).await })
    };
    let a = first.await.unwrap().unwrap();
    let b = second.await.unwrap().unwrap();
    assert_eq!(a[0].category_id, 11);
    assert_eq!(b[0].category_id, 22);
    assert_eq!(mock.recorded().len(), 2);
}
