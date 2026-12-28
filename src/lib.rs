//! Standalone Poster API SDK.
//!
//! The caller supplies the token at instantiation; the crate reads no
//! environment, config file or secret store. `Client` clones share immutable
//! configuration and a pooled transport; every invocation owns its request,
//! response, deadline and retry state. See `docs/` for concepts, the error
//! model and how to add a method.

pub mod access;
pub mod application;
mod client;
pub mod clients;
pub mod config;
pub mod dash;
pub mod devices;
pub mod envelope;
pub mod error;
pub mod finance;
pub mod franchise;
pub mod incoming_orders;
pub mod legal;
pub mod menu;
mod redact;
pub mod request;
pub mod route;
pub mod settings;
pub mod spots;
pub mod storage;
pub mod transactions;
mod transport;

#[cfg(test)]
mod test_support;

pub use access::{
    AccessSpot, AccessStorage, CreateEmployeeParams, Employee, GetAccessSpotsParams,
    GetEmployeesParams, GetTabletsParams, Tablet, UpdateEmployeeParams, UpdateSpotParams,
    UpdateTabletParams,
};
pub use application::{
    parse_application_info, ApplicationInfo, ChangeTariffParams, DeleteEntityExtrasParams,
    GetInfoParams, SetEntityExtrasParams,
};
pub use client::Client;
pub use clients::{
    AddClientsAccumulationsParams, AddEWalletPaymentParams, AddEWalletTransactionParams,
    ChangeClientBonusParams, ChangeClientPayedSumParams, ClientAccumulation, ClientGroup,
    ClientPrize, ClientRecord, CreateClientParams, CreateClientsParams, CreateGroupParams,
    CreateLoyaltyRuleInput, CreateLoyaltyRulesParams, FeedbacksParams, FeedbacksStats,
    GetClientParams, GetClientsAccumulationsParams, GetClientsParams, GetClientsPrizesParams,
    GetFeedbacksStatsParams, GetGroupParams, GetGroupsParams, GetLoyaltyRulesParams,
    GetPromotionParams, GetPromotionsParams, LoyaltyRule, Promotion, RemoveClientParams,
    RemoveClientsParams, RemoveGroupParams, RemoveLoyaltyRulesParams, RemovePromotionParams,
    SendSmsParams, Set1cClientIdEntry, Set1cClientIdParams, UpdateClientParams, UpdateGroupParams,
    UpdateLoyaltyRuleInput, UpdateLoyaltyRulesParams,
};
pub use config::ClientConfig;
pub use dash::{
    DashAnalytics, DashAnalyticsCounters, DashAnalyticsRow, DashAnalyticsSummary, DashCategorySale,
    DashClientSale, DashPaymentDay, DashPaymentsReport, DashProductSale, DashSpotsSales,
    DashTransaction, DashTransactionHistory, DashTransactionProduct, DashTransactionWriteoff,
    DashWaiterSale, GetDashAnalyticsParams, GetDashCategoriesSalesParams,
    GetDashClientsSalesParams, GetDashPaymentsReportParams, GetDashProductsSalesParams,
    GetDashSpotsSalesParams, GetDashTransactionHistoryParams, GetDashTransactionParams,
    GetDashTransactionProductsParams, GetDashTransactionWriteoffsParams, GetDashTransactionsParams,
    GetDashTransactionsProductsParams, GetDashWaitersSalesParams,
};
pub use devices::{CreateFiscalPrinterParams, FiscalPrinter, UpdateFiscalPrinterParams};
pub use error::PosterError;
pub use finance::{
    CashShift, CashShiftTransaction, CloseCashShiftParams, CreateAccountParams,
    CreateCashShiftTransactionParams, CreateFinanceCategoryParams, CreateTaxParams,
    CreateTransactionsParams, FinanceAccount, FinanceCategory, FinanceReport,
    FinanceReportCategory, FinanceTax, FinanceTransaction, GetAccountParams, GetAccountsParams,
    GetCashShiftParams, GetCashShiftTransactionParams, GetCashShiftTransactionsParams,
    GetCashShiftsParams, GetFinanceCategoriesParams, GetReportParams, GetTaxParams, GetTaxesParams,
    GetTransactionParams, GetTransactionsParams, OpenCashShiftParams,
    RemoveCashShiftTransactionParams, RemoveTaxParams, ReportPeriod, UpdateAccountParams,
    UpdateCashShiftTransactionParams, UpdateFinanceCategoryParams, UpdateTaxParams,
    UpdateTransactionsParams,
};
pub use franchise::{parse_franchise_spot, FranchiseSpot, GetFranchiseSpotsParams};
pub use incoming_orders::{
    CreateIncomingOrderParams, CreateReservationParams, GetIncomingOrderParams,
    GetIncomingOrdersParams, GetOwnIncomingOrderParams, GetOwnIncomingOrdersParams,
    GetOwnReservationParams, GetOwnReservationsParams, GetReservationParams, GetReservationsParams,
    GetTablesForReservationParams, IncomingOrder, IncomingOrderProduct, IncomingOrderProductInput,
    ReservationTable,
};
pub use legal::{
    CreateLegalEntityParams, GetLegalEntitiesParams, GetLegalEntitySpotTaxesParams,
    LegalEntitiesPage, LegalEntitiesPagination, LegalEntity, LegalEntitySpotTaxes,
    UpdateLegalEntityParams, UpdateLegalEntitySpotTaxesParams,
};
pub use menu::{
    Category, CreateCategoryIngredientsParams, CreateCategoryParams, CreateDishParams,
    CreateIngredientParams, CreateIngredientsParams, CreatePrepackParams, CreateProductParams,
    CreateWorkshopParams, DishIngredient, GetCategoriesIngredientsParams, GetCategoriesParams,
    GetCategoryIngredientsParams, GetCategoryParams, GetIngredientParams, GetIngredientsParams,
    GetPrepackParams, GetPrepacksParams, GetProductParams, GetProductsParams, GetWorkshopParams,
    GetWorkshopsParams, Ingredient, IngredientCategory, PerSpotValue, Prepack, PrepackIngredient,
    Product, ProductPriceItem, RecoverCategoryParams, RecoverDishParams, RecoverProductParams,
    RemoveCategoryIngredientsParams, RemoveCategoryParams, RemoveDishParams,
    RemoveIngredientParams, RemovePrepackParams, RemoveProductParams, RemoveWorkshopParams,
    UpdateCategoryIngredientsParams, UpdateCategoryParams, UpdateDishParams,
    UpdateIngredientParams, UpdateIngredientsParams, UpdatePrepackParams, UpdateProductParams,
    UpdateProductPriceParams, UpdateWorkshopParams, Workshop,
};
pub use settings::{
    AccountSettings, ChangeSettingsParams, CreatePaymentMethodParams, GetAllSettingsParams,
    GetOrderSourceParams, GetOrderSourcesParams, GetPaymentMethodParams, GetPaymentMethodsParams,
    OrderSource, PaymentMethod, PercentAcquiring, RemovePaymentMethodParams,
    UpdatePaymentMethodParams,
};
pub use spots::{
    parse_spot, parse_spot_hall, parse_spot_table, GetSpotParams, GetSpotTablesHallsParams,
    GetSpotsParams, GetTableHallTablesParams, Spot, SpotHall, SpotTable,
};
pub use storage::{
    parse_inventory_ingredients, parse_report_movement, parse_storage_inventory, ButcheriesPage,
    Butchery, ButcheryIngredient, ButcheryIngredientInput, ButcheryPagination,
    CreateButcheryParams, CreateManufactureParams, CreateMovingParams, CreatePackParams,
    CreateStorageParams, CreateSupplierParams, CreateSupplyParams, CreateWriteOffParams,
    DeleteButcheryParams, DeleteManufactureParams, DeleteMovingParams, DeleteSupplyParams,
    DeleteWriteOffParams, GetButcheriesParams, GetButcheryParams, GetIngredientWriteOffParams,
    GetInventoryIngredientsParams, GetManufactureParams, GetManufacturesParams,
    GetManufacturesWriteOffsParams, GetMoveParams, GetMovesParams, GetPackParams, GetPacksParams,
    GetReportMovementParams, GetStorageInventoriesParams, GetStorageLeftoversParams,
    GetStorageParams, GetStoragesParams, GetSuppliersParams, GetSuppliesParams,
    GetSupplyIngredientsParams, GetSupplyParams, GetWasteParams, GetWasteReasonsParams,
    GetWastesParams, IngredientWriteOff, InventoryIngredient, InventoryIngredients,
    InventoryPrepack, Manufacture, ManufactureProduct, ManufactureProductInput,
    ManufactureWriteOff, ManufactureWriteOffEntry, ManufactureWriteOffProduct,
    ManufacturesWriteOffs, Move, MoveIngredient, MovingIngredientInput, MovingInput, Pack,
    RawNumber, ReportMovement, Storage, StorageInventory, StorageLeftover, StorageLeftoverBase,
    Supplier, Supply, SupplyDetail, SupplyIngredient, SupplyIngredientEntry, SupplyIngredientInput,
    SupplyInput, UpdateButcheryParams, UpdateManufactureParams, UpdateMovingParams,
    UpdateStorageParams, UpdateSupplyParams, UpdateWriteOffParams, WasteDetail, WasteElement,
    WasteElementIngredient, WasteReason, WasteSummary, WriteOffIngredientInput, WriteOffInput,
    WriteOffsPageInfo,
};
pub use transactions::{
    parse_created_order, parse_transactions_page, AddTransactionProductParams, ChangeClientParams,
    ChangeCommentParams, ChangeFiscalStatusParams, ChangeFiscalStatusProductInput,
    ChangeProductCommentParams, ChangeTransactionProductCountParams, CloseTransactionParams,
    CreateOrderParams, CreateOrderProductInput, CreateTransactionParams, CreatedOrder,
    CreatedOrderProduct, CreatedTransaction, DishComposition, GetTransactionDishCompositionParams,
    GetTransactionsListParams, GetTransactionsWriteOffsParams, RemoveTransactionParams,
    RemoveTransactionProductParams, TransactionDishIngredient, TransactionProduct, TransactionRow,
    TransactionWriteOff, TransactionWriteOffRow, TransactionsPage, TransactionsPageInfo,
    TransactionsWriteOffsPage, UpdateTransactionParams,
};
