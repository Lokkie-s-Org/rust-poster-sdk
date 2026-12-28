use poster_api_sdk::{
    AddTransactionProductParams, CloseTransactionParams, CreateOrderParams,
    CreateOrderProductInput, RawNumber, RemoveTransactionParams,
};
use poster_api_sdk::{Client, ClientConfig, PosterError};

fn env_id(name: &str, default: i64) -> i64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn classify_failure(e: &PosterError) -> String {
    match e {
        PosterError::Http { status, code, .. } => format!(
            "Http status={status} code={}",
            code.map(|c| c.to_string()).unwrap_or_else(|| "none".into())
        ),
        PosterError::OutcomeUnknown { operation } => {
            format!("OutcomeUnknown operation={operation}")
        }
        PosterError::InvalidResponse { .. } => "InvalidResponse".to_string(),
        PosterError::Transport { .. } => "Transport".to_string(),
        PosterError::Blocked { .. } => "Blocked".to_string(),
    }
}

#[tokio::main]
async fn main() {
    if std::env::var_os("POSTER_API_SDK_LIVE_SMOKE") != Some("1".into())
        || std::env::var_os("POSTER_API_SDK_LIVE_TRANSACTIONS") != Some("1".into())
    {
        println!("transactions live smoke skipped: set POSTER_API_SDK_LIVE_SMOKE=1, POSTER_API_SDK_LIVE_TRANSACTIONS=1 and POSTER_API_SDK_LIVE_TOKEN");
        return;
    }
    let Ok(token) = std::env::var("POSTER_API_SDK_LIVE_TOKEN") else {
        eprintln!("transactions live smoke aborted: POSTER_API_SDK_LIVE_TOKEN not set");
        std::process::exit(2);
    };
    let client = Client::new(token, ClientConfig::default()).expect("client");
    let spot_id = env_id("POSTER_API_SDK_LIVE_TXN_SPOT_ID", 1);
    let tablet_id = env_id("POSTER_API_SDK_LIVE_TXN_TABLET_ID", 1);
    let product_id = env_id("POSTER_API_SDK_LIVE_TXN_PRODUCT_ID", 1);
    let created = match client
        .transactions_create_order(&CreateOrderParams {
            spot_id,
            guests_count: Some(1),
            service_mode: Some(1),
            auto_accept: Some(false),
            comment: Some("PROBE-TXN-HCA162".to_string()),
            products: vec![CreateOrderProductInput {
                id: product_id,
                count: RawNumber::Integer(1),
                price: None,
                modificator_id: None,
                modification: None,
                comment: None,
            }],
            ..Default::default()
        })
        .await
    {
        Ok(order) => order,
        Err(e) => {
            eprintln!(
                "transactions live smoke failed at createOrder: {}",
                classify_failure(&e)
            );
            std::process::exit(1);
        }
    };
    let Some(transaction_id) = created.id else {
        eprintln!("transactions live smoke failed: createOrder ack has no id");
        std::process::exit(1);
    };
    println!(
        "createOrder ok: id present, status={:?}, products={}",
        created.status,
        created.products.len()
    );
    // Cleanup is attempted on every path below: close (if needed) then remove.
    let mut cleanup_ok = false;
    match client
        .transactions_add_transaction_product(&AddTransactionProductParams {
            spot_id,
            spot_tablet_id: tablet_id,
            transaction_id,
            product_id,
            ..Default::default()
        })
        .await
    {
        Ok(_) => println!("addTransactionProduct ok"),
        Err(e) => eprintln!("addTransactionProduct failed: {}", classify_failure(&e)),
    }
    if let Err(e) = client
        .transactions_close_transaction(&CloseTransactionParams {
            spot_id,
            spot_tablet_id: tablet_id,
            transaction_id,
            reason: Some(1),
            print_fiscal: Some(0),
            ..Default::default()
        })
        .await
    {
        eprintln!(
            "closeTransaction failed (continuing to remove): {}",
            classify_failure(&e)
        );
    } else {
        println!("closeTransaction ok");
    }
    match client
        .transactions_remove_transaction(&RemoveTransactionParams {
            spot_tablet_id: tablet_id,
            transaction_id,
            ..Default::default()
        })
        .await
    {
        Ok(_) => {
            cleanup_ok = true;
            println!("removeTransaction ok (cleanup complete)");
        }
        Err(e) => eprintln!("removeTransaction failed: {}", classify_failure(&e)),
    }
    if !cleanup_ok {
        std::process::exit(1);
    }
    println!("transactions live smoke ok: create -> add product -> close -> remove cycle complete");
}
