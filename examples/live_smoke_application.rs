use std::collections::BTreeMap;

use poster_api_sdk::{
    ApplicationInfo, ChangeTariffParams, Client, ClientConfig, CreateProductParams,
    DeleteEntityExtrasParams, GetInfoParams, GetProductParams, PerSpotValue, PosterError,
    RemoveProductParams, SetEntityExtrasParams,
};
use serde_json::json;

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
        || std::env::var_os("POSTER_API_SDK_LIVE_APPLICATION") != Some("1".into())
    {
        println!(
            "application live smoke skipped: set POSTER_API_SDK_LIVE_SMOKE=1, POSTER_API_SDK_LIVE_APPLICATION=1 and POSTER_API_SDK_LIVE_TOKEN"
        );
        return;
    }
    let Ok(token) = std::env::var("POSTER_API_SDK_LIVE_TOKEN") else {
        eprintln!("application live smoke aborted: POSTER_API_SDK_LIVE_TOKEN not set");
        std::process::exit(2);
    };
    let client = Client::new(token, ClientConfig::default()).expect("client");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let name = format!("PROBE-HCA165-{stamp}");
    let id = match client
        .menu_create_product(&CreateProductParams {
            product_name: Some(name.clone()),
            menu_category_id: Some(0),
            workshop: Some(1),
            weight_flag: Some(0),
            color: Some("white".to_string()),
            different_spots_prices: Some(0),
            modifications: Some(0),
            cost: Some(100),
            price: Some(PerSpotValue::scalar(100)),
            visible: Some(PerSpotValue::scalar(1)),
            ..Default::default()
        })
        .await
    {
        Ok(id) => id,
        Err(e) => {
            eprintln!(
                "application live smoke failed at createProduct: {}",
                classify_failure(&e)
            );
            std::process::exit(1);
        }
    };
    println!("createProduct ok: synthetic product created (id present)");
    let mut failed: Option<PosterError> = None;
    let set = client
        .application_set_entity_extras(&SetEntityExtrasParams {
            entity_type: "product".to_string(),
            entity_id: Some(id),
            extras: BTreeMap::from([("probeMarker".to_string(), json!("PROBE-HCA165"))]),
        })
        .await;
    match set {
        Ok(ok) => println!("setEntityExtras ok: response={ok}"),
        Err(e) => {
            eprintln!("setEntityExtras failed: {}", classify_failure(&e));
            failed = Some(e);
        }
    }
    let deleted = client
        .application_delete_entity_extras(&DeleteEntityExtrasParams {
            entity_type: "product".to_string(),
            entity_id: Some(id),
            extras: Some(BTreeMap::from([("probeMarker".to_string(), json!(""))])),
        })
        .await;
    match deleted {
        Ok(ok) => println!("deleteEntityExtras ok: response={ok}"),
        Err(e) => {
            eprintln!("deleteEntityExtras failed: {}", classify_failure(&e));
            if failed.is_none() {
                failed = Some(e);
            }
        }
    }
    // Cleanup is attempted on every path: remove the synthetic product
    // and confirm it is no longer readable.
    let removed = client
        .menu_remove_product(&RemoveProductParams { product_id: id })
        .await;
    match removed {
        Ok(ok) => println!("removeProduct ok: response={ok}"),
        Err(e) => {
            eprintln!("removeProduct cleanup failed: {}", classify_failure(&e));
            if failed.is_none() {
                failed = Some(e);
            }
        }
    }
    match client
        .menu_get_product(&GetProductParams {
            product_id: Some(id),
        })
        .await
    {
        Ok(found) => println!("read after cleanup: found={}", found.is_some()),
        Err(e) => eprintln!("read after cleanup failed: {}", classify_failure(&e)),
    }
    // Blocked stubs are exercised only to confirm they make no request;
    // no getInfo or tariff-switch call is ever sent live.
    let _blocked_info: Result<ApplicationInfo, PosterError> =
        client.application_get_info(&GetInfoParams).await;
    let _blocked_tariff = client
        .application_change_tariff(&ChangeTariffParams { tariff_key: None })
        .await;
    if let Some(e) = failed {
        eprintln!("application live smoke failed: {}", classify_failure(&e));
        std::process::exit(1);
    }
    println!("application live smoke ok: set -> delete extras -> remove synthetic product");
}
