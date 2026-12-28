# Coverage ledger - poster-api-sdk

API contract descriptions are based on the official Poster Web API documentation (joinposter.com).
Each of the 208 operations appears exactly once. `implemented` means a typed SDK method with contract tests exists in this crate; `pending` entries are blocked by design until their task lands - no implementation is implied. Flip an entry only in the same change that adds the method and its contract test.

Blocked stubs: `access.createEmployee`, `access.updateEmployee`,
`access.updateTablet`, `access.updateSpot`, the two application operations
(`application.getInfo`, `application.changeTariff`), the five storage butcheries
operations (`storage.getButcheries`, `storage.getButchery`,
`storage.createButchery`, `storage.updateButchery`, `storage.deleteButchery`),
the five clients stubs (`clients.addClientsAccumulations`,
`clients.addEWalletPayment`, `clients.addEWalletTransaction`,
`clients.sendSms`, `clients.feedbacks`) and the two clients promotion
operations (`clients.getPromotion`, `clients.removePromotion`) and the three
incomingOrders reservation operations (`incomingOrders.createReservation`,
`incomingOrders.getReservation`, `incomingOrders.getOwnReservation`), and the
finance cash-shift transaction update operation
(`finance.updateCashShiftTransaction`), the settings operation
(`settings.changeSettings`), the transactions operation
(`transactions.changeFiscalStatus`), and the five legal operations
(`legal.getLegalEntities`, `legal.createLegalEntity`,
`legal.updateLegalEntity`, `legal.getLegalEntitySpotTaxes`,
`legal.updateLegalEntitySpotTaxes`), and the two devices operations
(`devices.createFiscalPrinter`, `devices.updateFiscalPrinter`) have one
public stub method each whose first statement returns
`Err(Blocked)` with the contract `blocked_reason` verbatim and makes no HTTP
request. Every other BLOCKED operation remains dispositioned only - no other
stub methods exist.

Blocked operations carry an explicit disposition: `stub: signature from official documentation` when the official docs define the request signature (the base scope adds no stub implementations), or `unavailable: no official signature` when they do not.

| Operation | Verb | Path | Map verification | SDK status | Disposition |
|---|---|---|---|---|---|
| `access.getEmployees` | GET | `https://joinposter.com/api/access.getEmployees` | VERIFIED_LIVE_READ | implemented | - |
| `access.getTablets` | GET | `https://joinposter.com/api/access.getTablets` | VERIFIED_LIVE_READ | implemented | - |
| `access.getSpots` | GET | `https://joinposter.com/api/access.getSpots` | VERIFIED_LIVE_READ | implemented | - |
| `access.createEmployee` | POST | `https://joinposter.com/api/access.createEmployee` | BLOCKED | blocked | stub: signature from official documentation |
| `access.updateEmployee` | POST | `https://joinposter.com/api/access.updateEmployee` | BLOCKED | blocked | stub: signature from official documentation |
| `access.updateTablet` | POST | `https://joinposter.com/api/access.updateTablet` | BLOCKED | blocked | stub: signature from official documentation |
| `access.updateSpot` | POST | `https://joinposter.com/api/access.updateSpot` | BLOCKED | blocked | stub: signature from official documentation |
| `application.setEntityExtras` | POST | `https://joinposter.com/api/application.setEntityExtras` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `application.deleteEntityExtras` | POST | `https://joinposter.com/api/application.deleteEntityExtras` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `application.getInfo` | GET | `https://joinposter.com/api/application.getInfo` | BLOCKED | blocked | stub: signature from official documentation |
| `application.changeTariff` | POST | `https://joinposter.com/api/application.changTariff` | BLOCKED | blocked | stub: signature from official documentation |
| `clients.getClients` | GET | `https://joinposter.com/api/clients.getClients` | VERIFIED_LIVE_READ | implemented | - |
| `clients.getClient` | GET | `https://joinposter.com/api/clients.getClient` | VERIFIED_LIVE_READ | implemented | - |
| `clients.createClient` | POST | `https://joinposter.com/api/clients.createClient` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.createClients` | POST | `https://joinposter.com/api/clients.createClients` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.updateClient` | POST | `https://joinposter.com/api/clients.updateClient` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.removeClient` | POST | `https://joinposter.com/api/clients.removeClient` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.removeClients` | POST | `https://joinposter.com/api/clients.removeClients` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.changeClientBonus` | POST | `https://joinposter.com/api/clients.changeClientBonus` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.changeClientPayedSum` | POST | `https://joinposter.com/api/clients.changeClientPayedSum` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.getClientsAccumulations` | GET | `https://joinposter.com/api/clients.getClientsAccumulations` | VERIFIED_LIVE_READ | implemented | - |
| `clients.addClientsAccumulations` | POST | `https://joinposter.com/api/clients.addClientsAccumulations` | BLOCKED | blocked | stub: signature from official documentation |
| `clients.getPromotions` | GET | `https://joinposter.com/api/clients.getPromotions` | VERIFIED_LIVE_READ | implemented | - |
| `clients.getPromotion` | GET | `https://joinposter.com/api/clients.getPromotion` | BLOCKED | blocked | stub: signature from official documentation |
| `clients.removePromotion` | POST | `https://joinposter.com/api/clients.removePromotion` | BLOCKED | blocked | stub: signature from official documentation |
| `clients.getGroups` | GET | `https://joinposter.com/api/clients.getGroups` | VERIFIED_LIVE_READ | implemented | - |
| `clients.addEWalletPayment` | POST | `https://joinposter.com/api/clients.addEWalletPayment` | BLOCKED | blocked | stub: signature from official documentation |
| `clients.addEWalletTransaction` | POST | `https://joinposter.com/api/clients.addEWalletTransaction` | BLOCKED | blocked | stub: signature from official documentation |
| `clients.getGroup` | GET | `https://joinposter.com/api/clients.getGroup` | VERIFIED_LIVE_READ | implemented | - |
| `clients.createGroup` | POST | `https://joinposter.com/api/clients.createGroup` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.updateGroup` | POST | `https://joinposter.com/api/clients.updateGroup` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.removeGroup` | POST | `https://joinposter.com/api/clients.removeGroup` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.getLoyaltyRules` | GET | `https://joinposter.com/api/clients.getLoyaltyRules` | VERIFIED_LIVE_READ | implemented | - |
| `clients.createLoyaltyRules` | POST | `https://joinposter.com/api/clients.createLoyaltyRules` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.updateLoyaltyRules` | POST | `https://joinposter.com/api/clients.updateLoyaltyRules` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.removeLoyaltyRules` | POST | `https://joinposter.com/api/clients.removeLoyaltyRules` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.sendSms` | POST | `https://joinposter.com/api/clients.sendSms` | BLOCKED | blocked | stub: signature from official documentation |
| `clients.feedbacks` | POST | `https://joinposter.com/api/clients.feedbacks` | BLOCKED | blocked | stub: signature from official documentation |
| `clients.getFeedbacksStats` | GET | `https://joinposter.com/api/feedbacks/stats` | VERIFIED_LIVE_READ | implemented | - |
| `clients.set1cClientId` | POST | `https://joinposter.com/api/clients.set1cClientId` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `clients.getClientsPrizes` | GET | `https://joinposter.com/api/clients.getClientsPrizes` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getTransaction` | GET | `https://joinposter.com/api/dash.getTransaction` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getTransactions` | GET | `https://joinposter.com/api/dash.getTransactions` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getTransactionProducts` | GET | `https://joinposter.com/api/dash.getTransactionProducts` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getTransactionsProducts` | GET | `https://joinposter.com/api/dash.getTransactionsProducts` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getTransactionHistory` | GET | `https://joinposter.com/api/dash.getTransactionHistory` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getTransactionWriteoffs` | GET | `https://joinposter.com/api/dash.getTransactionWriteoffs` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getAnalytics` | GET | `https://joinposter.com/api/dash.getAnalytics` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getProductsSales` | GET | `https://joinposter.com/api/dash.getProductsSales` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getCategoriesSales` | GET | `https://joinposter.com/api/dash.getCategoriesSales` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getClientsSales` | GET | `https://joinposter.com/api/dash.getClientsSales` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getWaitersSales` | GET | `https://joinposter.com/api/dash.getWaitersSales` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getSpotsSales` | GET | `https://joinposter.com/api/dash.getSpotsSales` | VERIFIED_LIVE_READ | implemented | - |
| `dash.getPaymentsReport` | GET | `https://joinposter.com/api/dash.getPaymentsReport` | VERIFIED_LIVE_READ | implemented | - |
| `devices.createFiscalPrinter` | POST | `https://joinposter.com/api/v2/devices/fiscal-printers` | BLOCKED | blocked | stub: signature from official documentation |
| `devices.updateFiscalPrinter` | PATCH | `https://joinposter.com/api/v2/devices/fiscal-printers/{deviceUid}` | BLOCKED | blocked | stub: signature from official documentation |
| `finance.getCashShifts` | GET | `https://joinposter.com/api/finance.getCashShifts` | VERIFIED_LIVE_READ | implemented | - |
| `finance.getCashShift` | GET | `https://joinposter.com/api/finance.getCashShift` | VERIFIED_LIVE_READ | implemented | - |
| `finance.openCashShift` | POST | `https://joinposter.com/api/finance.openCashShift` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `finance.closeCashShift` | POST | `https://joinposter.com/api/finance.closeCashShift` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `finance.getCashShiftTransactions` | GET | `https://joinposter.com/api/finance.getCashShiftTransactions` | VERIFIED_LIVE_READ | implemented | - |
| `finance.getCashShiftTransaction` | GET | `https://joinposter.com/api/finance.getCashShiftTransaction` | VERIFIED_LIVE_READ | implemented | - |
| `finance.createCashShiftTransaction` | POST | `https://joinposter.com/api/finance.createCashShiftTransaction` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `finance.updateCashShiftTransaction` | POST | `https://joinposter.com/api/finance.updateCashShiftTransaction` | BLOCKED | blocked | stub: signature from official documentation |
| `finance.removeCashShiftTransaction` | POST | `https://joinposter.com/api/finance.removeCashShiftTransaction` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `finance.getTransactions` | GET | `https://joinposter.com/api/finance.getTransactions` | VERIFIED_LIVE_READ | implemented | - |
| `finance.getTransaction` | GET | `https://joinposter.com/api/finance.getTransaction` | VERIFIED_LIVE_READ | implemented | - |
| `finance.createTransactions` | POST | `https://joinposter.com/api/finance.createTransactions` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `finance.updateTransactions` | POST | `https://joinposter.com/api/finance.updateTransactions` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `finance.getAccounts` | GET | `https://joinposter.com/api/finance.getAccounts` | VERIFIED_LIVE_READ | implemented | - |
| `finance.getAccount` | GET | `https://joinposter.com/api/finance.getAccount` | VERIFIED_LIVE_READ | implemented | - |
| `finance.createAccount` | POST | `https://joinposter.com/api/finance.createAccount` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `finance.updateAccount` | POST | `https://joinposter.com/api/finance.updateAccount` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `finance.getCategories` | GET | `https://joinposter.com/api/finance.getCategories` | VERIFIED_LIVE_READ | implemented | - |
| `finance.createCategory` | POST | `https://joinposter.com/api/finance.createCategory` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `finance.updateCategory` | POST | `https://joinposter.com/api/finance.updateCategory` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `finance.getReport` | GET | `https://joinposter.com/api/finance.getReport` | VERIFIED_LIVE_READ | implemented | - |
| `finance.getTaxes` | GET | `https://joinposter.com/api/finance.getTaxes` | VERIFIED_LIVE_READ | implemented | - |
| `finance.getTax` | GET | `https://joinposter.com/api/finance.getTax` | VERIFIED_LIVE_READ | implemented | - |
| `finance.createTax` | POST | `https://joinposter.com/api/finance.createTax` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `finance.updateTax` | POST | `https://joinposter.com/api/finance.updateTax` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `finance.removeTax` | POST | `https://joinposter.com/api/finance.removeTax` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `franchise.getSpots` | GET | `https://joinposter.com/api/franchise.getSpots` | VERIFIED_LIVE_READ | implemented | - |
| `incomingOrders.createIncomingOrder` | POST | `https://joinposter.com/api/incomingOrders.createIncomingOrder` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `incomingOrders.getIncomingOrders` | GET | `https://joinposter.com/api/incomingOrders.getIncomingOrders` | VERIFIED_LIVE_READ | implemented | - |
| `incomingOrders.getIncomingOrder` | GET | `https://joinposter.com/api/incomingOrders.getIncomingOrder` | VERIFIED_LIVE_READ | implemented | - |
| `incomingOrders.getOwnIncomingOrders` | GET | `https://joinposter.com/api/incomingOrders.getOwnIncomingOrders` | VERIFIED_LIVE_READ | implemented | - |
| `incomingOrders.getOwnIncomingOrder` | GET | `https://joinposter.com/api/incomingOrders.getOwnIncomingOrder` | VERIFIED_LIVE_READ | implemented | - |
| `incomingOrders.createReservation` | POST | `https://joinposter.com/api/incomingOrders.createReservation` | BLOCKED | blocked | stub: signature from official documentation |
| `incomingOrders.getTablesForReservation` | GET | `https://joinposter.com/api/incomingOrders.getTablesForReservation` | VERIFIED_LIVE_READ | implemented | - |
| `incomingOrders.getReservations` | GET | `https://joinposter.com/api/incomingOrders.getReservations` | VERIFIED_LIVE_READ | implemented | - |
| `incomingOrders.getReservation` | GET | `https://joinposter.com/api/incomingOrders.getReservation` | BLOCKED | blocked | stub: signature from official documentation |
| `incomingOrders.getOwnReservations` | GET | `https://joinposter.com/api/incomingOrders.getOwnReservations` | VERIFIED_LIVE_READ | implemented | - |
| `incomingOrders.getOwnReservation` | GET | `https://joinposter.com/api/incomingOrders.getOwnReservation` | BLOCKED | blocked | stub: signature from official documentation |
| `legal.getLegalEntities` | GET | `https://joinposter.com/api/v2/legal-entities` | BLOCKED | blocked | stub: signature from official documentation |
| `legal.createLegalEntity` | POST | `https://joinposter.com/api/v2/legal-entities` | BLOCKED | blocked | stub: signature from official documentation |
| `legal.updateLegalEntity` | PUT | `https://joinposter.com/api/v2/legal-entities/code/{code}` | BLOCKED | blocked | stub: signature from official documentation |
| `legal.getLegalEntitySpotTaxes` | GET | `https://joinposter.com/api/v2/legal-entities/code/{code}/spots/{spotId}` | BLOCKED | blocked | stub: signature from official documentation |
| `legal.updateLegalEntitySpotTaxes` | PUT | `https://joinposter.com/api/v2/legal-entities/code/{code}/spots/{spotId}` | BLOCKED | blocked | stub: signature from official documentation |
| `menu.getCategories` | GET | `https://joinposter.com/api/menu.getCategories` | VERIFIED_LIVE_READ | implemented | - |
| `menu.getCategory` | GET | `https://joinposter.com/api/menu.getCategory` | VERIFIED_LIVE_READ | implemented | - |
| `menu.createCategory` | POST | `https://joinposter.com/api/menu.createCategory` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.updateCategory` | POST | `https://joinposter.com/api/menu.updateCategory` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.removeCategory` | POST | `https://joinposter.com/api/menu.removeCategory` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.recoverCategory` | POST | `https://joinposter.com/api/menu.recoverCategory` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.getProducts` | GET | `https://joinposter.com/api/menu.getProducts` | VERIFIED_LIVE_READ | implemented | - |
| `menu.getProduct` | GET | `https://joinposter.com/api/menu.getProduct` | VERIFIED_LIVE_READ | implemented | - |
| `menu.createProduct` | POST | `https://joinposter.com/api/menu.createProduct` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.updateProduct` | POST | `https://joinposter.com/api/menu.updateProduct` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.removeProduct` | POST | `https://joinposter.com/api/menu.removeProduct` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.recoverProduct` | POST | `https://joinposter.com/api/menu.recoverProduct` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.createDish` | POST | `https://joinposter.com/api/menu.createDish` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.updateDish` | POST | `https://joinposter.com/api/menu.updateDish` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.removeDish` | POST | `https://joinposter.com/api/menu.removeDish` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.recoverDish` | POST | `https://joinposter.com/api/menu.recoverDish` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.getPrepacks` | GET | `https://joinposter.com/api/menu.getPrepacks` | VERIFIED_LIVE_READ | implemented | - |
| `menu.getPrepack` | GET | `https://joinposter.com/api/menu.getPrepack` | VERIFIED_LIVE_READ | implemented | - |
| `menu.createPrepack` | POST | `https://joinposter.com/api/menu.createPrepack` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.updatePrepack` | POST | `https://joinposter.com/api/menu.updatePrepack` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.removePrepack` | POST | `https://joinposter.com/api/menu.removePrepack` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.getIngredients` | GET | `https://joinposter.com/api/menu.getIngredients` | VERIFIED_LIVE_READ | implemented | - |
| `menu.getIngredient` | GET | `https://joinposter.com/api/menu.getIngredient` | VERIFIED_LIVE_READ | implemented | - |
| `menu.createIngredients` | POST | `https://joinposter.com/api/menu.createIngredients` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.createIngredient` | POST | `https://joinposter.com/api/menu.createIngredient` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.updateIngredients` | POST | `https://joinposter.com/api/menu.updateIngredients` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.updateIngredient` | POST | `https://joinposter.com/api/menu.updateIngredient` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.removeIngredient` | POST | `https://joinposter.com/api/menu.removeIngredient` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.getCategoriesIngredients` | GET | `https://joinposter.com/api/menu.getCategoriesIngredients` | VERIFIED_LIVE_READ | implemented | - |
| `menu.getCategoryIngredients` | GET | `https://joinposter.com/api/menu.getCategoryIngredients` | VERIFIED_LIVE_READ | implemented | - |
| `menu.createCategoryIngredients` | POST | `https://joinposter.com/api/menu.createCategoryIngredients` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.updateCategoryIngredients` | POST | `https://joinposter.com/api/menu.updateCategoryIngredients` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.removeCategoryIngredients` | POST | `https://joinposter.com/api/menu.removeCategoryIngredients` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.getWorkshops` | GET | `https://joinposter.com/api/menu.getWorkshops` | VERIFIED_LIVE_READ | implemented | - |
| `menu.getWorkshop` | GET | `https://joinposter.com/api/menu.getWorkshop` | VERIFIED_LIVE_READ | implemented | - |
| `menu.createWorkshop` | POST | `https://joinposter.com/api/menu.createWorkshop` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.updateWorkshop` | POST | `https://joinposter.com/api/menu.updateWorkshop` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.removeWorkshop` | POST | `https://joinposter.com/api/menu.removeWorkshop` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `menu.updateProductPrice` | POST | `https://joinposter.com/api/menu.updateProductPrice` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `settings.getAllSettings` | GET | `https://joinposter.com/api/settings.getAllSettings` | VERIFIED_LIVE_READ | implemented | - |
| `settings.getOrderSources` | GET | `https://joinposter.com/api/settings.getOrderSources` | VERIFIED_LIVE_READ | implemented | - |
| `settings.getOrderSource` | GET | `https://joinposter.com/api/settings.getOrderSource` | VERIFIED_LIVE_READ | implemented | - |
| `settings.getPaymentMethods` | GET | `https://joinposter.com/api/settings.getPaymentMethods` | VERIFIED_LIVE_READ | implemented | - |
| `settings.getPaymentMethod` | GET | `https://joinposter.com/api/settings.getPaymentMethod` | VERIFIED_LIVE_READ | implemented | - |
| `settings.createPaymentMethod` | POST | `https://joinposter.com/api/settings.createPaymentMethod` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `settings.updatePaymentMethod` | POST | `https://joinposter.com/api/settings.updatePaymentMethod` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `settings.removePaymentMethod` | POST | `https://joinposter.com/api/settings.removePaymentMethod` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `settings.changeSettings` | POST | `https://joinposter.com/api/settings.changeSettings` | BLOCKED | blocked | stub: signature from official documentation |
| `spots.getSpots` | GET | `https://joinposter.com/api/spots.getSpots` | VERIFIED_LIVE_READ | implemented | - |
| `spots.getSpot` | GET | `https://joinposter.com/api/spots.getSpot` | VERIFIED_LIVE_READ | implemented | - |
| `spots.getSpotTablesHalls` | GET | `https://joinposter.com/api/spots.getSpotTablesHalls` | VERIFIED_LIVE_READ | implemented | - |
| `spots.getTableHallTables` | GET | `https://joinposter.com/api/spots.getTableHallTables` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getManufactures` | GET | `https://joinposter.com/api/storage.getManufactures` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getManufacture` | GET | `https://joinposter.com/api/storage.getManufacture` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getManufacturesWriteOffs` | GET | `https://joinposter.com/api/storage.getManufacturesWriteOffs` | VERIFIED_LIVE_READ | implemented | - |
| `storage.createManufacture` | POST | `https://joinposter.com/api/storage.createManufacture` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.updateManufacture` | POST | `https://joinposter.com/api/storage.updateManufacture` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.deleteManufacture` | POST | `https://joinposter.com/api/storage.deleteManufacture` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.getMoves` | GET | `https://joinposter.com/api/storage.getMoves` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getMove` | GET | `https://joinposter.com/api/storage.getMove` | VERIFIED_LIVE_READ | implemented | - |
| `storage.createMoving` | POST | `https://joinposter.com/api/storage.createMoving` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.updateMoving` | POST | `https://joinposter.com/api/storage.updateMoving` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.deleteMoving` | POST | `https://joinposter.com/api/storage.deleteMoving` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.getSupplies` | GET | `https://joinposter.com/api/storage.getSupplies` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getSupply` | GET | `https://joinposter.com/api/storage.getSupply` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getSupplyIngredients` | GET | `https://joinposter.com/api/storage.getSupplyIngredients` | VERIFIED_LIVE_READ | implemented | - |
| `storage.createSupply` | POST | `https://joinposter.com/api/storage.createSupply` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.updateSupply` | POST | `https://joinposter.com/api/storage.updateSupply` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.deleteSupply` | POST | `https://joinposter.com/api/storage.deleteSupply` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.getSuppliers` | GET | `https://joinposter.com/api/storage.getSuppliers` | VERIFIED_LIVE_READ | implemented | - |
| `storage.createSupplier` | POST | `https://joinposter.com/api/storage.createSupplier` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.getIngredientWriteOff` | GET | `https://joinposter.com/api/storage.getIngredientWriteOff` | VERIFIED_LIVE_READ | implemented | - |
| `storage.createWriteOff` | POST | `https://joinposter.com/api/storage.createWriteOff` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.updateWriteOff` | POST | `https://joinposter.com/api/storage.updateWriteOff` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.deleteWriteOff` | POST | `https://joinposter.com/api/storage.deleteWriteOff` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.getPacks` | GET | `https://joinposter.com/api/storage.getPacks` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getPack` | GET | `https://joinposter.com/api/storage.getPack` | VERIFIED_LIVE_READ | implemented | - |
| `storage.createPack` | POST | `https://joinposter.com/api/storage.createPack` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.getWastes` | GET | `https://joinposter.com/api/storage.getWastes` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getWaste` | GET | `https://joinposter.com/api/storage.getWaste` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getWasteReasons` | GET | `https://joinposter.com/api/storage.getWasteReasons` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getInventoryIngredients` | GET | `https://joinposter.com/api/storage.getInventoryIngredients` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getStorageInventories` | GET | `https://joinposter.com/api/storage.getStorageInventories` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getStorageLeftovers` | GET | `https://joinposter.com/api/storage.getStorageLeftovers` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getStorages` | GET | `https://joinposter.com/api/storage.getStorages` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getStorage` | GET | `https://joinposter.com/api/storage.getStorage` | VERIFIED_LIVE_READ | implemented | - |
| `storage.createStorage` | POST | `https://joinposter.com/api/storage.createStorage` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.updateStorage` | POST | `https://joinposter.com/api/storage.updateStorage` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `storage.getReportMovement` | GET | `https://joinposter.com/api/storage.getReportMovement` | VERIFIED_LIVE_READ | implemented | - |
| `storage.getButcheries` | GET | `https://joinposter.com/api/storage/butcheries` | BLOCKED | blocked | stub: signature from official documentation |
| `storage.getButchery` | GET | `https://joinposter.com/api/storage/butcheries/{id}` | BLOCKED | blocked | stub: signature from official documentation |
| `storage.createButchery` | POST | `https://joinposter.com/api/storage/butcheries` | BLOCKED | blocked | stub: signature from official documentation |
| `storage.updateButchery` | PUT | `https://joinposter.com/api/storage/butcheries/{id}` | BLOCKED | blocked | stub: signature from official documentation |
| `storage.deleteButchery` | DELETE | `https://joinposter.com/api/storage/butcheries/{id}` | BLOCKED | blocked | stub: signature from official documentation |
| `transactions.getTransactions` | GET | `https://joinposter.com/api/transactions.getTransactions` | VERIFIED_LIVE_READ | implemented | - |
| `transactions.getTransactionsWriteOffs` | GET | `https://joinposter.com/api/transactions.getTransactionsWriteOffs` | VERIFIED_LIVE_READ | implemented | - |
| `transactions.getTransactionDishComposition` | GET | `https://joinposter.com/api/transactions.getTransactionDishComposition` | VERIFIED_LIVE_READ | implemented | - |
| `transactions.createOrder` | POST | `https://joinposter.com/api/orders` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `transactions.createTransaction` | POST | `https://joinposter.com/api/transactions.createTransaction` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `transactions.addTransactionProduct` | POST | `https://joinposter.com/api/transactions.addTransactionProduct` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `transactions.changeTransactionProductCount` | POST | `https://joinposter.com/api/transactions.changeTransactionProductCount` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `transactions.removeTransactionProduct` | POST | `https://joinposter.com/api/transactions.removeTransactionProduct` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `transactions.changeClient` | POST | `https://joinposter.com/api/transactions.changeClient` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `transactions.changeComment` | POST | `https://joinposter.com/api/transactions.changeComment` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `transactions.changeFiscalStatus` | POST | `https://joinposter.com/api/transactions.changeFiscalStatus` | BLOCKED | blocked | stub: signature from official documentation |
| `transactions.closeTransaction` | POST | `https://joinposter.com/api/transactions.closeTransaction` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `transactions.removeTransaction` | POST | `https://joinposter.com/api/transactions.removeTransaction` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `transactions.updateTransaction` | POST | `https://joinposter.com/api/transactions.updateTransaction` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
| `transactions.changeProductComment` | POST | `https://joinposter.com/api/transactions/changeProductComment` | VERIFIED_LIVE_SYNTHETIC | implemented | - |
