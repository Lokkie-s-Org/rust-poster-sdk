use poster_api_sdk::{
    ChangeClientBonusParams, ChangeClientPayedSumParams, CreateClientParams, CreateGroupParams,
    CreateLoyaltyRuleInput, CreateLoyaltyRulesParams, GetClientParams,
    GetClientsAccumulationsParams, GetClientsParams, GetClientsPrizesParams,
    GetFeedbacksStatsParams, GetGroupParams, GetGroupsParams, GetLoyaltyRulesParams,
    GetPromotionsParams, RemoveClientParams, RemoveGroupParams, RemoveLoyaltyRulesParams,
    Set1cClientIdEntry, Set1cClientIdParams, UpdateClientParams, UpdateGroupParams,
    UpdateLoyaltyRuleInput, UpdateLoyaltyRulesParams,
};
use poster_api_sdk::{
    Client, CreateCategoryIngredientsParams, CreateCategoryParams, CreateIngredientParams,
    CreatePrepackParams, CreateProductParams, CreateWorkshopParams, GetCategoriesIngredientsParams,
    GetCategoriesParams, GetCategoryIngredientsParams, GetCategoryParams, GetIngredientParams,
    GetPrepackParams, GetPrepacksParams, GetProductParams, GetWorkshopParams, GetWorkshopsParams,
    PerSpotValue, PosterError, PrepackIngredient, RecoverCategoryParams, RecoverProductParams,
    RemoveCategoryIngredientsParams, RemoveCategoryParams, RemoveIngredientParams,
    RemovePrepackParams, RemoveProductParams, RemoveWorkshopParams,
    UpdateCategoryIngredientsParams, UpdateCategoryParams, UpdateIngredientParams,
    UpdatePrepackParams, UpdateProductParams, UpdateProductPriceParams, UpdateWorkshopParams,
};
use poster_api_sdk::{
    CloseCashShiftParams, CreateCashShiftTransactionParams, CreateManufactureParams,
    CreateMovingParams, CreatePackParams, CreateStorageParams, CreateSupplierParams,
    CreateSupplyParams, CreateTransactionsParams, CreateWriteOffParams, DeleteManufactureParams,
    DeleteMovingParams, DeleteSupplyParams, DeleteWriteOffParams, GetCashShiftParams,
    GetCashShiftTransactionParams, GetCashShiftTransactionsParams, GetCashShiftsParams,
    GetIngredientWriteOffParams, GetInventoryIngredientsParams, GetManufactureParams,
    GetManufacturesParams, GetMoveParams, GetMovesParams, GetPackParams, GetPacksParams,
    GetReportMovementParams, GetStorageInventoriesParams, GetStorageLeftoversParams,
    GetStorageParams, GetStoragesParams, GetSuppliersParams, GetSuppliesParams,
    GetSupplyIngredientsParams, GetSupplyParams, GetTransactionParams, GetTransactionsParams,
    GetWasteParams, GetWasteReasonsParams, GetWastesParams, ManufactureProductInput,
    MovingIngredientInput, MovingInput, OpenCashShiftParams, RawNumber, StorageLeftover,
    SupplyIngredientInput, SupplyInput, UpdateManufactureParams, UpdateMovingParams,
    UpdateStorageParams, UpdateSupplyParams, UpdateTransactionsParams, UpdateWriteOffParams,
    WriteOffIngredientInput, WriteOffInput,
};
use poster_api_sdk::{
    CreateAccountParams, CreateFinanceCategoryParams, CreateTaxParams, GetAccountParams,
    GetAccountsParams, GetFinanceCategoriesParams, GetReportParams, GetTaxParams, GetTaxesParams,
    RemoveTaxParams, UpdateAccountParams, UpdateFinanceCategoryParams, UpdateTaxParams,
};
use poster_api_sdk::{
    CreateIncomingOrderParams, GetIncomingOrderParams, GetIncomingOrdersParams,
    IncomingOrderProductInput,
};
use poster_api_sdk::{
    DashAnalytics, GetDashAnalyticsParams, GetDashCategoriesSalesParams, GetDashClientsSalesParams,
    GetDashPaymentsReportParams, GetDashProductsSalesParams, GetDashSpotsSalesParams,
    GetDashTransactionHistoryParams, GetDashTransactionParams, GetDashTransactionProductsParams,
    GetDashTransactionWriteoffsParams, GetDashTransactionsParams,
    GetDashTransactionsProductsParams, GetDashWaitersSalesParams, GetFranchiseSpotsParams,
    GetSpotParams, GetSpotTablesHallsParams, GetSpotsParams, GetTableHallTablesParams,
};

#[tokio::main]
async fn main() {
    if std::env::var_os("POSTER_API_SDK_LIVE_SMOKE") != Some("1".into()) {
        println!(
            "live smoke skipped: set POSTER_API_SDK_LIVE_SMOKE=1 and POSTER_API_SDK_LIVE_TOKEN"
        );
        return;
    }
    let Ok(token) = std::env::var("POSTER_API_SDK_LIVE_TOKEN") else {
        eprintln!("live smoke aborted: POSTER_API_SDK_LIVE_TOKEN not set");
        std::process::exit(2);
    };
    if std::env::var_os("POSTER_API_SDK_LIVE_DIAG") == Some("1".into()) {
        diagnostic(&token).await;
    }
    let client = Client::with_defaults(token).expect("client");
    match client
        .menu_get_categories(&GetCategoriesParams::default())
        .await
    {
        Ok(cats) => println!(
            "live smoke ok: {} categories, first id type string-or-number tolerated",
            cats.len()
        ),
        Err(e) => {
            eprintln!("live smoke failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }
    if std::env::var_os("POSTER_API_SDK_LIVE_CATEGORIES") == Some("1".into()) {
        if let Err(e) = category_cycle(&client).await {
            eprintln!("live smoke categories failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }
    if std::env::var_os("POSTER_API_SDK_LIVE_PREPACKS") == Some("1".into()) {
        if let Err(e) = prepack_cycle(&client).await {
            eprintln!("live smoke prepacks failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_INGREDIENTS") == Some("1".into()) {
        if let Err(e) = ingredient_cycle(&client).await {
            eprintln!("live smoke ingredients failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_PRODUCTS") == Some("1".into()) {
        if let Err(e) = product_cycle(&client).await {
            eprintln!("live smoke products failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_CATEGORY_INGREDIENTS") == Some("1".into()) {
        if let Err(e) = category_ingredients_cycle(&client).await {
            eprintln!(
                "live smoke category ingredients failed: {}",
                classify_failure(&e)
            );
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_MANUFACTURES") == Some("1".into()) {
        if let Err(e) = manufactures_cycle(&client).await {
            eprintln!("live smoke manufactures failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_MOVES") == Some("1".into()) {
        if let Err(e) = moves_cycle(&client).await {
            eprintln!("live smoke moves failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_SUPPLIES") == Some("1".into()) {
        if let Err(e) = supplies_cycle(&client).await {
            eprintln!("live smoke supplies failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_STORAGES_PACKS") == Some("1".into()) {
        if let Err(e) = storages_packs_cycle(&client).await {
            eprintln!("live smoke storages/packs failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_WRITEOFFS") == Some("1".into()) {
        if let Err(e) = writeoffs_cycle(&client).await {
            eprintln!("live smoke write-offs failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_INVENTORIES_REPORTS") == Some("1".into()) {
        if let Err(e) = inventories_reports_readonly(&client).await {
            eprintln!(
                "live smoke inventories/reports failed: {}",
                classify_failure(&e)
            );
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_WORKSHOPS") == Some("1".into()) {
        if let Err(e) = workshops_cycle(&client).await {
            eprintln!("live smoke workshops failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_CLIENTS_EWALLET_FEEDBACKS") == Some("1".into()) {
        if let Err(e) = clients_ewallet_feedbacks_readonly(&client).await {
            eprintln!(
                "live smoke clients ewallet/feedbacks failed: {}",
                classify_failure(&e)
            );
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_CLIENTS_GROUPS_LOYALTY") == Some("1".into()) {
        if let Err(e) = clients_groups_loyalty_cycle(&client).await {
            eprintln!(
                "live smoke clients groups/loyalty failed: {}",
                classify_failure(&e)
            );
            std::process::exit(1);
        }
    }
    if std::env::var_os("POSTER_API_SDK_LIVE_INCOMING_ORDERS") == Some("1".into()) {
        if let Err(e) = incoming_orders_cycle(&client).await {
            eprintln!(
                "live smoke incoming orders failed: {}",
                classify_failure(&e)
            );
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_FINANCE_CASH_SHIFTS") == Some("1".into()) {
        if let Err(e) = finance_cash_shifts_cycle(&client).await {
            eprintln!(
                "live smoke finance cash shifts failed: {}",
                classify_failure(&e)
            );
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_FINANCE_TRANSACTIONS") == Some("1".into()) {
        if let Err(e) = finance_transactions_cycle(&client).await {
            eprintln!(
                "live smoke finance transactions failed: {}",
                classify_failure(&e)
            );
            std::process::exit(1);
        }
    }

    if std::env::var_os("POSTER_API_SDK_LIVE_FINANCE_ACCOUNTS_CATEGORIES") == Some("1".into()) {
        if let Err(e) = finance_accounts_categories_cycle(&client).await {
            eprintln!(
                "live smoke finance accounts/categories failed: {}",
                classify_failure(&e)
            );
            std::process::exit(1);
        }
    }
    if std::env::var_os("POSTER_API_SDK_LIVE_FINANCE_TAXES") == Some("1".into()) {
        if let Err(e) = finance_taxes_cycle(&client).await {
            eprintln!("live smoke finance taxes failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }
    if std::env::var_os("POSTER_API_SDK_LIVE_DASH") == Some("1".into()) {
        if let Err(e) = dash_readonly(&client).await {
            eprintln!("live smoke dash failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }
    if std::env::var_os("POSTER_API_SDK_LIVE_SPOTS_FRANCHISE") == Some("1".into()) {
        if let Err(e) = spots_franchise_readonly(&client).await {
            eprintln!(
                "live smoke spots franchise failed: {}",
                classify_failure(&e)
            );
            std::process::exit(1);
        }
    }
    if std::env::var_os("POSTER_API_SDK_LIVE_CLIENTS") == Some("1".into()) {
        if let Err(e) = clients_cycle(&client).await {
            eprintln!("live smoke clients failed: {}", classify_failure(&e));
            std::process::exit(1);
        }
    }
}

// Serialized synthetic lifecycle: create -> read -> update -> remove ->
// recover, then a final remove. Prints stage outcomes and ids only.
// Failure classification for live-smoke reporting: HTTP status and envelope
// code class only. Server messages and response payloads are never printed.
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

async fn finance_accounts_categories_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let accounts = client
        .finance_get_accounts(&GetAccountsParams::default())
        .await?;
    println!(
        "live smoke finance accounts/categories: existing accounts count={}",
        accounts.len()
    );
    let currency_id = accounts
        .first()
        .and_then(|account| account.currency_id)
        .unwrap_or(1);
    let categories = client
        .finance_get_categories(&GetFinanceCategoriesParams)
        .await?;
    println!(
        "live smoke finance accounts/categories: existing categories count={}",
        categories.len()
    );
    let report = client
        .finance_get_report(&GetReportParams::default())
        .await?;
    println!(
        "live smoke finance accounts/categories: report periods={} categories={}",
        report.periods.len(),
        report.categories.len()
    );
    let account_name = format!("PROBE-HCA159-{stamp}");
    let account_id = client
        .finance_create_account(&CreateAccountParams {
            account_name,
            type_: 3,
            balance_start: Some(RawNumber::Integer(0)),
            currency_id,
        })
        .await?;
    println!("live smoke finance accounts/categories: create account id={account_id}");
    let read_back = client
        .finance_get_account(&GetAccountParams {
            account_id,
            type_: None,
        })
        .await?;
    println!(
        "live smoke finance accounts/categories: read account match={} currency_match={}",
        read_back.account_id == account_id,
        read_back.currency_id == Some(currency_id)
    );
    let updated_id = client
        .finance_update_account(&UpdateAccountParams {
            account_id,
            account_name: Some(format!("PROBE-HCA159-{stamp}-UPDATED")),
            type_: read_back.type_,
            balance_start: read_back.balance_start.clone(),
            currency_id: read_back.currency_id,
        })
        .await?;
    println!("live smoke finance accounts/categories: update account id={updated_id}");
    let category_id = client
        .finance_create_category(&CreateFinanceCategoryParams {
            category_name: format!("PROBE-HCA159-{stamp}"),
            category_parent: Some(0),
            operations_in: Some(1),
            operations_out: Some(1),
            visible_pnl: Some(1),
            pnl_group: Some(2),
        })
        .await?;
    println!("live smoke finance accounts/categories: create category id={category_id}");
    let found = client
        .finance_get_categories(&GetFinanceCategoriesParams)
        .await?
        .into_iter()
        .find(|category| category.category_id == category_id);
    println!(
        "live smoke finance accounts/categories: read category found={} pnl_group={:?}",
        found.is_some(),
        found.as_ref().and_then(|category| category.pnl_group)
    );
    let updated_category_id = client
        .finance_update_category(&UpdateFinanceCategoryParams {
            category_id,
            category_name: format!("PROBE-HCA159-{stamp}-UPDATED"),
            category_parent: Some(0),
            operations_in: Some(1),
            operations_out: Some(1),
            visible_pnl: Some(1),
            pnl_group: Some(2),
        })
        .await?;
    println!(
        "live smoke finance accounts/categories: update category id={updated_category_id} leftover account_id={account_id} category_id={category_id}"
    );
    Ok(())
}

async fn category_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let name = format!("PROBE-HCA140-{stamp}");
    let mut created: Option<i64> = None;
    let mut removed = false;
    let mut recovered = false;
    let result = async {
        let id = client
            .menu_create_category(&CreateCategoryParams {
                category_name: Some(name.clone()),
                parent_category: Some(0),
                category_color: Some("white".to_string()),
                category_hidden: Some(0),
                tax_id: Some(0),
            })
            .await?;
        created = Some(id);
        println!("live smoke categories: create id={id}");
        let cat = client
            .menu_get_category(&GetCategoryParams {
                category_id: Some(id),
                one_c: None,
            })
            .await?;
        println!(
            "live smoke categories: read id={} match={}",
            cat.category_id,
            cat.category_id == id
        );
        let updated = format!("{name}-UPD");
        let id2 = client
            .menu_update_category(&UpdateCategoryParams {
                category_id: Some(id),
                category_name: Some(updated),
                parent_category: Some(0),
                category_color: Some("red".to_string()),
                category_hidden: Some(1),
                tax_id: Some(0),
            })
            .await?;
        println!("live smoke categories: update id={id2}");
        let gone = client
            .menu_remove_category(&RemoveCategoryParams { category_id: id })
            .await?;
        removed = true;
        println!("live smoke categories: remove result={gone}");
        match client
            .menu_get_category(&GetCategoryParams {
                category_id: Some(id),
                one_c: None,
            })
            .await
        {
            Err(PosterError::Http { code: Some(32), .. }) => {
                println!("live smoke categories: read after remove error=32")
            }
            other => {
                return Err(match other {
                    Ok(_) => PosterError::InvalidResponse {
                        reason: "category still readable after remove".to_string(),
                    },
                    Err(e) => e,
                })
            }
        }
        let back = client
            .menu_recover_category(&RecoverCategoryParams {
                category_id: id,
                parent_category_id: Some(0),
            })
            .await?;
        recovered = true;
        println!("live smoke categories: recover result={back}");
        let cat = client
            .menu_get_category(&GetCategoryParams {
                category_id: Some(id),
                one_c: None,
            })
            .await?;
        println!(
            "live smoke categories: read after recover id={}",
            cat.category_id
        );
        let cleanup = client
            .menu_remove_category(&RemoveCategoryParams { category_id: id })
            .await?;
        removed = true;
        println!("live smoke categories: cleanup remove result={cleanup}");
        match client
            .menu_get_category(&GetCategoryParams {
                category_id: Some(id),
                one_c: None,
            })
            .await
        {
            Err(PosterError::Http { code: Some(32), .. }) => {
                println!("live smoke categories: read after cleanup error=32")
            }
            other => {
                return Err(match other {
                    Ok(_) => PosterError::InvalidResponse {
                        reason: "category still readable after cleanup remove".to_string(),
                    },
                    Err(e) => e,
                })
            }
        }
        Ok(())
    }
    .await;
    if result.is_err() {
        if let Some(id) = created {
            let _ = if removed && !recovered {
                async {
                    let _ = client
                        .menu_recover_category(&RecoverCategoryParams {
                            category_id: id,
                            parent_category_id: Some(0),
                        })
                        .await;
                    client
                        .menu_remove_category(&RemoveCategoryParams { category_id: id })
                        .await
                }
                .await
            } else if !removed || recovered {
                // Not yet removed, or recovered after an earlier remove:
                // attempt a final remove so the record is not left active.
                client
                    .menu_remove_category(&RemoveCategoryParams { category_id: id })
                    .await
            } else {
                Ok(true)
            };
            println!("live smoke categories: best-effort cleanup attempted for created id={id}");
        }
    }
    result
}

// Serialized synthetic product lifecycle: create -> read -> update ->
// remove -> recover -> final cleanup remove. Prints stage outcomes and
// ids only.
async fn product_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let name = format!("PROBE-HCA141-{stamp}");
    let mut created: Option<i64> = None;
    let mut removed = false;
    let mut recovered = false;
    let result = async {
        let id = client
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
            .await?;
        created = Some(id);
        println!("live smoke products: create id={id}");
        let found = client
            .menu_get_product(&GetProductParams {
                product_id: Some(id),
            })
            .await?;
        println!(
            "live smoke products: read found={} match={}",
            found.is_some(),
            found.as_ref().is_some_and(|p| p.product_id == id)
        );
        if found.is_none() {
            return Err(PosterError::InvalidResponse {
                reason: "product not readable after create".to_string(),
            });
        }
        let id2 = client
            .menu_update_product(&UpdateProductParams {
                id: Some(id),
                product_name: Some(format!("{name}-UPD")),
                menu_category_id: Some(0),
                workshop: Some(1),
                weight_flag: Some(0),
                color: Some("red".to_string()),
                different_spots_prices: Some(0),
                modifications: Some(0),
                cost: Some(100),
                price: Some(PerSpotValue::scalar(200)),
                visible: Some(PerSpotValue::scalar(1)),
                ..Default::default()
            })
            .await?;
        println!("live smoke products: update id={id2}");
        let gone = client
            .menu_remove_product(&RemoveProductParams { product_id: id })
            .await?;
        removed = true;
        println!("live smoke products: remove result={gone}");
        if client
            .menu_get_product(&GetProductParams {
                product_id: Some(id),
            })
            .await?
            .is_some()
        {
            return Err(PosterError::InvalidResponse {
                reason: "product still readable after remove".to_string(),
            });
        }
        println!("live smoke products: read after remove found=false");
        let back = client
            .menu_recover_product(&RecoverProductParams {
                product_id: id,
                menu_category_id: 0,
                workshop: Some(1),
                tax_id: Some(0),
            })
            .await?;
        recovered = true;
        println!("live smoke products: recover result={back}");
        if client
            .menu_get_product(&GetProductParams {
                product_id: Some(id),
            })
            .await?
            .is_none()
        {
            return Err(PosterError::InvalidResponse {
                reason: "product not readable after recover".to_string(),
            });
        }
        println!("live smoke products: read after recover found=true");
        let cleanup = client
            .menu_remove_product(&RemoveProductParams { product_id: id })
            .await?;
        removed = true;
        println!("live smoke products: cleanup remove result={cleanup}");
        if client
            .menu_get_product(&GetProductParams {
                product_id: Some(id),
            })
            .await?
            .is_some()
        {
            return Err(PosterError::InvalidResponse {
                reason: "product still readable after cleanup remove".to_string(),
            });
        }
        println!("live smoke products: read after cleanup found=false");
        Ok(())
    }
    .await;
    if result.is_err() {
        if let Some(id) = created {
            let _ = if removed && !recovered {
                async {
                    let _ = client
                        .menu_recover_product(&RecoverProductParams {
                            product_id: id,
                            menu_category_id: 0,
                            workshop: Some(1),
                            tax_id: Some(0),
                        })
                        .await;
                    client
                        .menu_remove_product(&RemoveProductParams { product_id: id })
                        .await
                }
                .await
            } else if !removed || recovered {
                // Not yet removed, or recovered after an earlier remove:
                // attempt a final remove so the record is not left active.
                client
                    .menu_remove_product(&RemoveProductParams { product_id: id })
                    .await
            } else {
                Ok(true)
            };
            println!("live smoke products: best-effort cleanup attempted for created id={id}");
        }
    }
    result
}

// Serialized synthetic workshop lifecycle: create -> list -> read ->
// update -> remove, verifying the removed flag, then a price-scale check
// on a synthetic product. Prints stage outcomes and ids only.
async fn workshops_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let name = format!("PROBE-HCA145-{stamp}");
    let mut created: Option<i64> = None;
    let mut removed = false;
    let result = async {
        let id = client
            .menu_create_workshop(&CreateWorkshopParams {
                workshop_name: Some(name.clone()),
            })
            .await?;
        created = Some(id);
        println!("live smoke workshops: create id={id}");
        let list = client.menu_get_workshops(&GetWorkshopsParams).await?;
        println!(
            "live smoke workshops: list contains_created={}",
            list.iter().any(|w| w.workshop_id == id)
        );
        let found = client
            .menu_get_workshop(&GetWorkshopParams {
                workshop_id: Some(id),
            })
            .await?;
        println!(
            "live smoke workshops: read match={} deleted={:?}",
            found.workshop_id == id && found.workshop_name == name,
            found.deleted
        );
        if found.workshop_id != id || found.workshop_name != name {
            return Err(PosterError::InvalidResponse {
                reason: "workshop not readable as created".to_string(),
            });
        }
        let updated = format!("{name}-UPD");
        let id2 = client
            .menu_update_workshop(&UpdateWorkshopParams {
                workshop_id: Some(id),
                workshop_name: Some(updated.clone()),
            })
            .await?;
        println!("live smoke workshops: update id={id2}");
        let found = client
            .menu_get_workshop(&GetWorkshopParams {
                workshop_id: Some(id),
            })
            .await?;
        println!(
            "live smoke workshops: read after update name_match={}",
            found.workshop_name == updated
        );
        if found.workshop_name != updated {
            return Err(PosterError::InvalidResponse {
                reason: "workshop name not updated".to_string(),
            });
        }
        let gone = client
            .menu_remove_workshop(&RemoveWorkshopParams { workshop_id: id })
            .await?;
        removed = true;
        println!("live smoke workshops: remove result={gone}");
        // Removed workshops stay readable with delete set; a flat error 32
        // is also accepted as proof the record is gone.
        match client
            .menu_get_workshop(&GetWorkshopParams {
                workshop_id: Some(id),
            })
            .await
        {
            Ok(w) => {
                println!(
                    "live smoke workshops: read after remove deleted={:?}",
                    w.deleted
                );
                if w.deleted != Some(1) {
                    return Err(PosterError::InvalidResponse {
                        reason: "workshop not flagged removed after remove".to_string(),
                    });
                }
            }
            Err(PosterError::Http { code: Some(32), .. }) => {
                println!("live smoke workshops: read after remove error=32")
            }
            Err(e) => return Err(e),
        }
        product_price_check(client, stamp).await
    }
    .await;
    if result.is_err() && !removed {
        if let Some(id) = created {
            let _ = client
                .menu_remove_workshop(&RemoveWorkshopParams { workshop_id: id })
                .await;
            println!("live smoke workshops: best-effort cleanup attempted for created id={id}");
        }
    }
    result
}

// Synthetic product price check: input 300 must be stored as 30000 (the
// server multiplies by 100). Creates, reprices, reads back, then removes.
async fn product_price_check(client: &Client, stamp: u64) -> Result<(), PosterError> {
    let name = format!("PROBE-HCA145-PRICE-{stamp}");
    let mut created: Option<i64> = None;
    let mut removed = false;
    let result = async {
        let id = client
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
            .await?;
        created = Some(id);
        println!("live smoke price: create product id={id}");
        let ok = client
            .menu_update_product_price(&UpdateProductPriceParams {
                spot_id: Some(1),
                price: Some(300),
                product_id: Some(id),
                modificator_id: Some(0),
                ..Default::default()
            })
            .await?;
        println!("live smoke price: updateProductPrice result={ok}");
        let found = client
            .menu_get_product(&GetProductParams {
                product_id: Some(id),
            })
            .await?;
        let stored_ok = match found.as_ref().and_then(|p| p.price.as_ref()) {
            Some(PerSpotValue::Scalar(v)) => *v == 30000,
            Some(PerSpotValue::BySpot(m)) => m.values().any(|v| *v == 30000),
            _ => false,
        };
        println!("live smoke price: read back scaled_to_30000={stored_ok}");
        if !stored_ok {
            return Err(PosterError::InvalidResponse {
                reason: "product price was not stored as 30000 after input 300".to_string(),
            });
        }
        let gone = client
            .menu_remove_product(&RemoveProductParams { product_id: id })
            .await?;
        removed = true;
        println!("live smoke price: cleanup remove result={gone}");
        if client
            .menu_get_product(&GetProductParams {
                product_id: Some(id),
            })
            .await?
            .is_some()
        {
            return Err(PosterError::InvalidResponse {
                reason: "price-check product still readable after remove".to_string(),
            });
        }
        println!("live smoke price: read after cleanup found=false");
        Ok(())
    }
    .await;
    if result.is_err() && !removed {
        if let Some(id) = created {
            let _ = client
                .menu_remove_product(&RemoveProductParams { product_id: id })
                .await;
            println!("live smoke price: best-effort cleanup attempted for created id={id}");
        }
    }
    result
}

// Read-only, strictly serialized live check for the inventory and movement
// reports: leftovers (global, then per-storage), storage inventories,
// inventory ingredients and report movement. No writes. Prints counts and
// shape classes only - never names or values.
async fn inventories_reports_readonly(client: &Client) -> Result<(), PosterError> {
    let global = client
        .storage_get_storage_leftovers(&GetStorageLeftoversParams::default())
        .await?;
    let global_per_storage = global
        .iter()
        .filter(|row| matches!(row, StorageLeftover::PerStorage { .. }))
        .count();
    println!(
        "live smoke inventories/reports: leftovers global count={} per_storage_rows={}",
        global.len(),
        global_per_storage
    );
    let storages = client
        .storage_get_storages(&GetStoragesParams::default())
        .await?;
    let Some(storage_id) = storages.first().map(|row| row.storage_id) else {
        return Err(PosterError::Blocked {
            reason: "no storage available for inventory reads".to_string(),
        });
    };
    let inventories = client
        .storage_get_storage_inventories(&GetStorageInventoriesParams {
            storage_id: Some(storage_id),
        })
        .await?;
    println!(
        "live smoke inventories/reports: storage inventories count={}",
        inventories.len()
    );
    let mut inventory_ingredients: Option<poster_api_sdk::InventoryIngredients> = None;
    if let Some(first) = inventories.first() {
        inventory_ingredients = client
            .storage_get_inventory_ingredients(&GetInventoryIngredientsParams {
                storage_id: None,
                inventory_id: Some(first.inventory_id),
            })
            .await
            .ok();
    }
    if inventory_ingredients.is_none() {
        inventory_ingredients = client
            .storage_get_inventory_ingredients(&GetInventoryIngredientsParams {
                storage_id: Some(storage_id),
                inventory_id: None,
            })
            .await
            .ok();
    }
    let Some(ingredients) = inventory_ingredients else {
        return Err(PosterError::InvalidResponse {
            reason: "inventory ingredients not readable for any discovered storage".to_string(),
        });
    };
    println!(
        "live smoke inventories/reports: inventory ingredients count={} manufactures={} prepacks={}",
        ingredients.ingredients.len(),
        ingredients.manufactures.len(),
        ingredients.prepacks.len()
    );
    let per_storage = client
        .storage_get_storage_leftovers(&GetStorageLeftoversParams {
            storage_id: Some(storage_id),
            ..Default::default()
        })
        .await?;
    let per_storage_rows = per_storage
        .iter()
        .filter(|row| matches!(row, StorageLeftover::PerStorage { .. }))
        .count();
    println!(
        "live smoke inventories/reports: leftovers per-storage count={} per_storage_rows={}",
        per_storage.len(),
        per_storage_rows
    );
    let movement = client
        .storage_get_report_movement(&GetReportMovementParams {
            storage_id: Some(storage_id),
            type_: Some(1),
            ..Default::default()
        })
        .await?;
    println!(
        "live smoke inventories/reports: report movement count={}",
        movement.len()
    );
    Ok(())
}

// Serialized synthetic storage and pack lifecycle: storage create -> read ->
// list contains -> update -> read, then pack create -> read -> list contains.
// No delete operation exists for storages or packs, so both records remain
// as recorded leftovers. Prints stage outcomes and ids only.
async fn storages_packs_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let storage_name = format!("PROBE-HCA150-STORAGE-{stamp}");
    let updated_name = format!("{storage_name}-UPD");
    let pack_name = format!("PROBE-HCA150-PACK-{stamp}");
    let result = async {
        let storages = client
            .storage_get_storages(&GetStoragesParams::default())
            .await?;
        println!(
            "live smoke storages/packs: storages count={}",
            storages.len()
        );
        let storage_id = client
            .storage_create_storage(&CreateStorageParams {
                storage_name: Some(storage_name.clone()),
                storage_adress: Some("probe-scratch".into()),
            })
            .await?;
        println!("live smoke storages/packs: create storage id={storage_id}");
        let found = client
            .storage_get_storage(&GetStorageParams {
                storage_id: Some(storage_id),
            })
            .await?;
        println!(
            "live smoke storages/packs: read storage match={} name_match={} delete={:?}",
            found.storage_id == storage_id,
            found.storage_name.as_deref() == Some(storage_name.as_str()),
            found.deleted
        );
        if found.storage_id != storage_id
            || found.storage_name.as_deref() != Some(storage_name.as_str())
            || found.deleted != Some(0)
        {
            return Err(PosterError::InvalidResponse {
                reason: "storage not readable as created".to_string(),
            });
        }
        let list = client
            .storage_get_storages(&GetStoragesParams::default())
            .await?;
        println!(
            "live smoke storages/packs: list contains_created={}",
            list.iter().any(|row| row.storage_id == storage_id)
        );
        if !list.iter().any(|row| row.storage_id == storage_id) {
            return Err(PosterError::InvalidResponse {
                reason: "created storage missing from storages list".to_string(),
            });
        }
        let updated = client
            .storage_update_storage(&UpdateStorageParams {
                storage_id: Some(storage_id),
                storage_name: Some(updated_name.clone()),
                storage_adress: Some("probe-scratch-upd".into()),
            })
            .await?;
        println!("live smoke storages/packs: update storage id={updated}");
        if updated != storage_id {
            return Err(PosterError::InvalidResponse {
                reason: "update storage returned a different id".to_string(),
            });
        }
        let after = client
            .storage_get_storage(&GetStorageParams {
                storage_id: Some(storage_id),
            })
            .await?;
        println!(
            "live smoke storages/packs: read after update match={} name_match={}",
            after.storage_id == storage_id,
            after.storage_name.as_deref() == Some(updated_name.as_str())
        );
        if after.storage_id != storage_id
            || after.storage_name.as_deref() != Some(updated_name.as_str())
        {
            return Err(PosterError::InvalidResponse {
                reason: "storage not readable as updated".to_string(),
            });
        }
        let packs = client.storage_get_packs(&GetPacksParams::default()).await?;
        println!("live smoke storages/packs: packs count={}", packs.len());
        let pack_id = client
            .storage_create_pack(&CreatePackParams {
                name: Some(pack_name.clone()),
                unit: Some("kg".into()),
                count: Some(RawNumber::Raw(serde_json::json!(0.5))),
            })
            .await?;
        println!("live smoke storages/packs: create pack id={pack_id}");
        let found_pack = client
            .storage_get_pack(&GetPackParams {
                pack_id: Some(pack_id),
            })
            .await?;
        println!(
            "live smoke storages/packs: read pack match={} name_match={} unit={:?} type={:?}",
            found_pack.pack_id == pack_id,
            found_pack.name.as_deref() == Some(pack_name.as_str()),
            found_pack.unit,
            found_pack.type_
        );
        if found_pack.pack_id != pack_id
            || found_pack.name.as_deref() != Some(pack_name.as_str())
            || found_pack.unit.as_deref() != Some("kg")
            || found_pack.type_ != Some(1)
        {
            return Err(PosterError::InvalidResponse {
                reason: "pack not readable as created".to_string(),
            });
        }
        let packs = client.storage_get_packs(&GetPacksParams::default()).await?;
        println!(
            "live smoke storages/packs: packs list contains_created={}",
            packs.iter().any(|row| row.pack_id == pack_id)
        );
        if !packs.iter().any(|row| row.pack_id == pack_id) {
            return Err(PosterError::InvalidResponse {
                reason: "created pack missing from packs list".to_string(),
            });
        }
        Ok(())
    }
    .await;
    if result.is_err() {
        println!("live smoke storages/packs: records created by this run cannot be deleted; see evidence leftovers");
    }
    result
}

// Diagnostic mode (POSTER_API_SDK_LIVE_DIAG=1): one raw read against the
// fixed production origin with redirects disabled. Prints only the HTTP
// status and a count of returned items - never bodies, keys or values.
async fn diagnostic(token: &str) {
    let client = match reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
    {
        Ok(c) => c,
        Err(_) => {
            eprintln!("live smoke diagnostic failed: client setup");
            std::process::exit(1);
        }
    };
    let resp = match client
        .get("https://joinposter.com/api/menu.getCategories")
        .query(&[("format", "json"), ("token", token)])
        .send()
        .await
    {
        Ok(resp) => resp,
        Err(_) => {
            eprintln!("live smoke diagnostic failed: request failed");
            std::process::exit(1);
        }
    };
    let status = resp.status().as_u16();
    let body: serde_json::Value = match resp.json().await {
        Ok(body) => body,
        Err(_) => {
            eprintln!("live smoke diagnostic failed: invalid response");
            std::process::exit(1);
        }
    };
    let count = body
        .get("response")
        .and_then(serde_json::Value::as_array)
        .map(|items| items.len())
        .unwrap_or(0);
    println!("live smoke diagnostic: status={status} categories={count}");
}

// Serialized synthetic prepack lifecycle: create -> read -> update ->
// remove, then verify the live not-found shape (flat error 32). No
// recoverPrepack operation exists. Prints stage outcomes and ids only.
async fn prepack_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let name = format!("PROBE-HCA142-{stamp}");
    // A prepack needs a component reference; reuse the first ingredient
    // element of an existing prepack (read-only) when one exists.
    let mut reference: Option<PrepackIngredient> = None;
    if let Ok(existing) = client
        .menu_get_prepacks(&GetPrepacksParams::default())
        .await
    {
        for prepack in &existing {
            if let Some(first) = prepack.ingredients.as_ref().and_then(|items| items.first()) {
                let int_like = |key: &str| -> Option<i64> {
                    match first.get(key)? {
                        serde_json::Value::Number(n) => n.as_i64(),
                        serde_json::Value::String(v) => v.parse().ok(),
                        _ => None,
                    }
                };
                if let (Some(id), Some(kind)) =
                    (int_like("ingredient_id"), int_like("structure_type"))
                {
                    reference = Some(PrepackIngredient {
                        id: Some(id),
                        type_: Some(kind),
                        brutto: Some(1),
                        netto: Some(1),
                        lock: Some(0),
                        clear: Some(0),
                        cook: Some(0),
                        fry: Some(0),
                        stew: Some(0),
                        bake: Some(0),
                    });
                    break;
                }
            }
        }
    }
    let mut created: Option<i64> = None;
    let mut removed = false;
    let result = async {
        let id = client
            .menu_create_prepack(&CreatePrepackParams {
                product_name: Some(name.clone()),
                ingredient: Some(
                    reference
                        .as_ref()
                        .map(|r| vec![r.clone()])
                        .unwrap_or_default(),
                ),
                product_production_description: Some("PROBE".to_string()),
            })
            .await?;
        created = Some(id);
        println!("live smoke prepacks: create id={id}");
        let found = client
            .menu_get_prepack(&GetPrepackParams {
                product_id: Some(id),
                one_c: None,
            })
            .await?;
        println!(
            "live smoke prepacks: read match={}",
            found.product_id == id && found.product_name == name
        );
        let mut updated = reference.clone();
        if let Some(element) = updated.as_mut() {
            element.brutto = Some(2);
            element.netto = Some(2);
        }
        let id2 = client
            .menu_update_prepack(&UpdatePrepackParams {
                prepack_id: Some(id),
                product_name: Some(format!("{name}-UPD")),
                product_production_description: Some("PROBE-UPD".to_string()),
                ingredient: updated.as_ref().map(|r| vec![r.clone()]),
            })
            .await?;
        println!("live smoke prepacks: update id={id2}");
        let gone = client
            .menu_remove_prepack(&RemovePrepackParams { prepack_id: id })
            .await?;
        removed = true;
        println!("live smoke prepacks: remove result={gone}");
        match client
            .menu_get_prepack(&GetPrepackParams {
                product_id: Some(id),
                one_c: None,
            })
            .await
        {
            Err(PosterError::Http { code: Some(32), .. }) => {
                println!("live smoke prepacks: read after remove error=32")
            }
            other => {
                return Err(match other {
                    Ok(_) => PosterError::InvalidResponse {
                        reason: "prepack still readable after remove".to_string(),
                    },
                    Err(e) => e,
                })
            }
        }
        Ok(())
    }
    .await;
    if result.is_err() && !removed {
        if let Some(id) = created {
            let _ = client
                .menu_remove_prepack(&RemovePrepackParams { prepack_id: id })
                .await;
            println!("live smoke prepacks: best-effort cleanup attempted for created id={id}");
        }
    }
    result
}

// Serialized synthetic ingredient lifecycle: create (single) -> read ->
// update (single) -> remove, then verify the live response:false
// not-found shape. Prints stage outcomes and ids only.
async fn ingredient_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let name = format!("PROBE-HCA143-{stamp}");
    let mut created: Option<i64> = None;
    let mut removed = false;
    let result = async {
        let id = client
            .menu_create_ingredient(&CreateIngredientParams {
                ingredient_name: Some(name.clone()),
                category_id: Some(0),
                type_: Some("kg".to_string()),
                ..Default::default()
            })
            .await?;
        created = Some(id);
        println!("live smoke ingredients: create id={id}");
        let found = client
            .menu_get_ingredient(&GetIngredientParams {
                ingredient_id: Some(id),
                one_c: None,
            })
            .await?;
        println!(
            "live smoke ingredients: read found={} match={}",
            found.is_some(),
            found.as_ref().is_some_and(|i| i.ingredient_id == id)
        );
        if found.is_none() {
            return Err(PosterError::InvalidResponse {
                reason: "ingredient not readable after create".to_string(),
            });
        }
        let id2 = client
            .menu_update_ingredient(&UpdateIngredientParams {
                id: Some(id),
                ingredient_name: Some(format!("{name}-UPD")),
                category_id: Some(0),
                type_: Some("kg".to_string()),
                ..Default::default()
            })
            .await?;
        println!("live smoke ingredients: update id={id2}");
        let gone = client
            .menu_remove_ingredient(&RemoveIngredientParams { ingredient_id: id })
            .await?;
        removed = true;
        println!("live smoke ingredients: remove result={gone}");
        if client
            .menu_get_ingredient(&GetIngredientParams {
                ingredient_id: Some(id),
                one_c: None,
            })
            .await?
            .is_some()
        {
            return Err(PosterError::InvalidResponse {
                reason: "ingredient still readable after remove".to_string(),
            });
        }
        println!("live smoke ingredients: read after remove found=false");
        Ok(())
    }
    .await;
    if result.is_err() && !removed {
        if let Some(id) = created {
            let _ = client
                .menu_remove_ingredient(&RemoveIngredientParams { ingredient_id: id })
                .await;
            println!("live smoke ingredients: best-effort cleanup attempted for created id={id}");
        }
    }
    result
}

// Serialized synthetic ingredient-category lifecycle: create -> read ->
// update -> remove, then verify the live response:false not-found shape.
// Prints stage outcomes and ids only.
async fn category_ingredients_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let name = format!("PROBE-HCA144-{stamp}");
    let mut created: Option<i64> = None;
    let mut removed = false;
    // Set before the removal call so an ambiguous acknowledgement can be
    // reconciled by read-back instead of a blind second removal POST.
    let mut remove_attempted = false;
    let result = async {
        let id = client
            .menu_create_category_ingredients(&CreateCategoryIngredientsParams {
                category_name: Some(name.clone()),
            })
            .await?;
        created = Some(id);
        println!("live smoke category ingredients: create id={id}");
        let found = client
            .menu_get_category_ingredients(&GetCategoryIngredientsParams {
                category_id: Some(id),
                one_c: None,
            })
            .await?;
        println!(
            "live smoke category ingredients: read found={} match={}",
            found.is_some(),
            found
                .as_ref()
                .is_some_and(|c| c.category_id == id && c.name == name)
        );
        if found.is_none() {
            return Err(PosterError::InvalidResponse {
                reason: "ingredient category not readable after create".to_string(),
            });
        }
        let list = client
            .menu_get_categories_ingredients(&GetCategoriesIngredientsParams::default())
            .await?;
        println!(
            "live smoke category ingredients: list contains_created={}",
            list.iter().any(|c| c.category_id == id)
        );
        let id2 = client
            .menu_update_category_ingredients(&UpdateCategoryIngredientsParams {
                category_id: Some(id),
                category_name: Some(format!("{name}-UPD")),
            })
            .await?;
        println!("live smoke category ingredients: update id={id2}");
        remove_attempted = true;
        let gone = client
            .menu_remove_category_ingredients(&RemoveCategoryIngredientsParams {
                category_id: id,
                with_ingredients: Some(0),
            })
            .await?;
        removed = true;
        println!("live smoke category ingredients: remove result={gone}");
        if client
            .menu_get_category_ingredients(&GetCategoryIngredientsParams {
                category_id: Some(id),
                one_c: None,
            })
            .await?
            .is_some()
        {
            return Err(PosterError::InvalidResponse {
                reason: "ingredient category still readable after remove".to_string(),
            });
        }
        println!("live smoke category ingredients: read after remove found=false");
        Ok(())
    }
    .await;
    if result.is_err() && !removed {
        if let Some(id) = created {
            // Reconcile before any second mutation: if a removal was
            // already attempted, the record may already be gone despite an
            // ambiguous acknowledgement. Only re-remove if still readable.
            // Distinguish confirmed absence from a failed read-back: an
            // Err proves nothing, so report it as unverified and do not
            // retry the removal POST (the original result still stands).
            enum Reconcile {
                Present,
                Gone,
                Unverified,
            }
            let reconcile = if remove_attempted {
                match client
                    .menu_get_category_ingredients(&GetCategoryIngredientsParams {
                        category_id: Some(id),
                        one_c: None,
                    })
                    .await
                {
                    Ok(Some(_)) => Reconcile::Present,
                    Ok(None) => Reconcile::Gone,
                    Err(_) => Reconcile::Unverified,
                }
            } else {
                Reconcile::Present
            };
            match reconcile {
                Reconcile::Present => {
                    let _ = client
                        .menu_remove_category_ingredients(&RemoveCategoryIngredientsParams {
                            category_id: id,
                            with_ingredients: Some(0),
                        })
                        .await;
                    println!("live smoke category ingredients: best-effort cleanup attempted for created id={id}");
                }
                Reconcile::Gone => {
                    println!("live smoke category ingredients: cleanup reconciled - already gone for created id={id}");
                }
                Reconcile::Unverified => {
                    println!("live smoke category ingredients: cleanup read-back failed - removal unconfirmed for created id={id}");
                }
            }
        }
    }
    result
}

// Serialized synthetic manufacture lifecycle in an operator-supplied
// synthetic storage with quantity 1 only: create -> read -> list ->
// update -> delete, then a final read expecting error 32. Storage and
// dish ids come from the environment; nothing is created by this cycle.
async fn manufactures_cycle(client: &Client) -> Result<(), PosterError> {
    let storage_id: i64 = std::env::var("POSTER_API_SDK_LIVE_MANUFACTURE_STORAGE_ID")
        .map_err(|_| PosterError::Blocked {
            reason: "POSTER_API_SDK_LIVE_MANUFACTURE_STORAGE_ID not set".to_string(),
        })?
        .parse()
        .map_err(|_| PosterError::Blocked {
            reason: "invalid POSTER_API_SDK_LIVE_MANUFACTURE_STORAGE_ID".to_string(),
        })?;
    let dish_id: i64 = std::env::var("POSTER_API_SDK_LIVE_MANUFACTURE_DISH_ID")
        .map_err(|_| PosterError::Blocked {
            reason: "POSTER_API_SDK_LIVE_MANUFACTURE_DISH_ID not set".to_string(),
        })?
        .parse()
        .map_err(|_| PosterError::Blocked {
            reason: "invalid POSTER_API_SDK_LIVE_MANUFACTURE_DISH_ID".to_string(),
        })?;
    // Manufacture dates are datetimes on the wire.
    let today = format!("{} 12:00:00", chrono_free_today());
    let product = |num: i64| ManufactureProductInput {
        id: Some(dish_id),
        type_: Some(2),
        num: Some(num),
        ..Default::default()
    };
    let mut created: Option<i64> = None;
    let result = async {
        let id = client
            .storage_create_manufacture(&CreateManufactureParams {
                date: Some(today.clone()),
                storage_id: Some(storage_id),
                products: Some(vec![product(1)]),
            })
            .await?;
        created = Some(id);
        println!("live smoke manufactures: create id={id}");
        let found = client
            .storage_get_manufacture(&GetManufactureParams {
                manufacture_id: Some(id),
            })
            .await?;
        println!(
            "live smoke manufactures: read match={}",
            found.manufacture_id == id
        );
        if found.manufacture_id != id {
            return Err(PosterError::InvalidResponse {
                reason: "manufacture not readable as created".to_string(),
            });
        }
        let list = client
            .storage_get_manufactures(&GetManufacturesParams::default())
            .await?;
        println!(
            "live smoke manufactures: list contains_created={}",
            list.iter().any(|m| m.manufacture_id == id)
        );
        let updated = client
            .storage_update_manufacture(&UpdateManufactureParams {
                manufacture_id: Some(id),
                date: Some(today.clone()),
                storage_id: Some(storage_id),
                products: Some(vec![product(1)]),
            })
            .await?;
        println!("live smoke manufactures: update id={updated}");
        let gone = client
            .storage_delete_manufacture(&DeleteManufactureParams { manufacture_id: id })
            .await?;
        println!("live smoke manufactures: delete result={gone}");
        match client
            .storage_get_manufacture(&GetManufactureParams {
                manufacture_id: Some(id),
            })
            .await
        {
            Err(PosterError::Http { code: Some(32), .. }) => {
                println!("live smoke manufactures: read after delete error=32")
            }
            other => {
                return Err(match other {
                    Ok(_) => PosterError::InvalidResponse {
                        reason: "manufacture still readable after delete".to_string(),
                    },
                    Err(e) => e,
                })
            }
        }
        Ok(())
    }
    .await;
    if result.is_err() {
        if let Some(id) = created {
            let _ = client
                .storage_delete_manufacture(&DeleteManufactureParams { manufacture_id: id })
                .await;
            println!("live smoke manufactures: best-effort cleanup attempted for created id={id}");
        }
    }
    result
}

fn chrono_free_today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let days = secs.div_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn live_env_id(name: &str) -> Result<i64, PosterError> {
    std::env::var(name)
        .map_err(|_| PosterError::Blocked {
            reason: format!("{name} not set"),
        })
        .and_then(|v| {
            v.parse().map_err(|_| PosterError::Blocked {
                reason: format!("invalid {name}"),
            })
        })
}

fn date_at_offset(days: i64) -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (y, m, d) = civil_from_days(secs.div_euclid(86400) + days);
    format!("{y:04}-{m:02}-{d:02} 12:00:00")
}

// Serialized synthetic write-off lifecycle on a synthetic storage:
// create -> getWaste -> update -> delete, verifying the final read is
// error 32. Storage/ingredient ids default to the pre-existing synthetic
// pair used by earlier storage smoke runs and can be overridden via the
// environment. Past dates only; quantity and sum are 1 throughout.
async fn writeoffs_cycle(client: &Client) -> Result<(), PosterError> {
    let storage_id = live_env_id("POSTER_API_SDK_LIVE_WRITEOFF_STORAGE_ID")
        .ok()
        .unwrap_or(4);
    let ingredient_id = live_env_id("POSTER_API_SDK_LIVE_WRITEOFF_INGREDIENT_ID")
        .ok()
        .unwrap_or(11);
    let ingredient = |weight: i64| WriteOffIngredientInput {
        id: Some(ingredient_id),
        type_: Some(4),
        weight: Some(RawNumber::Integer(weight)),
        sum: Some(RawNumber::Integer(1)),
        ..Default::default()
    };
    let mut created: Option<i64> = None;
    let mut deleted = false;
    let result = async {
        let reasons = client
            .storage_get_waste_reasons(&GetWasteReasonsParams::default())
            .await?;
        println!(
            "live smoke write-offs: waste reasons count={}",
            reasons.len()
        );
        let non_manual = client
            .storage_get_ingredient_write_off(&GetIngredientWriteOffParams {
                storage_id: Some(storage_id),
                ..Default::default()
            })
            .await?;
        println!(
            "live smoke write-offs: ingredient write-offs count={}",
            non_manual.len()
        );
        let id = client
            .storage_create_write_off(&CreateWriteOffParams {
                write_off: WriteOffInput {
                    date: Some(date_at_offset(-2)),
                    storage_id: Some(storage_id),
                    ..Default::default()
                },
                ingredient: Some(vec![ingredient(1)]),
            })
            .await?;
        created = Some(id);
        println!("live smoke write-offs: create id={id}");
        let found = client
            .storage_get_waste(&GetWasteParams { waste_id: Some(id) })
            .await?;
        println!(
            "live smoke write-offs: read match={} storage_match={} elements={}",
            found.waste_id == id,
            found.storage_id == Some(storage_id),
            found.elements.len()
        );
        if found.waste_id != id || found.storage_id != Some(storage_id) || found.elements.len() != 1
        {
            return Err(PosterError::InvalidResponse {
                reason: "write-off not readable as created".to_string(),
            });
        }
        let wastes = client
            .storage_get_wastes(&GetWastesParams {
                date_from: Some(
                    date_at_offset(-2)
                        .split(' ')
                        .next()
                        .unwrap_or("")
                        .to_string(),
                ),
                date_to: Some(
                    date_at_offset(0)
                        .split(' ')
                        .next()
                        .unwrap_or("")
                        .to_string(),
                ),
                ..Default::default()
            })
            .await?;
        println!(
            "live smoke write-offs: wastes window contains_created={}",
            wastes.iter().any(|w| w.waste_id == id)
        );
        if !wastes.iter().any(|w| w.waste_id == id) {
            return Err(PosterError::InvalidResponse {
                reason: "created write-off missing from wastes window".to_string(),
            });
        }
        let updated = client
            .storage_update_write_off(&UpdateWriteOffParams {
                write_off: WriteOffInput {
                    id: Some(id),
                    date: Some(date_at_offset(-1)),
                    storage_id: Some(storage_id),
                    ..Default::default()
                },
                ingredient: Some(vec![ingredient(1)]),
            })
            .await?;
        println!("live smoke write-offs: update id={updated}");
        if updated != id {
            return Err(PosterError::InvalidResponse {
                reason: "update write-off returned a different id".to_string(),
            });
        }
        let after = client
            .storage_get_waste(&GetWasteParams { waste_id: Some(id) })
            .await?;
        println!(
            "live smoke write-offs: read after update match={}",
            after.waste_id == id
        );
        if after.waste_id != id {
            return Err(PosterError::InvalidResponse {
                reason: "write-off not readable as updated".to_string(),
            });
        }
        let gone = client
            .storage_delete_write_off(&DeleteWriteOffParams { write_off_id: id })
            .await?;
        if !gone {
            return Err(PosterError::InvalidResponse {
                reason: "delete write-off reported false".to_string(),
            });
        }
        deleted = true;
        println!("live smoke write-offs: delete result={gone}");
        match client
            .storage_get_waste(&GetWasteParams { waste_id: Some(id) })
            .await
        {
            Err(PosterError::Http { code: Some(32), .. }) => {
                println!("live smoke write-offs: read after delete error=32")
            }
            other => {
                return Err(match other {
                    Ok(_) => PosterError::InvalidResponse {
                        reason: "write-off still readable after delete".to_string(),
                    },
                    Err(e) => e,
                })
            }
        }
        Ok(())
    }
    .await;
    if result.is_err() && !deleted {
        if let Some(id) = created {
            let _ = client
                .storage_delete_write_off(&DeleteWriteOffParams { write_off_id: id })
                .await;
            println!("live smoke write-offs: best-effort cleanup attempted for id={id}");
        }
    }
    result
}

// Serialized synthetic supply lifecycle on a synthetic storage: create a
// synthetic supplier (no delete operation exists for suppliers, so it
// remains as a recorded leftover), then supply create -> read ->
// ingredients -> update -> delete, verifying the final read is error 32.
// Storage/ingredient ids come from the environment or are discovered
// read-only from an existing supply. Prints stage outcomes and ids only.
async fn supplies_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (storage_id, ingredient_id) = discover_supply_reference(client).await?;
    let supplier_name = format!("PROBE-HCA148-{stamp}");
    let mut supplier_id: Option<i64> = None;
    let mut supply_id: Option<i64> = None;
    let mut deleted = false;
    let result = async {
        let sid = client
            .storage_create_supplier(&CreateSupplierParams {
                supplier_name: Some(supplier_name.clone()),
                supplier_adress: Some("synthetic".to_string()),
                supplier_phone: Some("synthetic".to_string()),
                supplier_code: Some("synthetic".to_string()),
                supplier_tin: Some("synthetic".to_string()),
                supplier_comment: Some("PROBE-HCA148".to_string()),
            })
            .await?;
        supplier_id = Some(sid);
        println!("live smoke supplies: create supplier id={sid}");
        let suppliers = client.storage_get_suppliers(&GetSuppliersParams::default()).await?;
        println!(
            "live smoke supplies: suppliers contains_created={}",
            suppliers.iter().any(|s| s.supplier_id == sid)
        );
        if !suppliers.iter().any(|s| s.supplier_id == sid) {
            return Err(PosterError::InvalidResponse {
                reason: "supplier not readable after create".to_string(),
            });
        }
        let ingredient = |num: RawNumber| SupplyIngredientInput {
            id: Some(ingredient_id),
            type_: Some(4),
            num: Some(num),
            sum: Some(RawNumber::Integer(1)),
            ..Default::default()
        };
        let id = client
            .storage_create_supply(&CreateSupplyParams {
                supply: SupplyInput {
                    date: Some(date_at_offset(-2)),
                    supplier_id: Some(sid),
                    storage_id: Some(storage_id),
                    supply_comment: Some("PROBE-HCA148".to_string()),
                    ..Default::default()
                },
                ingredient: Some(vec![ingredient(RawNumber::Integer(1))]),
            })
            .await?;
        supply_id = Some(id);
        println!("live smoke supplies: create supply id={id}");
        let found = client
            .storage_get_supply(&GetSupplyParams { supply_id: Some(id) })
            .await?;
        println!(
            "live smoke supplies: read match={} supplier_match={}",
            found.supply_id == id,
            found.supplier_id == Some(sid)
        );
        if found.supply_id != id {
            return Err(PosterError::InvalidResponse {
                reason: "supply not readable as created".to_string(),
            });
        }
        let rows = client
            .storage_get_supply_ingredients(&GetSupplyIngredientsParams { supply_id: Some(id) })
            .await?;
        println!(
            "live smoke supplies: ingredients count={} contains_reference={}",
            rows.len(),
            rows.iter().any(|r| r.ingredient_id == Some(ingredient_id))
        );
        let updated = client
            .storage_update_supply(&UpdateSupplyParams {
                supply: SupplyInput {
                    supply_id: Some(id),
                    date: Some(date_at_offset(-1)),
                    supplier_id: Some(sid),
                    storage_id: Some(storage_id),
                    supply_comment: Some("PROBE-HCA148-UPD".to_string()),
                    ..Default::default()
                },
                ingredient: Some(vec![ingredient(RawNumber::Integer(1))]),
            })
            .await?;
        println!("live smoke supplies: update id={updated}");
        let after = client
            .storage_get_supply(&GetSupplyParams { supply_id: Some(id) })
            .await?;
        println!(
            "live smoke supplies: read after update comment_match={}",
            after.supply_comment.as_deref() == Some("PROBE-HCA148-UPD")
        );
        let gone = client
            .storage_delete_supply(&DeleteSupplyParams { supply_id: id })
            .await?;
        deleted = true;
        println!("live smoke supplies: delete result={gone}");
        match client
            .storage_get_supply(&GetSupplyParams { supply_id: Some(id) })
            .await
        {
            Err(PosterError::Http { code: Some(32), .. }) => {
                println!("live smoke supplies: read after delete error=32")
            }
            other => {
                return Err(match other {
                    Ok(_) => PosterError::InvalidResponse {
                        reason: "supply still readable after delete".to_string(),
                    },
                    Err(e) => e,
                })
            }
        }
        match client
            .storage_get_supply_ingredients(&GetSupplyIngredientsParams { supply_id: Some(id) })
            .await
        {
            Err(PosterError::Http { code: Some(32), .. }) => {
                println!("live smoke supplies: ingredients after delete error=32")
            }
            other => {
                return Err(match other {
                    Ok(_) => PosterError::InvalidResponse {
                        reason: "supply ingredients still readable after delete".to_string(),
                    },
                    Err(e) => e,
                })
            }
        }
        println!(
            "live smoke supplies: leftover supplier id={sid} remains (no deleteSupplier operation exists)"
        );
        Ok(())
    }
    .await;
    if result.is_err() && !deleted {
        if let Some(id) = supply_id {
            let _ = client
                .storage_delete_supply(&DeleteSupplyParams { supply_id: id })
                .await;
            println!("live smoke supplies: best-effort cleanup attempted for supply id={id}");
        }
    }
    if let Some(sid) = supplier_id {
        println!(
            "live smoke supplies: leftover supplier id={sid} (undeletable, no deleteSupplier operation)"
        );
    }
    result
}

async fn discover_supply_reference(client: &Client) -> Result<(i64, i64), PosterError> {
    let storage_id = live_env_id("POSTER_API_SDK_LIVE_SUPPLY_STORAGE_ID").ok();
    let ingredient_id = live_env_id("POSTER_API_SDK_LIVE_SUPPLY_INGREDIENT_ID").ok();
    if let (Some(s), Some(i)) = (storage_id, ingredient_id) {
        return Ok((s, i));
    }
    let supplies = client
        .storage_get_supplies(&GetSuppliesParams {
            limit: Some(20),
            ..Default::default()
        })
        .await?;
    for row in &supplies {
        if storage_id.is_none() && row.storage_id.is_none() {
            continue;
        }
        if let Ok(detail) = client
            .storage_get_supply(&GetSupplyParams {
                supply_id: Some(row.supply_id),
            })
            .await
        {
            let found = detail
                .ingredients
                .iter()
                .find(|ing| ing.type_ == Some(4))
                .or_else(|| detail.ingredients.first())
                .and_then(|ing| ing.ingredient_id);
            if let (Some(s), Some(i)) = (
                storage_id.or(detail.storage_id).or(row.storage_id),
                ingredient_id.or(found),
            ) {
                return Ok((s, i));
            }
        }
    }
    Err(PosterError::Blocked {
        reason: "no supply reference available: set POSTER_API_SDK_LIVE_SUPPLY_STORAGE_ID and POSTER_API_SDK_LIVE_SUPPLY_INGREDIENT_ID or leave a readable supply".to_string(),
    })
}

async fn moves_cycle(client: &Client) -> Result<(), PosterError> {
    let from_storage = live_env_id("POSTER_API_SDK_LIVE_MOVE_FROM_STORAGE_ID")?;
    let to_storage = live_env_id("POSTER_API_SDK_LIVE_MOVE_TO_STORAGE_ID")?;
    let ingredient_id = live_env_id("POSTER_API_SDK_LIVE_MOVE_INGREDIENT_ID")?;
    if from_storage == to_storage {
        return Err(PosterError::Blocked {
            reason: "move source and destination storages must differ".to_string(),
        });
    }
    let ingredient = |num: RawNumber| MovingIngredientInput {
        id: Some(ingredient_id),
        type_: Some(4),
        num: Some(num),
        sum: Some(RawNumber::Integer(1)),
        ..Default::default()
    };
    let mut created: Option<i64> = None;
    let result = async {
        let id = client
            .storage_create_moving(&CreateMovingParams {
                moving: MovingInput {
                    date: Some(date_at_offset(0)),
                    from_storage: Some(from_storage),
                    to_storage: Some(to_storage),
                    comment: Some("PROBE-HCA147".to_string()),
                    ..Default::default()
                },
                ingredient: Some(vec![ingredient(RawNumber::Integer(1))]),
            })
            .await?;
        created = Some(id);
        println!("live smoke moves: create id={id}");
        let found = client
            .storage_get_move(&GetMoveParams {
                move_id: Some(id),
                ..Default::default()
            })
            .await?;
        let match_read = found.iter().any(|m| m.moving_id == id);
        println!(
            "live smoke moves: read match={match_read} count={}",
            found.len()
        );
        if !match_read {
            return Err(PosterError::InvalidResponse {
                reason: "move not readable as created".to_string(),
            });
        }
        let list = client.storage_get_moves(&GetMovesParams::default()).await?;
        println!(
            "live smoke moves: list contains_created={}",
            list.iter().any(|m| m.moving_id == id)
        );
        let updated = client
            .storage_update_moving(&UpdateMovingParams {
                moving: MovingInput {
                    moving_id: Some(id),
                    date: Some(date_at_offset(1)),
                    from_storage: Some(from_storage),
                    to_storage: Some(to_storage),
                    ..Default::default()
                },
                ingredient: Some(vec![ingredient(RawNumber::Integer(1))]),
            })
            .await?;
        println!("live smoke moves: update id={updated}");
        let after = client
            .storage_get_move(&GetMoveParams {
                move_id: Some(id),
                ..Default::default()
            })
            .await?;
        println!(
            "live smoke moves: read after update match={}",
            after.iter().any(|m| m.moving_id == id)
        );
        let gone = client
            .storage_delete_moving(&DeleteMovingParams { moving_id: id })
            .await?;
        println!("live smoke moves: delete result={gone}");
        match client
            .storage_get_move(&GetMoveParams {
                move_id: Some(id),
                ..Default::default()
            })
            .await
        {
            Err(PosterError::Http { code: Some(32), .. }) => {
                println!("live smoke moves: read after delete error=32")
            }
            other => {
                return Err(match other {
                    Ok(_) => PosterError::InvalidResponse {
                        reason: "move still readable after delete".to_string(),
                    },
                    Err(e) => e,
                })
            }
        }
        Ok(())
    }
    .await;
    if result.is_err() {
        if let Some(id) = created {
            let _ = client
                .storage_delete_moving(&DeleteMovingParams { moving_id: id })
                .await;
            println!("live smoke moves: best-effort cleanup attempted for created id={id}");
        }
    }
    result
}

// Serialized synthetic client lifecycle: create -> read -> update ->
// balance probes in net-zero pairs -> set 1C id -> remove. Prints stage
// outcomes and ids only; no payloads or customer data.
// Read-only sample: accumulations, feedbacks stats and prizes in order.
// Prints counts only; no record fields are printed.
async fn clients_ewallet_feedbacks_readonly(client: &Client) -> Result<(), PosterError> {
    let accumulations = client
        .clients_get_clients_accumulations(&GetClientsAccumulationsParams {
            num: Some(5),
            offset: Some(0),
        })
        .await?;
    println!(
        "live smoke clients ewallet/feedbacks: accumulations count={}",
        accumulations.len()
    );
    let stats = client
        .clients_get_feedbacks_stats(&GetFeedbacksStatsParams::default())
        .await?;
    println!(
        "live smoke clients ewallet/feedbacks: feedbacks stats count present={} average_rating present={}",
        stats.count.is_some(),
        stats.average_rating.is_some()
    );
    let prizes = client
        .clients_get_clients_prizes(&GetClientsPrizesParams::default())
        .await?;
    println!(
        "live smoke clients ewallet/feedbacks: prizes count={}",
        prizes.len()
    );
    Ok(())
}

async fn clients_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let name = format!("PROBE-HCA153-{stamp}");
    // The group id is required to create a client; reuse the group of a
    // single sampled record (id only, no customer fields are used).
    let sample = client
        .clients_get_clients(&GetClientsParams {
            num: Some(100),
            ..Default::default()
        })
        .await?;
    // Prefer a points-based group so the bonus pair can run; fall back to
    // any group with an id (bonus pair is then skipped, not forced).
    let Some(group_id) = sample
        .iter()
        .find(|c| c.loyalty_type == Some(1))
        .and_then(|c| c.client_groups_id)
        .or_else(|| sample.first().and_then(|c| c.client_groups_id))
    else {
        return Err(PosterError::Blocked {
            reason: "no client group id available from a sample read".to_string(),
        });
    };
    let mut created: Option<i64> = None;
    let mut removed = false;
    let result = async {
        let id = client
            .clients_create_client(&CreateClientParams {
                client_name: Some(name.clone()),
                client_groups_id_client: Some(group_id),
                client_sex: Some(0),
                ..Default::default()
            })
            .await?;
        created = Some(id);
        println!("live smoke clients: create id={id}");
        let found = client
            .clients_get_client(&GetClientParams {
                client_id: Some(id),
                ..Default::default()
            })
            .await?;
        let record = found.iter().find(|c| c.client_id == id);
        println!("live smoke clients: read present={}", record.is_some());
        let loyalty_type = record.and_then(|c| c.loyalty_type);
        if record.is_none() {
            return Err(PosterError::InvalidResponse {
                reason: "created client not readable".to_string(),
            });
        }
        let updated_comment = format!("{name}-UPD");
        assert_eq!(
            client
                .clients_update_client(&UpdateClientParams {
                    client_id: Some(id),
                    comment: Some(updated_comment.clone()),
                    ..Default::default()
                })
                .await?,
            id
        );
        let found = client
            .clients_get_client(&GetClientParams {
                client_id: Some(id),
                ..Default::default()
            })
            .await?;
        let comment_match = found
            .iter()
            .find(|c| c.client_id == id)
            .and_then(|c| c.comment.as_deref())
            == Some(updated_comment.as_str());
        println!("live smoke clients: update comment_match={comment_match}");
        if !comment_match {
            return Err(PosterError::InvalidResponse {
                reason: "client comment not updated".to_string(),
            });
        }
        // Bonus only applies to points-based (loyalty_type 1) clients.
        if loyalty_type == Some(1) {
            assert!(client
                .clients_change_client_bonus(&ChangeClientBonusParams {
                    client_id: id,
                    count: 1,
                    block_webhook: None,
                })
                .await
                .is_ok());
            assert!(client
                .clients_change_client_bonus(&ChangeClientBonusParams {
                    client_id: id,
                    count: -1,
                    block_webhook: None,
                })
                .await
                .is_ok());
            println!("live smoke clients: bonus net-zero pair ok");
        } else {
            println!("live smoke clients: bonus pair skipped loyalty_type={loyalty_type:?}");
        }
        assert!(client
            .clients_change_client_payed_sum(&ChangeClientPayedSumParams {
                client_id: id,
                count: 100,
                block_webhook: None,
            })
            .await
            .is_ok());
        assert!(client
            .clients_change_client_payed_sum(&ChangeClientPayedSumParams {
                client_id: id,
                count: -100,
                block_webhook: None,
            })
            .await
            .is_ok());
        println!("live smoke clients: payed-sum net-zero pair ok");
        assert!(
            client
                .clients_set_1c_client_id(&Set1cClientIdParams {
                    entries: vec![Set1cClientIdEntry {
                        client_id: id,
                        id_1c: format!("PROBE-HCA153-{stamp}"),
                    }],
                })
                .await?
        );
        println!("live smoke clients: set1c ok");
        assert!(
            client
                .clients_remove_client(&RemoveClientParams { client_id: id })
                .await?
        );
        removed = true;
        println!("live smoke clients: remove ok");
        match client
            .clients_get_client(&GetClientParams {
                client_id: Some(id),
                ..Default::default()
            })
            .await
        {
            Ok(items) => {
                let present = items.iter().any(|c| c.client_id == id);
                println!("live smoke clients: read after remove present={present}");
                if present {
                    return Err(PosterError::InvalidResponse {
                        reason: "client still readable after remove".to_string(),
                    });
                }
            }
            Err(e @ PosterError::Http { .. }) => {
                println!(
                    "live smoke clients: read after remove error={}",
                    classify_failure(&e)
                );
            }
            Err(e) => return Err(e),
        }
        Ok(())
    }
    .await;
    if result.is_err() && !removed {
        if let Some(id) = created {
            let _ = client
                .clients_remove_client(&RemoveClientParams { client_id: id })
                .await;
            println!("live smoke clients: best-effort cleanup attempted for created id={id}");
        }
    }
    result
}

// Serialized synthetic group + loyalty-rule lifecycle: create group ->
// read group/list -> update group -> create loyalty rule -> read rules ->
// update rule -> remove rule -> remove group, verifying the final group
// read is flat error 32. Prints stage outcomes and ids only.
async fn clients_groups_loyalty_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let name = format!("PROBE-HCA154-{stamp}");
    let promotions = client
        .clients_get_promotions(&GetPromotionsParams::default())
        .await?;
    println!(
        "live smoke clients groups/loyalty: promotions count={}",
        promotions.len()
    );
    let mut group_id: Option<i64> = None;
    let mut rule_id: Option<i64> = None;
    let mut group_removed = false;
    let mut rule_removed = false;
    let result = async {
        let id = client
            .clients_create_group(&CreateGroupParams {
                client_groups_name: Some(name.clone()),
                loyalty_type: Some(1),
                client_groups_discount: Some(0),
                birthday_bonus: Some(0),
                use_ewallet: Some(1),
            })
            .await?;
        group_id = Some(id);
        println!("live smoke clients groups/loyalty: create group id={id}");
        let found = client
            .clients_get_group(&GetGroupParams { group_id: Some(id) })
            .await?;
        println!(
            "live smoke clients groups/loyalty: read group match={}",
            found.client_groups_id == id
                && found.client_groups_name.as_deref() == Some(name.as_str())
        );
        if found.client_groups_id != id {
            return Err(PosterError::InvalidResponse {
                reason: "created group not readable".to_string(),
            });
        }
        let groups = client.clients_get_groups(&GetGroupsParams).await?;
        println!(
            "live smoke clients groups/loyalty: list contains_created={}",
            groups.iter().any(|g| g.client_groups_id == id)
        );
        let updated_name = format!("{name}-UPD");
        assert_eq!(
            client
                .clients_update_group(&UpdateGroupParams {
                    client_groups_id: Some(id),
                    client_groups_name: Some(updated_name.clone()),
                    loyalty_type: Some(1),
                    client_groups_discount: Some(0),
                    ..Default::default()
                })
                .await?,
            id
        );
        let found = client
            .clients_get_group(&GetGroupParams { group_id: Some(id) })
            .await?;
        println!(
            "live smoke clients groups/loyalty: update name_match={}",
            found.client_groups_name.as_deref() == Some(updated_name.as_str())
        );
        if found.client_groups_name.as_deref() != Some(updated_name.as_str()) {
            return Err(PosterError::InvalidResponse {
                reason: "group name not updated".to_string(),
            });
        }
        let ids = client
            .clients_create_loyalty_rules(&CreateLoyaltyRulesParams {
                rules: vec![CreateLoyaltyRuleInput {
                    loyalty_type: Some(1),
                    value: Some(1000),
                    group_id: Some(id),
                }],
            })
            .await?;
        let rid = *ids.first().ok_or_else(|| PosterError::InvalidResponse {
            reason: "createLoyaltyRules returned no ids".to_string(),
        })?;
        rule_id = Some(rid);
        println!(
            "live smoke clients groups/loyalty: create loyalty rule id={rid} count={}",
            ids.len()
        );
        let rules = client
            .clients_get_loyalty_rules(&GetLoyaltyRulesParams {
                loyalty_type: Some(1),
            })
            .await?;
        println!(
            "live smoke clients groups/loyalty: rules contains_created={}",
            rules
                .iter()
                .any(|r| r.rule_id == rid && r.group_id == Some(id))
        );
        if !rules.iter().any(|r| r.rule_id == rid) {
            return Err(PosterError::InvalidResponse {
                reason: "created loyalty rule not readable".to_string(),
            });
        }
        assert!(
            client
                .clients_update_loyalty_rules(&UpdateLoyaltyRulesParams {
                    rules: vec![UpdateLoyaltyRuleInput {
                        rule_id: Some(rid),
                        value: Some(1200),
                        group_id: Some(id)
                    }],
                })
                .await?
        );
        let rules = client
            .clients_get_loyalty_rules(&GetLoyaltyRulesParams {
                loyalty_type: Some(1),
            })
            .await?;
        let updated = rules.iter().find(|r| r.rule_id == rid);
        println!(
            "live smoke clients groups/loyalty: update rule value_match={}",
            updated.is_some_and(|r| r.value == Some(RawNumber::Integer(1200)))
        );
        if !updated.is_some_and(|r| r.value == Some(RawNumber::Integer(1200))) {
            return Err(PosterError::InvalidResponse {
                reason: "loyalty rule value not updated".to_string(),
            });
        }
        assert!(
            client
                .clients_remove_loyalty_rules(&RemoveLoyaltyRulesParams {
                    rule_ids: vec![rid]
                })
                .await?
        );
        rule_removed = true;
        let rules = client
            .clients_get_loyalty_rules(&GetLoyaltyRulesParams {
                loyalty_type: Some(1),
            })
            .await?;
        println!(
            "live smoke clients groups/loyalty: remove rule present={}",
            rules.iter().any(|r| r.rule_id == rid)
        );
        if rules.iter().any(|r| r.rule_id == rid) {
            return Err(PosterError::InvalidResponse {
                reason: "loyalty rule still readable after remove".to_string(),
            });
        }
        assert!(
            client
                .clients_remove_group(&RemoveGroupParams { group_id: id })
                .await?
        );
        group_removed = true;
        println!("live smoke clients groups/loyalty: remove group ok");
        match client
            .clients_get_group(&GetGroupParams { group_id: Some(id) })
            .await
        {
            Err(PosterError::Http { code: Some(32), .. }) => {
                println!("live smoke clients groups/loyalty: read after remove error=32")
            }
            other => {
                return Err(match other {
                    Ok(_) => PosterError::InvalidResponse {
                        reason: "group still readable after remove".to_string(),
                    },
                    Err(e) => e,
                })
            }
        }
        Ok(())
    }
    .await;
    if result.is_err() {
        if !rule_removed {
            if let Some(rid) = rule_id {
                let _ = client
                    .clients_remove_loyalty_rules(&RemoveLoyaltyRulesParams {
                        rule_ids: vec![rid],
                    })
                    .await;
                println!("live smoke clients groups/loyalty: best-effort cleanup attempted for loyalty rule id={rid}");
            }
        }
        if !group_removed {
            if let Some(id) = group_id {
                let _ = client
                    .clients_remove_group(&RemoveGroupParams { group_id: id })
                    .await;
                println!("live smoke clients groups/loyalty: best-effort cleanup attempted for group id={id}");
            }
        }
    }
    result
}

// Serialized synthetic incoming-order lifecycle: create -> read back.
// There is no delete/close operation for incoming orders, so the created
// record is an unavoidable leftover and is registered explicitly.
async fn incoming_orders_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let comment = format!("PROBE-HCA156-{stamp}");
    let created = client
        .incoming_orders_create_incoming_order(&CreateIncomingOrderParams {
            spot_id: 1,
            phone: Some("+380501000003".to_string()),
            service_mode: Some(2),
            comment: Some(comment.clone()),
            products: Some(vec![IncomingOrderProductInput {
                product_id: 1,
                count: 1,
                ..Default::default()
            }]),
            ..Default::default()
        })
        .await?;
    let id = created.incoming_order_id;
    println!(
        "live smoke incoming orders: create id={id} status_present={} type_present={} spot_present={}",
        created.status.is_some(),
        created.type_.is_some(),
        created.spot_id.is_some()
    );
    let found = client
        .incoming_orders_get_incoming_order(&GetIncomingOrderParams {
            incoming_order_id: Some(id),
            timezone: None,
        })
        .await?;
    println!(
        "live smoke incoming orders: read match={} status={:?}",
        found.incoming_order_id == id,
        found.status
    );
    if found.incoming_order_id != id {
        return Err(PosterError::InvalidResponse {
            reason: "created incoming order not readable as created".to_string(),
        });
    }
    let list = client
        .incoming_orders_get_incoming_orders(&GetIncomingOrdersParams {
            status: Some(found.status.unwrap_or(0)),
            ..Default::default()
        })
        .await?;
    println!(
        "live smoke incoming orders: list contains_created={} count={}",
        list.iter().any(|o| o.incoming_order_id == id),
        list.len()
    );
    println!(
        "live smoke incoming orders: leftover incoming order id={id} remains (no delete/close operation exists)"
    );
    Ok(())
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp as i64 + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn last_sunday_epoch_utc(year: i64, month: u32) -> i64 {
    let (next_y, next_m) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let days = days_from_civil(next_y, next_m, 1) - 1;
    // 1970-01-01 was a Thursday; weekday 0 = Sunday.
    let weekday = (days + 4).rem_euclid(7);
    days - weekday
}

fn kyiv_offset_hours(epoch: i64) -> i64 {
    let (year, _, _) = civil_from_days(epoch.div_euclid(86400));
    let start = last_sunday_epoch_utc(year, 3) * 86400 + 3600;
    let end = last_sunday_epoch_utc(year, 10) * 86400 + 3600;
    if epoch >= start && epoch < end {
        3
    } else {
        2
    }
}

fn format_kyiv(epoch: i64) -> String {
    let local = epoch + kyiv_offset_hours(epoch) * 3600;
    let (y, m, d) = civil_from_days(local.div_euclid(86400));
    let secs = local.rem_euclid(86400);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}",
        secs / 3600,
        (secs % 3600) / 60
    )
}

async fn finance_cash_shifts_cycle(client: &Client) -> Result<(), PosterError> {
    let spot_id = live_env_id("POSTER_API_SDK_LIVE_FINANCE_SPOT_ID")?;
    let user_id = live_env_id("POSTER_API_SDK_LIVE_FINANCE_USER_ID")?;
    let category_id = live_env_id("POSTER_API_SDK_LIVE_FINANCE_CATEGORY_ID")?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    // Opening inside the previous shift's period is rejected; refuse to
    // mutate until the latest recorded close is comfortably in the past.
    let latest_close = client
        .finance_get_cash_shifts(&GetCashShiftsParams::default())
        .await?
        .into_iter()
        .filter_map(|shift| shift.timeend)
        .map(|end| {
            if end > 1_000_000_000_000 {
                end / 1000
            } else {
                end
            }
        })
        .max();
    if let Some(close) = latest_close {
        if close + 420 > now {
            return Err(PosterError::Blocked {
                reason: "previous cash shift closed too recently for a strictly-inside period"
                    .to_string(),
            });
        }
    }
    let open_epoch = now - 6 * 60;
    let tx_epoch = open_epoch + 60;
    let close_epoch = now - 2 * 60;
    let mut shift_id: Option<i64> = None;
    let result = async {
        let opened = client
            .finance_open_cash_shift(&OpenCashShiftParams {
                spot_id,
                user_id,
                amount: RawNumber::Integer(100),
                time: format_kyiv(open_epoch),
                is_fiscal: None,
            })
            .await?;
        shift_id = Some(opened);
        println!("live smoke finance cash shifts: open id={opened}");
        let tx_id = client
            .finance_create_cash_shift_transaction(&CreateCashShiftTransactionParams {
                cash_shift_id: opened,
                type_id: 2,
                category_id,
                user_id,
                amount: RawNumber::Integer(1),
                time: format_kyiv(tx_epoch),
                is_fiscal: None,
                comment: Some("PROBE-HCA157".into()),
            })
            .await?;
        println!("live smoke finance cash shifts: create transaction id={tx_id}");
        let found = client
            .finance_get_cash_shift_transaction(&GetCashShiftTransactionParams {
                cash_shift_transaction_id: tx_id,
            })
            .await?;
        println!(
            "live smoke finance cash shifts: read transaction match={} shift_match={}",
            found.shift_tr_id == tx_id,
            found.shift_id == Some(opened)
        );
        let rows = client
            .finance_get_cash_shift_transactions(&GetCashShiftTransactionsParams {
                shift_id: opened,
            })
            .await?;
        println!(
            "live smoke finance cash shifts: list contains_created={} count={}",
            rows.iter().any(|r| r.shift_tr_id == tx_id),
            rows.len()
        );
        let closed = client
            .finance_close_cash_shift(&CloseCashShiftParams {
                cash_shift_id: opened,
                user_id,
                amount: RawNumber::Integer(101),
                time: format_kyiv(close_epoch),
                is_fiscal: None,
                comment: Some("PROBE-HCA157".into()),
            })
            .await?;
        println!("live smoke finance cash shifts: close result={closed}");
        let shift = client
            .finance_get_cash_shift(&GetCashShiftParams {
                cash_shift_id: opened,
            })
            .await?;
        println!(
            "live smoke finance cash shifts: read shift match={} closed={}",
            shift.cash_shift_id == opened,
            shift.timeend.is_some()
        );
        Ok(())
    }
    .await;
    if result.is_err() {
        if let Some(id) = shift_id {
            let cleanup = client
                .finance_close_cash_shift(&CloseCashShiftParams {
                    cash_shift_id: id,
                    user_id,
                    amount: RawNumber::Integer(101),
                    time: format_kyiv(now - 60),
                    is_fiscal: None,
                    comment: Some("PROBE-HCA157-CLEANUP".into()),
                })
                .await;
            println!(
                "live smoke finance cash shifts: best-effort cleanup close for shift id={id} ok={}",
                cleanup.is_ok()
            );
        }
    }
    result
}

async fn finance_transactions_cycle(client: &Client) -> Result<(), PosterError> {
    let account_id = live_env_id("POSTER_API_SDK_LIVE_FINANCE_ACCOUNT_ID")?;
    let category_id = live_env_id("POSTER_API_SDK_LIVE_FINANCE_CATEGORY_ID")?;
    let user_id = std::env::var("POSTER_API_SDK_LIVE_FINANCE_USER_ID")
        .ok()
        .and_then(|v| v.parse().ok());
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let stamp = now;
    let created_id = client
        .finance_create_transactions(&CreateTransactionsParams {
            id: None,
            type_: 1,
            category: category_id.to_string(),
            user_id,
            date: Some(format!("{}:00", format_kyiv(now))),
            comment: Some(format!("PROBE-HCA158-{stamp}")),
            agreement_date: None,
            amount_from: None,
            account_from: None,
            amount_to: RawNumber::Integer(100),
            account_to: account_id.to_string(),
        })
        .await?;
    println!("live smoke finance transactions: create id={created_id}");
    let found = client
        .finance_get_transaction(&GetTransactionParams {
            transaction_id: Some(created_id),
        })
        .await?;
    println!(
        "live smoke finance transactions: read match={} amount_is_integer={}",
        found.transaction_id == created_id,
        matches!(found.amount, Some(RawNumber::Integer(_)))
    );
    let rows = client
        .finance_get_transactions(&GetTransactionsParams {
            account_id: Some(account_id),
            ..Default::default()
        })
        .await?;
    println!(
        "live smoke finance transactions: list contains_created={} count={}",
        rows.iter().any(|r| r.transaction_id == created_id),
        rows.len()
    );
    // Update is replace-in-place: re-state the full create facts, not a
    // partial patch, or the server rejects the write.
    let updated_id = client
        .finance_update_transactions(&UpdateTransactionsParams {
            transaction_id: created_id,
            type_: Some(1),
            category: Some(category_id.to_string()),
            user_id,
            date: Some(format!("{}:00", format_kyiv(now))),
            comment: Some(format!("PROBE-HCA158-{stamp}-UPD")),
            agreement_date: None,
            amount_from: None,
            account_from: None,
            amount_to: Some(RawNumber::Integer(101)),
            account_to: Some(account_id.to_string()),
        })
        .await?;
    println!("live smoke finance transactions: update id={updated_id}");
    let reread = client
        .finance_get_transaction(&GetTransactionParams {
            transaction_id: Some(created_id),
        })
        .await?;
    println!(
        "live smoke finance transactions: reread match={} updated_id_match={}",
        reread.transaction_id == created_id,
        updated_id == created_id
    );
    Ok(())
}

// Serialized synthetic tax lifecycle: create -> read -> update -> read ->
// remove, with best-effort cleanup of the created tax on failure.
// Prints stage outcomes and ids only.
async fn finance_taxes_cycle(client: &Client) -> Result<(), PosterError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let before = client.finance_get_taxes(&GetTaxesParams).await?;
    println!(
        "live smoke finance taxes: existing taxes count={}",
        before.len()
    );
    let name = format!("PROBE-HCA160-{stamp}");
    let mut created: Option<i64> = None;
    let mut removed = false;
    let result = async {
        let id = client
            .finance_create_tax(&CreateTaxParams {
                name: name.clone(),
                value: RawNumber::Integer(20),
                type_: 3,
                fiscal: Some(0),
                fiscal_program: None,
            })
            .await?;
        created = Some(id);
        println!("live smoke finance taxes: create id={id}");
        let read_back = client.finance_get_tax(&GetTaxParams { tax_id: id }).await?;
        println!(
            "live smoke finance taxes: read id={} match={} value={:?}",
            read_back.tax_id,
            read_back.tax_id == id,
            read_back.tax_value
        );
        let updated_id = client
            .finance_update_tax(&UpdateTaxParams {
                tax_id: id,
                name: format!("{name}-UPDATED"),
                value: RawNumber::Integer(21),
                type_: 3,
                fiscal: Some(0),
                fiscal_program: None,
            })
            .await?;
        println!("live smoke finance taxes: update id={updated_id}");
        let after_update = client.finance_get_tax(&GetTaxParams { tax_id: id }).await?;
        println!(
            "live smoke finance taxes: read after update id={} value={:?}",
            after_update.tax_id, after_update.tax_value
        );
        let gone = client
            .finance_remove_tax(&RemoveTaxParams { tax_id: id })
            .await?;
        removed = true;
        println!("live smoke finance taxes: remove result={gone}");
        let after = client.finance_get_taxes(&GetTaxesParams).await?;
        println!(
            "live smoke finance taxes: list after remove count={} contains_created={}",
            after.len(),
            after.iter().any(|tax| tax.tax_id == id)
        );
        Ok(())
    }
    .await;
    if result.is_err() && !removed {
        if let Some(id) = created {
            let _ = client
                .finance_remove_tax(&RemoveTaxParams { tax_id: id })
                .await;
            println!("live smoke finance taxes: best-effort cleanup attempted for created id={id}");
        }
    }
    result
}
async fn dash_readonly(client: &Client) -> Result<(), PosterError> {
    let transactions = client
        .dash_get_transactions(&GetDashTransactionsParams::default())
        .await?;
    println!("live smoke dash: transactions count={}", transactions.len());
    if let Some(first) = transactions.first() {
        let transaction_id = first.transaction_id.clone();
        let single = client
            .dash_get_transaction(&GetDashTransactionParams {
                transaction_id: transaction_id.clone(),
                ..Default::default()
            })
            .await?;
        println!("live smoke dash: getTransaction count={}", single.len());
        let products = client
            .dash_get_transaction_products(&GetDashTransactionProductsParams {
                transaction_id: transaction_id.clone(),
            })
            .await?;
        println!(
            "live smoke dash: transaction products count={}",
            products.len()
        );
        let multi = client
            .dash_get_transactions_products(&GetDashTransactionsProductsParams {
                transactions_id: transaction_id.clone(),
            })
            .await?;
        println!(
            "live smoke dash: transactions products count={}",
            multi.len()
        );
        let history = client
            .dash_get_transaction_history(&GetDashTransactionHistoryParams {
                transaction_id: transaction_id.clone(),
            })
            .await?;
        println!(
            "live smoke dash: transaction history count={}",
            history.len()
        );
        let writeoffs = client
            .dash_get_transaction_writeoffs(&GetDashTransactionWriteoffsParams { transaction_id })
            .await?;
        println!(
            "live smoke dash: transaction writeoffs count={}",
            writeoffs.len()
        );
    } else {
        println!("live smoke dash: no transaction discovered; dependent reads skipped");
    }
    match client
        .dash_get_analytics(&GetDashAnalyticsParams::default())
        .await?
    {
        DashAnalytics::Summary(summary) => println!(
            "live smoke dash: analytics shape=summary data_len={} hourly_len={} weekday_len={}",
            summary.data.len(),
            summary.data_hourly.len(),
            summary.data_weekday.len()
        ),
        DashAnalytics::Rows(rows) => {
            println!("live smoke dash: analytics shape=rows count={}", rows.len())
        }
    }
    match client
        .dash_get_analytics(&GetDashAnalyticsParams {
            type_: Some("waiters".into()),
            ..Default::default()
        })
        .await?
    {
        DashAnalytics::Summary(summary) => println!(
            "live smoke dash: analytics waiters shape=summary data_len={}",
            summary.data.len()
        ),
        DashAnalytics::Rows(rows) => println!(
            "live smoke dash: analytics waiters shape=rows count={}",
            rows.len()
        ),
    }
    let products_sales = client
        .dash_get_products_sales(&GetDashProductsSalesParams::default())
        .await?;
    println!(
        "live smoke dash: products sales count={}",
        products_sales.len()
    );
    let categories_sales = client
        .dash_get_categories_sales(&GetDashCategoriesSalesParams::default())
        .await?;
    println!(
        "live smoke dash: categories sales count={}",
        categories_sales.len()
    );
    let clients_sales = client
        .dash_get_clients_sales(&GetDashClientsSalesParams::default())
        .await?;
    println!(
        "live smoke dash: clients sales count={}",
        clients_sales.len()
    );
    let waiters_sales = client
        .dash_get_waiters_sales(&GetDashWaitersSalesParams::default())
        .await?;
    println!(
        "live smoke dash: waiters sales count={}",
        waiters_sales.len()
    );
    let spots_sales = client
        .dash_get_spots_sales(&GetDashSpotsSalesParams::default())
        .await?;
    println!(
        "live smoke dash: spots sales revenue present={} profit present={} clients present={}",
        spots_sales.revenue.is_some(),
        spots_sales.profit.is_some(),
        spots_sales.clients.is_some()
    );
    let payments = client
        .dash_get_payments_report(&GetDashPaymentsReportParams::default())
        .await?;
    println!(
        "live smoke dash: payments report days={} total present={}",
        payments.days.len(),
        payments.total.is_some()
    );
    Ok(())
}

async fn spots_franchise_readonly(client: &Client) -> Result<(), PosterError> {
    let spots = client.spots_get_spots(&GetSpotsParams).await?;
    println!("live smoke spots: spots count={}", spots.len());
    if let Some(first) = spots.first() {
        let spot_id = first.spot_id;
        let single = client.spots_get_spot(&GetSpotParams { spot_id }).await?;
        println!(
            "live smoke spots: getSpot match={}",
            single.spot_id == spot_id
        );
        let tables = client
            .spots_get_table_hall_tables(&GetTableHallTablesParams {
                spot_id: Some(spot_id),
                ..Default::default()
            })
            .await?;
        println!("live smoke spots: tables for spot count={}", tables.len());
    }
    let halls = client
        .spots_get_spot_tables_halls(&GetSpotTablesHallsParams)
        .await?;
    println!("live smoke spots: halls count={}", halls.len());
    if let Some(hall_id) = halls.first().and_then(|hall| hall.hall_id) {
        let tables = client
            .spots_get_table_hall_tables(&GetTableHallTablesParams {
                hall_id: Some(hall_id.to_string()),
                ..Default::default()
            })
            .await?;
        println!("live smoke spots: tables for hall count={}", tables.len());
    }
    let franchise_spots = client.franchise_get_spots(&GetFranchiseSpotsParams).await?;
    println!(
        "live smoke franchise: franchise spots count={}",
        franchise_spots.len()
    );
    Ok(())
}
