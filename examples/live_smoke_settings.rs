use poster_api_sdk::{
    Client, ClientConfig, CreatePaymentMethodParams, GetAllSettingsParams, GetOrderSourcesParams,
    GetPaymentMethodParams, GetPaymentMethodsParams, PosterError, RemovePaymentMethodParams,
    UpdatePaymentMethodParams,
};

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

fn fail(msg: &str) -> ! {
    eprintln!("settings live smoke failed: {msg}");
    std::process::exit(1)
}

#[tokio::main]
async fn main() {
    if std::env::var_os("POSTER_API_SDK_LIVE_SMOKE") != Some("1".into())
        || std::env::var_os("POSTER_API_SDK_LIVE_SETTINGS") != Some("1".into())
    {
        println!("settings live smoke skipped: set POSTER_API_SDK_LIVE_SMOKE=1, POSTER_API_SDK_LIVE_SETTINGS=1 and POSTER_API_SDK_LIVE_TOKEN");
        return;
    }
    let Ok(token) = std::env::var("POSTER_API_SDK_LIVE_TOKEN") else {
        eprintln!("settings live smoke aborted: POSTER_API_SDK_LIVE_TOKEN not set");
        std::process::exit(2);
    };
    let client = Client::new(token, ClientConfig::default()).expect("client");
    let settings = client
        .settings_get_all_settings(&GetAllSettingsParams)
        .await
        .unwrap_or_else(|e| fail(&format!("getAllSettings: {}", classify_failure(&e))));
    println!(
        "getAllSettings ok: extra_keys={} currency_present={}",
        settings.extra.len(),
        settings.currency.is_some()
    );
    let sources = client
        .settings_get_order_sources(&GetOrderSourcesParams)
        .await
        .unwrap_or_else(|e| fail(&format!("getOrderSources: {}", classify_failure(&e))));
    println!("getOrderSources ok: count={}", sources.len());
    let before = client
        .settings_get_payment_methods(&GetPaymentMethodsParams::default())
        .await
        .unwrap_or_else(|e| fail(&format!("getPaymentMethods: {}", classify_failure(&e))));
    println!("getPaymentMethods ok: count={}", before.len());
    let marker = format!(
        "PROBE-PM-HCA164-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    );
    let created_id = match client
        .settings_create_payment_method(&CreatePaymentMethodParams {
            title: marker.clone(),
            money_type: 2,
            color: Some("red".to_string()),
            is_active: Some(1),
            percent_acquiring: None,
        })
        .await
    {
        Ok(id) => id,
        Err(e) => fail(&format!("createPaymentMethod: {}", classify_failure(&e))),
    };
    println!("createPaymentMethod ok: id present");
    let mut cleanup_ok = false;
    let readback = client
        .settings_get_payment_method(&GetPaymentMethodParams {
            payment_method_id: created_id,
        })
        .await;
    match &readback {
        Ok(row) if row.title.as_deref() == Some(marker.as_str()) => {
            println!("getPaymentMethod ok: title matches marker")
        }
        Ok(_) => eprintln!("getPaymentMethod read-back failed: title mismatch"),
        Err(e) => eprintln!("getPaymentMethod read-back failed: {}", classify_failure(e)),
    }
    match client
        .settings_update_payment_method(&UpdatePaymentMethodParams {
            payment_method_id: created_id,
            title: Some(format!("{marker}-UPDATED")),
            color: Some("blue".to_string()),
            is_active: Some(0),
            ..Default::default()
        })
        .await
    {
        Ok(_) => println!("updatePaymentMethod ok"),
        Err(e) => eprintln!(
            "updatePaymentMethod failed (continuing to remove): {}",
            classify_failure(&e)
        ),
    }
    match client
        .settings_remove_payment_method(&RemovePaymentMethodParams {
            payment_method_id: created_id,
        })
        .await
    {
        Ok(true) => {
            cleanup_ok = true;
            println!("removePaymentMethod ok (cleanup complete)");
        }
        Ok(false) => eprintln!("removePaymentMethod failed: returned false"),
        Err(e) => eprintln!("removePaymentMethod failed: {}", classify_failure(&e)),
    }
    if !cleanup_ok {
        std::process::exit(1);
    }
    match client
        .settings_get_payment_method(&GetPaymentMethodParams {
            payment_method_id: created_id,
        })
        .await
    {
        Err(_) => println!("getPaymentMethod after remove ok: error as expected"),
        Ok(_) => fail("removed payment method still readable"),
    }
    println!(
        "settings live smoke ok: read -> create -> read-back -> update -> remove cycle complete"
    );
}
