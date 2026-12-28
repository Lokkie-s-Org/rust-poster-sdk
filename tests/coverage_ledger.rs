use std::collections::BTreeSet;

#[test]
fn ledger_accounts_for_all_208_operations_exactly_once() {
    let ledger = include_str!("../docs/coverage-ledger.md");
    let rows: Vec<&str> = ledger.lines().filter(|l| l.starts_with("| `")).collect();
    assert_eq!(rows.len(), 208, "expected one row per mapped operation");
    // Operation IDs in the ledger must be unique - a duplicate cannot
    // hide a missing operation. (API contract descriptions are based on
    // the official Poster Web API documentation; see docs/coverage-ledger.md.)
    let ledger_ids: BTreeSet<String> = rows
        .iter()
        .filter_map(|r| {
            r.split('|')
                .nth(1)
                .map(|c| c.trim().trim_matches('`').to_string())
        })
        .collect();
    assert_eq!(ledger_ids.len(), 208, "duplicate operation IDs in ledger");
    // The ledger is self-contained in this crate: row count, uniqueness,
    // the implemented/blocked split and per-operation status are asserted
    // below against the ledger itself.
    let implemented: Vec<&str> = rows
        .iter()
        .copied()
        .filter(|r| r.contains("| implemented |"))
        .collect();
    assert_eq!(implemented.len(), 177);
    for op in [
        "application.setEntityExtras",
        "application.deleteEntityExtras",
        "menu.getCategories",
        "menu.getCategory",
        "menu.createCategory",
        "menu.updateCategory",
        "menu.removeCategory",
        "menu.recoverCategory",
        "menu.getPrepacks",
        "menu.getPrepack",
        "menu.createPrepack",
        "menu.updatePrepack",
        "menu.removePrepack",
        "menu.getProducts",
        "menu.getProduct",
        "menu.createProduct",
        "menu.updateProduct",
        "menu.removeProduct",
        "menu.recoverProduct",
        "menu.createDish",
        "menu.updateDish",
        "menu.removeDish",
        "menu.recoverDish",
        "menu.getIngredients",
        "menu.getIngredient",
        "menu.createIngredients",
        "menu.createIngredient",
        "menu.updateIngredients",
        "menu.updateIngredient",
        "menu.removeIngredient",
        "menu.getCategoriesIngredients",
        "menu.getCategoryIngredients",
        "menu.createCategoryIngredients",
        "menu.updateCategoryIngredients",
        "menu.removeCategoryIngredients",
        "menu.getWorkshops",
        "menu.getWorkshop",
        "menu.createWorkshop",
        "menu.updateWorkshop",
        "menu.removeWorkshop",
        "menu.updateProductPrice",
        "storage.getManufactures",
        "storage.getManufacture",
        "storage.getManufacturesWriteOffs",
        "storage.createManufacture",
        "storage.updateManufacture",
        "storage.deleteManufacture",
        "storage.getMoves",
        "storage.getMove",
        "storage.createMoving",
        "storage.updateMoving",
        "storage.deleteMoving",
        "storage.getSupplies",
        "storage.getSupply",
        "storage.getSupplyIngredients",
        "storage.createSupply",
        "storage.updateSupply",
        "storage.deleteSupply",
        "storage.getSuppliers",
        "storage.createSupplier",
        "storage.getIngredientWriteOff",
        "storage.createWriteOff",
        "storage.updateWriteOff",
        "storage.deleteWriteOff",
        "storage.getWastes",
        "storage.getWaste",
        "storage.getWasteReasons",
        "storage.getPacks",
        "storage.getPack",
        "storage.createPack",
        "storage.getStorages",
        "storage.getStorage",
        "storage.createStorage",
        "storage.updateStorage",
        "storage.getInventoryIngredients",
        "storage.getStorageInventories",
        "storage.getStorageLeftovers",
        "storage.getReportMovement",
        "clients.getClients",
        "clients.getClient",
        "clients.createClient",
        "clients.createClients",
        "clients.updateClient",
        "clients.removeClient",
        "clients.removeClients",
        "clients.changeClientBonus",
        "clients.changeClientPayedSum",
        "clients.set1cClientId",
        "clients.getGroups",
        "clients.getGroup",
        "clients.createGroup",
        "clients.updateGroup",
        "clients.removeGroup",
        "clients.getPromotions",
        "clients.getLoyaltyRules",
        "clients.createLoyaltyRules",
        "clients.updateLoyaltyRules",
        "clients.removeLoyaltyRules",
        "clients.getClientsAccumulations",
        "clients.getFeedbacksStats",
        "clients.getClientsPrizes",
        "incomingOrders.createIncomingOrder",
        "incomingOrders.getIncomingOrders",
        "incomingOrders.getIncomingOrder",
        "incomingOrders.getOwnIncomingOrders",
        "incomingOrders.getOwnIncomingOrder",
        "finance.getCashShifts",
        "finance.getCashShift",
        "finance.openCashShift",
        "finance.closeCashShift",
        "finance.getCashShiftTransactions",
        "finance.getCashShiftTransaction",
        "finance.createCashShiftTransaction",
        "finance.removeCashShiftTransaction",
        "finance.getTransactions",
        "finance.getTransaction",
        "finance.createTransactions",
        "finance.updateTransactions",
        "finance.getAccounts",
        "finance.getAccount",
        "finance.createAccount",
        "finance.updateAccount",
        "finance.getCategories",
        "finance.createCategory",
        "finance.updateCategory",
        "finance.getReport",
        "finance.getTaxes",
        "finance.getTax",
        "finance.createTax",
        "finance.updateTax",
        "finance.removeTax",
        "incomingOrders.getTablesForReservation",
        "incomingOrders.getReservations",
        "incomingOrders.getOwnReservations",
        "dash.getTransaction",
        "dash.getTransactions",
        "dash.getTransactionProducts",
        "dash.getTransactionsProducts",
        "dash.getTransactionHistory",
        "dash.getTransactionWriteoffs",
        "dash.getAnalytics",
        "dash.getProductsSales",
        "dash.getCategoriesSales",
        "dash.getClientsSales",
        "dash.getWaitersSales",
        "dash.getSpotsSales",
        "dash.getPaymentsReport",
        "spots.getSpots",
        "spots.getSpot",
        "spots.getSpotTablesHalls",
        "spots.getTableHallTables",
        "franchise.getSpots",
        "transactions.getTransactions",
        "transactions.getTransactionsWriteOffs",
        "transactions.getTransactionDishComposition",
        "transactions.createOrder",
        "transactions.createTransaction",
        "transactions.addTransactionProduct",
        "transactions.changeTransactionProductCount",
        "transactions.removeTransactionProduct",
        "transactions.changeClient",
        "transactions.changeComment",
        "transactions.closeTransaction",
        "transactions.removeTransaction",
        "transactions.updateTransaction",
        "transactions.changeProductComment",
        "settings.getAllSettings",
        "settings.getOrderSources",
        "settings.getOrderSource",
        "settings.getPaymentMethods",
        "settings.getPaymentMethod",
        "settings.createPaymentMethod",
        "settings.updatePaymentMethod",
        "settings.removePaymentMethod",
        "access.getEmployees",
        "access.getTablets",
        "access.getSpots",
    ] {
        assert!(
            implemented.iter().any(|r| {
                r.split('|')
                    .nth(1)
                    .is_some_and(|c| c.trim().trim_matches('`') == op)
            }),
            "{op} not implemented"
        );
    }
    // The storage butcheries and clients stubs are flipped to the blocked
    // SDK disposition; all other BLOCKED rows remain pending dispositions.
    let blocked_stubs: Vec<&str> = rows
        .iter()
        .copied()
        .filter(|r| r.contains("| BLOCKED | blocked |"))
        .collect();
    assert_eq!(blocked_stubs.len(), 31, "{blocked_stubs:?}");
    for op in [
        "application.getInfo",
        "application.changeTariff",
        "storage.getButcheries",
        "storage.getButchery",
        "storage.createButchery",
        "storage.updateButchery",
        "storage.deleteButchery",
        "clients.addClientsAccumulations",
        "clients.addEWalletPayment",
        "clients.addEWalletTransaction",
        "clients.sendSms",
        "clients.feedbacks",
        "clients.getPromotion",
        "clients.removePromotion",
        "incomingOrders.createReservation",
        "incomingOrders.getReservation",
        "incomingOrders.getOwnReservation",
        "finance.updateCashShiftTransaction",
        "transactions.changeFiscalStatus",
        "settings.changeSettings",
        "legal.getLegalEntities",
        "legal.createLegalEntity",
        "legal.updateLegalEntity",
        "legal.getLegalEntitySpotTaxes",
        "legal.updateLegalEntitySpotTaxes",
        "access.createEmployee",
        "access.updateEmployee",
        "access.updateTablet",
        "access.updateSpot",
        "devices.createFiscalPrinter",
        "devices.updateFiscalPrinter",
    ] {
        assert!(
            blocked_stubs.iter().any(|r| {
                r.split('|')
                    .nth(1)
                    .is_some_and(|c| c.trim().trim_matches('`') == op)
            }),
            "{op} not blocked"
        );
    }
    // Every BLOCKED operation has an explicit, valid disposition.
    let blocked: Vec<&str> = rows
        .iter()
        .copied()
        .filter(|r| r.contains("| BLOCKED |"))
        .collect();
    assert_eq!(blocked.len(), 31);
    for row in &blocked {
        let disposition = row.rsplit('|').nth(1).unwrap_or("").trim();
        assert!(
            matches!(
                disposition,
                "stub: signature from official documentation"
                    | "unavailable: no official signature"
            ),
            "{row}"
        );
    }
}
