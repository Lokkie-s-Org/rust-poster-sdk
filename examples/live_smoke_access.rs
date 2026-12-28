use poster_api_sdk::{
    Client, ClientConfig, GetAccessSpotsParams, GetEmployeesParams, GetTabletsParams, PosterError,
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
    eprintln!("access live smoke failed: {msg}");
    std::process::exit(1)
}

#[tokio::main]
async fn main() {
    if std::env::var_os("POSTER_API_SDK_LIVE_SMOKE") != Some("1".into())
        || std::env::var_os("POSTER_API_SDK_LIVE_ACCESS") != Some("1".into())
    {
        println!("access live smoke skipped: set POSTER_API_SDK_LIVE_SMOKE=1, POSTER_API_SDK_LIVE_ACCESS=1 and POSTER_API_SDK_LIVE_TOKEN");
        return;
    }
    let Ok(token) = std::env::var("POSTER_API_SDK_LIVE_TOKEN") else {
        eprintln!("access live smoke aborted: POSTER_API_SDK_LIVE_TOKEN not set");
        std::process::exit(2);
    };
    let client = Client::new(token, ClientConfig::default()).expect("client");
    let employees = client
        .access_get_employees(&GetEmployeesParams)
        .await
        .unwrap_or_else(|e| fail(&format!("getEmployees: {}", classify_failure(&e))));
    println!(
        "getEmployees ok: count={} with_login={} with_phone={} extra_keys_total={}",
        employees.len(),
        employees.iter().filter(|e| e.login.is_some()).count(),
        employees.iter().filter(|e| e.phone.is_some()).count(),
        employees.iter().map(|e| e.extra.len()).sum::<usize>()
    );
    let tablets = client
        .access_get_tablets(&GetTabletsParams)
        .await
        .unwrap_or_else(|e| fail(&format!("getTablets: {}", classify_failure(&e))));
    println!(
        "getTablets ok: count={} with_type={} extra_keys_total={}",
        tablets.len(),
        tablets.iter().filter(|t| t.type_.is_some()).count(),
        tablets.iter().map(|t| t.extra.len()).sum::<usize>()
    );
    let spots = client
        .access_get_spots(&GetAccessSpotsParams::default())
        .await
        .unwrap_or_else(|e| fail(&format!("getSpots: {}", classify_failure(&e))));
    println!(
        "getSpots ok: count={} storages_total={} with_lat={} with_name={} with_region_id={} id_1c_present={} extra_keys_total={}",
        spots.len(),
        spots.iter().map(|s| s.storages.len()).sum::<usize>(),
        spots.iter().filter(|s| s.lat.is_some()).count(),
        spots.iter().filter(|s| s.name.is_some()).count(),
        spots.iter().filter(|s| s.region_id.is_some()).count(),
        spots.iter().any(|s| s.id_1c.is_some()),
        spots.iter().map(|s| s.extra.len()).sum::<usize>()
    );
    let spots_1c = client
        .access_get_spots(&GetAccessSpotsParams { one_c: Some(true) })
        .await
        .unwrap_or_else(|e| fail(&format!("getSpots 1c=true: {}", classify_failure(&e))));
    println!(
        "getSpots 1c=true ok: count={} id_1c_present_any={}",
        spots_1c.len(),
        spots_1c.iter().any(|s| s.id_1c.is_some())
    );
    println!("access live smoke ok: read-only calls complete");
}
