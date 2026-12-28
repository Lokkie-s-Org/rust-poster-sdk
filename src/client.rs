use std::sync::Arc;

use serde_json::Value;

use crate::access::{
    parse_access_spot, parse_employee, parse_tablet, AccessSpot, CreateEmployeeParams, Employee,
    GetAccessSpotsParams, GetEmployeesParams, GetTabletsParams, Tablet, UpdateEmployeeParams,
    UpdateSpotParams, UpdateTabletParams,
};
use crate::application::{
    parse_entity_extras_ack, ApplicationInfo, ChangeTariffParams, DeleteEntityExtrasParams,
    GetInfoParams, SetEntityExtrasParams,
};
use crate::clients::{
    parse_client, parse_client_accumulation, parse_client_group, parse_client_prize,
    parse_feedbacks_stats, parse_loyalty_rule, parse_promotion, parse_set1c_ack,
    AddClientsAccumulationsParams, AddEWalletPaymentParams, AddEWalletTransactionParams,
    ChangeClientBonusParams, ChangeClientPayedSumParams, ClientAccumulation, ClientGroup,
    ClientPrize, ClientRecord, CreateClientParams, CreateClientsParams, CreateGroupParams,
    CreateLoyaltyRulesParams, FeedbacksParams, FeedbacksStats, GetClientParams,
    GetClientsAccumulationsParams, GetClientsParams, GetClientsPrizesParams,
    GetFeedbacksStatsParams, GetGroupParams, GetGroupsParams, GetLoyaltyRulesParams,
    GetPromotionParams, GetPromotionsParams, LoyaltyRule, Promotion, RemoveClientParams,
    RemoveClientsParams, RemoveGroupParams, RemoveLoyaltyRulesParams, RemovePromotionParams,
    SendSmsParams, Set1cClientIdParams, UpdateClientParams, UpdateGroupParams,
    UpdateLoyaltyRulesParams,
};
use crate::config::ClientConfig;
use crate::dash::{
    parse_dash_analytics, parse_dash_category_sale, parse_dash_client_sale,
    parse_dash_payments_report, parse_dash_product_sale, parse_dash_spots_sales,
    parse_dash_transaction, parse_dash_transaction_history, parse_dash_transaction_product,
    parse_dash_transaction_writeoff, parse_dash_waiter_sale, DashAnalytics, DashCategorySale,
    DashClientSale, DashPaymentsReport, DashProductSale, DashSpotsSales, DashTransaction,
    DashTransactionHistory, DashTransactionProduct, DashTransactionWriteoff, DashWaiterSale,
    GetDashAnalyticsParams, GetDashCategoriesSalesParams, GetDashClientsSalesParams,
    GetDashPaymentsReportParams, GetDashProductsSalesParams, GetDashSpotsSalesParams,
    GetDashTransactionHistoryParams, GetDashTransactionParams, GetDashTransactionProductsParams,
    GetDashTransactionWriteoffsParams, GetDashTransactionsParams,
    GetDashTransactionsProductsParams, GetDashWaitersSalesParams,
};
use crate::devices::{CreateFiscalPrinterParams, FiscalPrinter, UpdateFiscalPrinterParams};
use crate::error::PosterError;
use crate::finance::{
    parse_cash_shift, parse_cash_shift_transaction, parse_finance_account, parse_finance_category,
    parse_finance_report, parse_finance_tax, parse_finance_transaction, parse_response_bare_id,
    parse_response_bool_ack, parse_response_number_id, parse_response_object_id, CashShift,
    CashShiftTransaction, CloseCashShiftParams, CreateAccountParams,
    CreateCashShiftTransactionParams, CreateFinanceCategoryParams, CreateTaxParams,
    CreateTransactionsParams, FinanceAccount, FinanceCategory, FinanceReport, FinanceTax,
    FinanceTransaction, GetAccountParams, GetAccountsParams, GetCashShiftParams,
    GetCashShiftTransactionParams, GetCashShiftTransactionsParams, GetCashShiftsParams,
    GetFinanceCategoriesParams, GetReportParams, GetTaxParams, GetTaxesParams,
    GetTransactionParams, GetTransactionsParams, OpenCashShiftParams,
    RemoveCashShiftTransactionParams, RemoveTaxParams, UpdateAccountParams,
    UpdateCashShiftTransactionParams, UpdateFinanceCategoryParams, UpdateTaxParams,
    UpdateTransactionsParams,
};
use crate::franchise::{parse_franchise_spot, FranchiseSpot, GetFranchiseSpotsParams};
use crate::incoming_orders::{
    parse_created_incoming_order, parse_incoming_order, parse_reservation_table,
    CreateIncomingOrderParams, CreateReservationParams, GetIncomingOrderParams,
    GetIncomingOrdersParams, GetOwnIncomingOrderParams, GetOwnIncomingOrdersParams,
    GetOwnReservationParams, GetOwnReservationsParams, GetReservationParams, GetReservationsParams,
    GetTablesForReservationParams, IncomingOrder, ReservationTable,
};
use crate::legal::{
    CreateLegalEntityParams, GetLegalEntitiesParams, GetLegalEntitySpotTaxesParams,
    LegalEntitiesPage, LegalEntity, LegalEntitySpotTaxes, UpdateLegalEntityParams,
    UpdateLegalEntitySpotTaxesParams,
};
use crate::menu::{
    parse_category, parse_ingredient, parse_ingredient_category, parse_prepack, parse_product,
    parse_product_price_ack, parse_response_bool, parse_response_id, parse_response_id_array,
    parse_success_ack, parse_workshop, Category, CreateCategoryIngredientsParams,
    CreateCategoryParams, CreateDishParams, CreateIngredientParams, CreateIngredientsParams,
    CreatePrepackParams, CreateProductParams, CreateWorkshopParams, GetCategoriesIngredientsParams,
    GetCategoriesParams, GetCategoryIngredientsParams, GetCategoryParams, GetIngredientParams,
    GetIngredientsParams, GetPrepackParams, GetPrepacksParams, GetProductParams, GetProductsParams,
    GetWorkshopParams, GetWorkshopsParams, Ingredient, IngredientCategory, Prepack, Product,
    ProductPriceItem, RecoverCategoryParams, RecoverDishParams, RecoverProductParams,
    RemoveCategoryIngredientsParams, RemoveCategoryParams, RemoveDishParams,
    RemoveIngredientParams, RemovePrepackParams, RemoveProductParams, RemoveWorkshopParams,
    UpdateCategoryIngredientsParams, UpdateCategoryParams, UpdateDishParams,
    UpdateIngredientParams, UpdateIngredientsParams, UpdatePrepackParams, UpdateProductParams,
    UpdateProductPriceParams, UpdateWorkshopParams, Workshop,
};
use crate::request::RequestSpec;
use crate::route::{legacy_path, orders_path, slash_path};
use crate::settings::{
    parse_account_settings, parse_order_source, parse_payment_method, AccountSettings,
    ChangeSettingsParams, CreatePaymentMethodParams, GetAllSettingsParams, GetOrderSourceParams,
    GetOrderSourcesParams, GetPaymentMethodParams, GetPaymentMethodsParams, OrderSource,
    PaymentMethod, RemovePaymentMethodParams, UpdatePaymentMethodParams,
};
use crate::spots::{
    parse_spot, parse_spot_hall, parse_spot_table, GetSpotParams, GetSpotTablesHallsParams,
    GetSpotsParams, GetTableHallTablesParams, Spot, SpotHall, SpotTable,
};
use crate::storage::{
    parse_ingredient_write_off, parse_inventory_ingredients, parse_manufacture,
    parse_manufactures_write_offs, parse_move, parse_pack, parse_report_movement, parse_storage,
    parse_storage_inventory, parse_storage_leftover, parse_success_bool_ack, parse_success_id_ack,
    parse_supplier, parse_supply, parse_supply_detail, parse_supply_ingredient_entry,
    parse_waste_detail, parse_waste_reason, parse_waste_summary, ButcheriesPage, Butchery,
    CreateButcheryParams, CreateManufactureParams, CreateMovingParams, CreatePackParams,
    CreateStorageParams, CreateSupplierParams, CreateSupplyParams, CreateWriteOffParams,
    DeleteButcheryParams, DeleteManufactureParams, DeleteMovingParams, DeleteSupplyParams,
    DeleteWriteOffParams, GetButcheriesParams, GetButcheryParams, GetIngredientWriteOffParams,
    GetInventoryIngredientsParams, GetManufactureParams, GetManufacturesParams,
    GetManufacturesWriteOffsParams, GetMoveParams, GetMovesParams, GetPackParams, GetPacksParams,
    GetReportMovementParams, GetStorageInventoriesParams, GetStorageLeftoversParams,
    GetStorageParams, GetStoragesParams, GetSuppliersParams, GetSuppliesParams,
    GetSupplyIngredientsParams, GetSupplyParams, GetWasteParams, GetWasteReasonsParams,
    GetWastesParams, IngredientWriteOff, InventoryIngredients, Manufacture, ManufacturesWriteOffs,
    Move, Pack, ReportMovement, Storage, StorageInventory, StorageLeftover, Supplier, Supply,
    SupplyDetail, SupplyIngredientEntry, UpdateButcheryParams, UpdateManufactureParams,
    UpdateMovingParams, UpdateStorageParams, UpdateSupplyParams, UpdateWriteOffParams, WasteDetail,
    WasteReason, WasteSummary,
};
use crate::transactions::{
    parse_added_transaction_product_ack, parse_created_order_ack, parse_created_transaction_ack,
    parse_dish_composition, parse_err_code_ack, parse_transactions_page,
    parse_transactions_write_offs_page, AddTransactionProductParams, ChangeClientParams,
    ChangeCommentParams, ChangeFiscalStatusParams, ChangeProductCommentParams,
    ChangeTransactionProductCountParams, CloseTransactionParams, CreateOrderParams,
    CreateTransactionParams, CreatedOrder, CreatedTransaction, DishComposition,
    GetTransactionDishCompositionParams, GetTransactionsListParams, GetTransactionsWriteOffsParams,
    RemoveTransactionParams, RemoveTransactionProductParams, TransactionsPage,
    TransactionsWriteOffsPage, UpdateTransactionParams,
};
use crate::transport::Executor;

pub struct Client {
    inner: Arc<Inner>,
}

struct Inner {
    executor: Executor,
}

impl Clone for Client {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl Client {
    pub fn new(token: impl Into<String>, config: ClientConfig) -> Result<Self, PosterError> {
        let token = token.into();
        if token.trim().is_empty() {
            return Err(PosterError::Blocked {
                reason: "token must not be empty".to_string(),
            });
        }
        Ok(Self {
            inner: Arc::new(Inner {
                executor: Executor::new(token, config)?,
            }),
        })
    }

    pub fn with_defaults(token: impl Into<String>) -> Result<Self, PosterError> {
        Self::new(token, ClientConfig::default())
    }

    pub async fn menu_get_categories(
        &self,
        params: &GetCategoriesParams,
    ) -> Result<Vec<Category>, PosterError> {
        let spec = RequestSpec::get(legacy_path("menu", "getCategories"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "menu.getCategories")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "menu.getCategories response missing `response` array".to_string(),
            });
        };
        items.iter().map(parse_category).collect()
    }

    pub async fn menu_get_category(
        &self,
        params: &GetCategoryParams,
    ) -> Result<Category, PosterError> {
        let spec = RequestSpec::get(legacy_path("menu", "getCategory"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "menu.getCategory")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "menu.getCategory response missing `response` object".to_string(),
            });
        };
        parse_category(response)
    }

    pub async fn menu_create_category(
        &self,
        params: &CreateCategoryParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "createCategory"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.createCategory")
            .await?;
        parse_response_id(&envelope, "menu.createCategory")
    }

    pub async fn menu_update_category(
        &self,
        params: &UpdateCategoryParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "updateCategory"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.updateCategory")
            .await?;
        parse_response_id(&envelope, "menu.updateCategory")
    }

    pub async fn menu_remove_category(
        &self,
        params: &RemoveCategoryParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "removeCategory"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.removeCategory")
            .await?;
        parse_response_bool(&envelope, "menu.removeCategory")
    }

    pub async fn menu_recover_category(
        &self,
        params: &RecoverCategoryParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "recoverCategory"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.recoverCategory")
            .await?;
        parse_response_bool(&envelope, "menu.recoverCategory")
    }

    pub async fn menu_get_products(
        &self,
        params: &GetProductsParams,
    ) -> Result<Vec<Product>, PosterError> {
        let spec = RequestSpec::get(legacy_path("menu", "getProducts"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "menu.getProducts")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "menu.getProducts response missing `response` array".to_string(),
            });
        };
        items.iter().map(parse_product).collect()
    }

    pub async fn menu_get_product(
        &self,
        params: &GetProductParams,
    ) -> Result<Option<Product>, PosterError> {
        let spec = RequestSpec::get(legacy_path("menu", "getProduct"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "menu.getProduct")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "menu.getProduct response missing `response` field".to_string(),
            });
        };
        // A missing or removed product is HTTP 200 with `response: false`,
        // not an error envelope.
        if let Some(found) = response.as_bool() {
            return if found {
                Err(PosterError::InvalidResponse {
                    reason: "menu.getProduct response is boolean true".to_string(),
                })
            } else {
                Ok(None)
            };
        }
        Ok(Some(parse_product(response)?))
    }

    pub async fn menu_create_product(
        &self,
        params: &CreateProductParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "createProduct"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.createProduct")
            .await?;
        parse_response_id(&envelope, "menu.createProduct")
    }

    pub async fn menu_update_product(
        &self,
        params: &UpdateProductParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "updateProduct"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.updateProduct")
            .await?;
        parse_response_id(&envelope, "menu.updateProduct")
    }

    pub async fn menu_remove_product(
        &self,
        params: &RemoveProductParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "removeProduct"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.removeProduct")
            .await?;
        parse_response_bool(&envelope, "menu.removeProduct")
    }

    pub async fn menu_recover_product(
        &self,
        params: &RecoverProductParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "recoverProduct"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.recoverProduct")
            .await?;
        parse_response_bool(&envelope, "menu.recoverProduct")
    }

    pub async fn menu_create_dish(&self, params: &CreateDishParams) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "createDish"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.createDish")
            .await?;
        parse_response_id(&envelope, "menu.createDish")
    }

    pub async fn menu_update_dish(&self, params: &UpdateDishParams) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "updateDish"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.updateDish")
            .await?;
        parse_response_id(&envelope, "menu.updateDish")
    }

    pub async fn menu_remove_dish(&self, params: &RemoveDishParams) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "removeDish"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.removeDish")
            .await?;
        parse_response_bool(&envelope, "menu.removeDish")
    }

    pub async fn menu_recover_dish(&self, params: &RecoverDishParams) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "recoverDish"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.recoverDish")
            .await?;
        parse_response_bool(&envelope, "menu.recoverDish")
    }

    pub async fn menu_get_prepacks(
        &self,
        params: &GetPrepacksParams,
    ) -> Result<Vec<Prepack>, PosterError> {
        let spec = RequestSpec::get(legacy_path("menu", "getPrepacks"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "menu.getPrepacks")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "menu.getPrepacks response missing `response` array".to_string(),
            });
        };
        items.iter().map(parse_prepack).collect()
    }

    pub async fn menu_get_prepack(
        &self,
        params: &GetPrepackParams,
    ) -> Result<Prepack, PosterError> {
        let spec = RequestSpec::get(legacy_path("menu", "getPrepack"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "menu.getPrepack")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "menu.getPrepack response missing `response` object".to_string(),
            });
        };
        // A nonexistent prepack is HTTP 200 with a flat error envelope
        // (error 32), not `response: false`; execute_read surfaces it.
        parse_prepack(response)
    }

    pub async fn menu_create_prepack(
        &self,
        params: &CreatePrepackParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "createPrepack"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.createPrepack")
            .await?;
        parse_response_id(&envelope, "menu.createPrepack")
    }

    pub async fn menu_update_prepack(
        &self,
        params: &UpdatePrepackParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "updatePrepack"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.updatePrepack")
            .await?;
        parse_response_id(&envelope, "menu.updatePrepack")
    }

    pub async fn menu_remove_prepack(
        &self,
        params: &RemovePrepackParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "removePrepack"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.removePrepack")
            .await?;
        parse_response_bool(&envelope, "menu.removePrepack")
    }

    pub async fn menu_get_ingredients(
        &self,
        params: &GetIngredientsParams,
    ) -> Result<Vec<Ingredient>, PosterError> {
        let spec = RequestSpec::get(legacy_path("menu", "getIngredients"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "menu.getIngredients")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "menu.getIngredients response missing response array".to_string(),
            });
        };
        items.iter().map(parse_ingredient).collect()
    }

    pub async fn menu_get_ingredient(
        &self,
        params: &GetIngredientParams,
    ) -> Result<Option<Ingredient>, PosterError> {
        let spec = RequestSpec::get(legacy_path("menu", "getIngredient"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "menu.getIngredient")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "menu.getIngredient response missing response field".to_string(),
            });
        };
        // A missing or removed ingredient is HTTP 200 with response false,
        // not an error envelope.
        if let Some(found) = response.as_bool() {
            return if found {
                Err(PosterError::InvalidResponse {
                    reason: "menu.getIngredient response is boolean true".to_string(),
                })
            } else {
                Ok(None)
            };
        }
        Ok(Some(parse_ingredient(response)?))
    }

    pub async fn menu_create_ingredients(
        &self,
        params: &CreateIngredientsParams,
    ) -> Result<Vec<i64>, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "createIngredients"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.createIngredients")
            .await?;
        parse_response_id_array(&envelope, "menu.createIngredients")
    }

    pub async fn menu_create_ingredient(
        &self,
        params: &CreateIngredientParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "createIngredient"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.createIngredient")
            .await?;
        parse_response_id(&envelope, "menu.createIngredient")
    }

    pub async fn menu_update_ingredients(
        &self,
        params: &UpdateIngredientsParams,
    ) -> Result<Vec<i64>, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "updateIngredients"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.updateIngredients")
            .await?;
        parse_response_id_array(&envelope, "menu.updateIngredients")
    }

    pub async fn menu_update_ingredient(
        &self,
        params: &UpdateIngredientParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "updateIngredient"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.updateIngredient")
            .await?;
        parse_response_id(&envelope, "menu.updateIngredient")
    }

    pub async fn menu_remove_ingredient(
        &self,
        params: &RemoveIngredientParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "removeIngredient"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.removeIngredient")
            .await?;
        parse_response_bool(&envelope, "menu.removeIngredient")
    }

    pub async fn menu_get_categories_ingredients(
        &self,
        params: &GetCategoriesIngredientsParams,
    ) -> Result<Vec<IngredientCategory>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("menu", "getCategoriesIngredients"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "menu.getCategoriesIngredients")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "menu.getCategoriesIngredients response missing `response` array"
                    .to_string(),
            });
        };
        items.iter().map(parse_ingredient_category).collect()
    }

    pub async fn menu_get_category_ingredients(
        &self,
        params: &GetCategoryIngredientsParams,
    ) -> Result<Option<IngredientCategory>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("menu", "getCategoryIngredients"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "menu.getCategoryIngredients")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "menu.getCategoryIngredients response missing `response` field".to_string(),
            });
        };
        // A nonexistent category is HTTP 200 with `response: false`,
        // not an error envelope.
        if let Some(found) = response.as_bool() {
            return if found {
                Err(PosterError::InvalidResponse {
                    reason: "menu.getCategoryIngredients response is boolean true".to_string(),
                })
            } else {
                Ok(None)
            };
        }
        Ok(Some(parse_ingredient_category(response)?))
    }

    pub async fn menu_create_category_ingredients(
        &self,
        params: &CreateCategoryIngredientsParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("menu", "createCategoryIngredients"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.createCategoryIngredients")
            .await?;
        parse_response_id(&envelope, "menu.createCategoryIngredients")
    }

    pub async fn menu_update_category_ingredients(
        &self,
        params: &UpdateCategoryIngredientsParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("menu", "updateCategoryIngredients"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.updateCategoryIngredients")
            .await?;
        parse_response_id(&envelope, "menu.updateCategoryIngredients")
    }

    pub async fn menu_remove_category_ingredients(
        &self,
        params: &RemoveCategoryIngredientsParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("menu", "removeCategoryIngredients"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.removeCategoryIngredients")
            .await?;
        parse_success_ack(&envelope, "menu.removeCategoryIngredients")
    }

    pub async fn menu_get_workshops(
        &self,
        params: &GetWorkshopsParams,
    ) -> Result<Vec<Workshop>, PosterError> {
        let spec = RequestSpec::get(legacy_path("menu", "getWorkshops"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "menu.getWorkshops")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "menu.getWorkshops response missing response array".to_string(),
            });
        };
        items.iter().map(parse_workshop).collect()
    }

    pub async fn menu_get_workshop(
        &self,
        params: &GetWorkshopParams,
    ) -> Result<Workshop, PosterError> {
        let spec = RequestSpec::get(legacy_path("menu", "getWorkshop"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "menu.getWorkshop")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "menu.getWorkshop response missing response object".to_string(),
            });
        };
        // A nonexistent workshop is HTTP 200 with a flat error envelope
        // (error 32), not response: false; execute_read surfaces it.
        parse_workshop(response)
    }

    pub async fn menu_create_workshop(
        &self,
        params: &CreateWorkshopParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "createWorkshop"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.createWorkshop")
            .await?;
        parse_response_id(&envelope, "menu.createWorkshop")
    }

    pub async fn menu_update_workshop(
        &self,
        params: &UpdateWorkshopParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "updateWorkshop"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.updateWorkshop")
            .await?;
        parse_response_id(&envelope, "menu.updateWorkshop")
    }

    pub async fn menu_remove_workshop(
        &self,
        params: &RemoveWorkshopParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("menu", "removeWorkshop"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.removeWorkshop")
            .await?;
        parse_response_bool(&envelope, "menu.removeWorkshop")
    }

    pub async fn menu_update_product_price(
        &self,
        params: &UpdateProductPriceParams,
    ) -> Result<bool, PosterError> {
        // Every price-bearing update needs a complete target per the
        // documented menu operation: the single form requires
        // spot_id ("required parameter when product_id is passed") plus a
        // price; each products entry needs id + spot_id + price; each
        // modifications entry needs id + spot_id ("required parameter for
        // product modification") + price. Poster still answers
        // {"success":1} to incomplete shapes (e.g. product_id only, or a
        // bare price), so reject them locally rather than confirm a write
        // that may not have happened.
        let single_complete = params.price.is_some() && params.spot_id.is_some();
        let entries_complete = |items: &Option<Vec<ProductPriceItem>>| {
            items.as_deref().unwrap_or(&[]).iter().all(|item| {
                item.price.is_none()
                    || (item.id.is_some() && item.spot_id.is_some() && item.price.is_some())
            })
        };
        let has_complete_update = single_complete
            || params
                .products
                .iter()
                .chain(params.modifications.iter())
                .flatten()
                .any(|item| item.price.is_some() && item.id.is_some() && item.spot_id.is_some());
        // Completeness is per-component, not a disjunction: a price-bearing
        // single form without spot_id blocks even when a complete batch
        // entry is also present.
        let single_incomplete = params.price.is_some() && !params.spot_id.is_some();
        if single_incomplete
            || !entries_complete(&params.products)
            || !entries_complete(&params.modifications)
            || !has_complete_update
        {
            return Err(PosterError::Blocked {
                reason: "updateProductPrice request has no complete price-bearing target"
                    .to_string(),
            });
        }
        let spec = RequestSpec::post(
            legacy_path("menu", "updateProductPrice"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "menu.updateProductPrice")
            .await?;
        parse_product_price_ack(&envelope, "menu.updateProductPrice")
    }

    pub async fn storage_get_manufactures(
        &self,
        params: &GetManufacturesParams,
    ) -> Result<Vec<Manufacture>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("storage", "getManufactures"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getManufactures")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getManufactures response missing response array".to_string(),
            });
        };
        items.iter().map(parse_manufacture).collect()
    }

    pub async fn storage_get_manufacture(
        &self,
        params: &GetManufactureParams,
    ) -> Result<Manufacture, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("storage", "getManufacture"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getManufacture")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getManufacture response missing response object".to_string(),
            });
        };
        parse_manufacture(response)
    }

    pub async fn storage_get_manufactures_write_offs(
        &self,
        params: &GetManufacturesWriteOffsParams,
    ) -> Result<ManufacturesWriteOffs, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("storage", "getManufacturesWriteOffs"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getManufacturesWriteOffs")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getManufacturesWriteOffs response missing response object"
                    .to_string(),
            });
        };
        parse_manufactures_write_offs(response)
    }

    pub async fn storage_create_manufacture(
        &self,
        params: &CreateManufactureParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("storage", "createManufacture"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.createManufacture")
            .await?;
        parse_response_id(&envelope, "storage.createManufacture")
    }

    pub async fn storage_update_manufacture(
        &self,
        params: &UpdateManufactureParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("storage", "updateManufacture"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.updateManufacture")
            .await?;
        parse_response_id(&envelope, "storage.updateManufacture")
    }

    pub async fn storage_delete_manufacture(
        &self,
        params: &DeleteManufactureParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("storage", "deleteManufacture"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.deleteManufacture")
            .await?;
        parse_response_bool(&envelope, "storage.deleteManufacture")
    }

    pub async fn storage_get_moves(
        &self,
        params: &GetMovesParams,
    ) -> Result<Vec<Move>, PosterError> {
        let spec = RequestSpec::get(legacy_path("storage", "getMoves"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getMoves")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getMoves response missing response array".to_string(),
            });
        };
        items.iter().map(parse_move).collect()
    }

    pub async fn storage_get_move(&self, params: &GetMoveParams) -> Result<Vec<Move>, PosterError> {
        let spec = RequestSpec::get(legacy_path("storage", "getMove"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getMove")
            .await?;
        // The live wire returns an array holding the transfer, not a bare object.
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getMove response missing response array".to_string(),
            });
        };
        items.iter().map(parse_move).collect()
    }

    pub async fn storage_create_moving(
        &self,
        params: &CreateMovingParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "createMoving"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.createMoving")
            .await?;
        parse_success_id_ack(&envelope, "storage.createMoving")
    }

    pub async fn storage_update_moving(
        &self,
        params: &UpdateMovingParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "updateMoving"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.updateMoving")
            .await?;
        parse_success_id_ack(&envelope, "storage.updateMoving")
    }

    pub async fn storage_delete_moving(
        &self,
        params: &DeleteMovingParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "deleteMoving"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.deleteMoving")
            .await?;
        parse_success_bool_ack(&envelope, "storage.deleteMoving")
    }

    pub async fn storage_get_supplies(
        &self,
        params: &GetSuppliesParams,
    ) -> Result<Vec<Supply>, PosterError> {
        let spec = RequestSpec::get(legacy_path("storage", "getSupplies"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getSupplies")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getSupplies response missing response array".to_string(),
            });
        };
        items.iter().map(parse_supply).collect()
    }

    pub async fn storage_get_supply(
        &self,
        params: &GetSupplyParams,
    ) -> Result<SupplyDetail, PosterError> {
        let spec = RequestSpec::get(legacy_path("storage", "getSupply"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getSupply")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getSupply response missing response object".to_string(),
            });
        };
        parse_supply_detail(response)
    }

    pub async fn storage_get_supply_ingredients(
        &self,
        params: &GetSupplyIngredientsParams,
    ) -> Result<Vec<SupplyIngredientEntry>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("storage", "getSupplyIngredients"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getSupplyIngredients")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getSupplyIngredients response missing response array".to_string(),
            });
        };
        items.iter().map(parse_supply_ingredient_entry).collect()
    }

    pub async fn storage_create_supply(
        &self,
        params: &CreateSupplyParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "createSupply"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.createSupply")
            .await?;
        parse_success_id_ack(&envelope, "storage.createSupply")
    }

    pub async fn storage_update_supply(
        &self,
        params: &UpdateSupplyParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "updateSupply"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.updateSupply")
            .await?;
        parse_success_id_ack(&envelope, "storage.updateSupply")
    }

    pub async fn storage_delete_supply(
        &self,
        params: &DeleteSupplyParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "deleteSupply"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.deleteSupply")
            .await?;
        parse_success_bool_ack(&envelope, "storage.deleteSupply")
    }

    pub async fn storage_get_suppliers(
        &self,
        params: &GetSuppliersParams,
    ) -> Result<Vec<Supplier>, PosterError> {
        let spec = RequestSpec::get(legacy_path("storage", "getSuppliers"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getSuppliers")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getSuppliers response missing response array".to_string(),
            });
        };
        items.iter().map(parse_supplier).collect()
    }

    pub async fn storage_create_supplier(
        &self,
        params: &CreateSupplierParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "createSupplier"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.createSupplier")
            .await?;
        parse_response_id(&envelope, "storage.createSupplier")
    }

    pub async fn storage_get_ingredient_write_off(
        &self,
        params: &GetIngredientWriteOffParams,
    ) -> Result<Vec<IngredientWriteOff>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("storage", "getIngredientWriteOff"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getIngredientWriteOff")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getIngredientWriteOff response missing response array".to_string(),
            });
        };
        items.iter().map(parse_ingredient_write_off).collect()
    }

    pub async fn storage_create_write_off(
        &self,
        params: &CreateWriteOffParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "createWriteOff"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.createWriteOff")
            .await?;
        parse_success_id_ack(&envelope, "storage.createWriteOff")
    }

    pub async fn storage_update_write_off(
        &self,
        params: &UpdateWriteOffParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "updateWriteOff"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.updateWriteOff")
            .await?;
        parse_success_id_ack(&envelope, "storage.updateWriteOff")
    }

    pub async fn storage_delete_write_off(
        &self,
        params: &DeleteWriteOffParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "deleteWriteOff"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.deleteWriteOff")
            .await?;
        parse_success_bool_ack(&envelope, "storage.deleteWriteOff")
    }

    pub async fn storage_get_wastes(
        &self,
        params: &GetWastesParams,
    ) -> Result<Vec<WasteSummary>, PosterError> {
        let spec = RequestSpec::get(legacy_path("storage", "getWastes"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getWastes")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getWastes response missing response array".to_string(),
            });
        };
        items.iter().map(parse_waste_summary).collect()
    }

    pub async fn storage_get_waste(
        &self,
        params: &GetWasteParams,
    ) -> Result<WasteDetail, PosterError> {
        let spec = RequestSpec::get(legacy_path("storage", "getWaste"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getWaste")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getWaste response missing response object".to_string(),
            });
        };
        parse_waste_detail(response)
    }

    pub async fn storage_get_waste_reasons(
        &self,
        params: &GetWasteReasonsParams,
    ) -> Result<Vec<WasteReason>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("storage", "getWasteReasons"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getWasteReasons")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getWasteReasons response missing response array".to_string(),
            });
        };
        items.iter().map(parse_waste_reason).collect()
    }

    pub async fn storage_get_storages(
        &self,
        params: &GetStoragesParams,
    ) -> Result<Vec<Storage>, PosterError> {
        let spec = RequestSpec::get(legacy_path("storage", "getStorages"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getStorages")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getStorages response missing response array".to_string(),
            });
        };
        items.iter().map(parse_storage).collect()
    }

    pub async fn storage_get_storage(
        &self,
        params: &GetStorageParams,
    ) -> Result<Storage, PosterError> {
        let spec = RequestSpec::get(legacy_path("storage", "getStorage"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getStorage")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getStorage response missing response object".to_string(),
            });
        };
        parse_storage(response)
    }

    pub async fn storage_create_storage(
        &self,
        params: &CreateStorageParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "createStorage"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.createStorage")
            .await?;
        parse_response_id(&envelope, "storage.createStorage")
    }

    pub async fn storage_update_storage(
        &self,
        params: &UpdateStorageParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "updateStorage"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.updateStorage")
            .await?;
        parse_response_id(&envelope, "storage.updateStorage")
    }

    pub async fn storage_get_packs(
        &self,
        params: &GetPacksParams,
    ) -> Result<Vec<Pack>, PosterError> {
        let spec = RequestSpec::get(legacy_path("storage", "getPacks"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getPacks")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getPacks response missing response array".to_string(),
            });
        };
        items.iter().map(parse_pack).collect()
    }

    pub async fn storage_get_pack(&self, params: &GetPackParams) -> Result<Pack, PosterError> {
        let spec = RequestSpec::get(legacy_path("storage", "getPack"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getPack")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getPack response missing response object".to_string(),
            });
        };
        parse_pack(response)
    }

    pub async fn storage_create_pack(&self, params: &CreatePackParams) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("storage", "createPack"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "storage.createPack")
            .await?;
        parse_response_id(&envelope, "storage.createPack")
    }

    pub async fn storage_get_storage_inventories(
        &self,
        params: &GetStorageInventoriesParams,
    ) -> Result<Vec<StorageInventory>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("storage", "getStorageInventories"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getStorageInventories")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getStorageInventories response missing response array".to_string(),
            });
        };
        items.iter().map(parse_storage_inventory).collect()
    }

    pub async fn storage_get_inventory_ingredients(
        &self,
        params: &GetInventoryIngredientsParams,
    ) -> Result<InventoryIngredients, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("storage", "getInventoryIngredients"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getInventoryIngredients")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getInventoryIngredients response missing response object"
                    .to_string(),
            });
        };
        parse_inventory_ingredients(response)
    }

    pub async fn storage_get_storage_leftovers(
        &self,
        params: &GetStorageLeftoversParams,
    ) -> Result<Vec<StorageLeftover>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("storage", "getStorageLeftovers"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getStorageLeftovers")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getStorageLeftovers response missing response array".to_string(),
            });
        };
        items.iter().map(parse_storage_leftover).collect()
    }

    pub async fn storage_get_report_movement(
        &self,
        params: &GetReportMovementParams,
    ) -> Result<Vec<ReportMovement>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("storage", "getReportMovement"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "storage.getReportMovement")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "storage.getReportMovement response missing response array".to_string(),
            });
        };
        items.iter().map(parse_report_movement).collect()
    }

    pub async fn clients_get_clients(
        &self,
        params: &GetClientsParams,
    ) -> Result<Vec<ClientRecord>, PosterError> {
        let spec = RequestSpec::get(legacy_path("clients", "getClients"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "clients.getClients")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "clients.getClients response missing response array".to_string(),
            });
        };
        items.iter().map(parse_client).collect()
    }

    pub async fn clients_get_client(
        &self,
        params: &GetClientParams,
    ) -> Result<Vec<ClientRecord>, PosterError> {
        let spec = RequestSpec::get(legacy_path("clients", "getClient"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "clients.getClient")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "clients.getClient response missing response array".to_string(),
            });
        };
        items.iter().map(parse_client).collect()
    }

    pub async fn clients_create_client(
        &self,
        params: &CreateClientParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("clients", "createClient"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.createClient")
            .await?;
        parse_response_id(&envelope, "clients.createClient")
    }

    pub async fn clients_create_clients(
        &self,
        params: &CreateClientsParams,
    ) -> Result<Vec<i64>, PosterError> {
        let spec = RequestSpec::post(legacy_path("clients", "createClients"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.createClients")
            .await?;
        parse_response_id_array(&envelope, "clients.createClients")
    }

    pub async fn clients_update_client(
        &self,
        params: &UpdateClientParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("clients", "updateClient"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.updateClient")
            .await?;
        parse_response_id(&envelope, "clients.updateClient")
    }

    pub async fn clients_remove_client(
        &self,
        params: &RemoveClientParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("clients", "removeClient"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.removeClient")
            .await?;
        parse_response_bool(&envelope, "clients.removeClient")
    }

    pub async fn clients_remove_clients(
        &self,
        params: &RemoveClientsParams,
    ) -> Result<Vec<i64>, PosterError> {
        let spec = RequestSpec::post(legacy_path("clients", "removeClients"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.removeClients")
            .await?;
        parse_response_id_array(&envelope, "clients.removeClients")
    }

    pub async fn clients_change_client_bonus(
        &self,
        params: &ChangeClientBonusParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("clients", "changeClientBonus"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.changeClientBonus")
            .await?;
        parse_response_id(&envelope, "clients.changeClientBonus")
    }

    pub async fn clients_change_client_payed_sum(
        &self,
        params: &ChangeClientPayedSumParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("clients", "changeClientPayedSum"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.changeClientPayedSum")
            .await?;
        parse_response_id(&envelope, "clients.changeClientPayedSum")
    }

    pub async fn clients_set_1c_client_id(
        &self,
        params: &Set1cClientIdParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("clients", "set1cClientId"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.set1cClientId")
            .await?;
        parse_set1c_ack(&envelope, "clients.set1cClientId")
    }

    pub async fn clients_get_clients_accumulations(
        &self,
        params: &GetClientsAccumulationsParams,
    ) -> Result<Vec<ClientAccumulation>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("clients", "getClientsAccumulations"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "clients.getClientsAccumulations")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "clients.getClientsAccumulations response missing response array"
                    .to_string(),
            });
        };
        items.iter().map(parse_client_accumulation).collect()
    }

    pub async fn clients_get_clients_prizes(
        &self,
        params: &GetClientsPrizesParams,
    ) -> Result<Vec<ClientPrize>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("clients", "getClientsPrizes"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "clients.getClientsPrizes")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "clients.getClientsPrizes response missing response array".to_string(),
            });
        };
        items.iter().map(parse_client_prize).collect()
    }

    pub async fn clients_get_feedbacks_stats(
        &self,
        params: &GetFeedbacksStatsParams,
    ) -> Result<FeedbacksStats, PosterError> {
        let spec = RequestSpec::get(slash_path("feedbacks/stats"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "clients.getFeedbacksStats")
            .await?;
        parse_feedbacks_stats(&envelope)
    }

    pub async fn clients_get_groups(
        &self,
        params: &GetGroupsParams,
    ) -> Result<Vec<ClientGroup>, PosterError> {
        let spec = RequestSpec::get(legacy_path("clients", "getGroups"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "clients.getGroups")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "clients.getGroups response missing response array".to_string(),
            });
        };
        items.iter().map(parse_client_group).collect()
    }

    pub async fn clients_get_group(
        &self,
        params: &GetGroupParams,
    ) -> Result<ClientGroup, PosterError> {
        let spec = RequestSpec::get(legacy_path("clients", "getGroup"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "clients.getGroup")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "clients.getGroup response missing `response` object".to_string(),
            });
        };
        parse_client_group(response)
    }

    pub async fn clients_create_group(
        &self,
        params: &CreateGroupParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("clients", "createGroup"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.createGroup")
            .await?;
        parse_response_id(&envelope, "clients.createGroup")
    }

    pub async fn clients_update_group(
        &self,
        params: &UpdateGroupParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("clients", "updateGroup"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.updateGroup")
            .await?;
        parse_response_id(&envelope, "clients.updateGroup")
    }

    pub async fn clients_remove_group(
        &self,
        params: &RemoveGroupParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("clients", "removeGroup"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.removeGroup")
            .await?;
        parse_response_bool(&envelope, "clients.removeGroup")
    }

    pub async fn clients_get_promotions(
        &self,
        params: &GetPromotionsParams,
    ) -> Result<Vec<Promotion>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("clients", "getPromotions"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "clients.getPromotions")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "clients.getPromotions response missing response array".to_string(),
            });
        };
        items.iter().map(parse_promotion).collect()
    }

    pub async fn clients_get_promotion(
        &self,
        _params: &GetPromotionParams,
    ) -> Result<Promotion, PosterError> {
        Err(PosterError::Blocked {
            reason: "Account has 0 promotions and there is no createPromotion endpoint, so no synthetic promotion can be created; invalid ids return error 32.".to_string(),
        })
    }

    pub async fn clients_remove_promotion(
        &self,
        _params: &RemovePromotionParams,
    ) -> Result<bool, PosterError> {
        Err(PosterError::Blocked {
            reason: "No way to create a synthetic promotion, and removing a pre-existing promotion is irreversible; invalid-id probes return error 32.".to_string(),
        })
    }

    pub async fn clients_get_loyalty_rules(
        &self,
        params: &GetLoyaltyRulesParams,
    ) -> Result<Vec<LoyaltyRule>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("clients", "getLoyaltyRules"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "clients.getLoyaltyRules")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "clients.getLoyaltyRules response missing response array".to_string(),
            });
        };
        items.iter().map(parse_loyalty_rule).collect()
    }

    pub async fn clients_create_loyalty_rules(
        &self,
        params: &CreateLoyaltyRulesParams,
    ) -> Result<Vec<i64>, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("clients", "createLoyaltyRules"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.createLoyaltyRules")
            .await?;
        parse_response_id_array(&envelope, "clients.createLoyaltyRules")
    }

    pub async fn clients_update_loyalty_rules(
        &self,
        params: &UpdateLoyaltyRulesParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("clients", "updateLoyaltyRules"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.updateLoyaltyRules")
            .await?;
        parse_response_bool(&envelope, "clients.updateLoyaltyRules")
    }

    pub async fn clients_remove_loyalty_rules(
        &self,
        params: &RemoveLoyaltyRulesParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("clients", "removeLoyaltyRules"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "clients.removeLoyaltyRules")
            .await?;
        parse_response_bool(&envelope, "clients.removeLoyaltyRules")
    }

    pub async fn access_get_employees(
        &self,
        params: &GetEmployeesParams,
    ) -> Result<Vec<Employee>, PosterError> {
        let spec = RequestSpec::get(legacy_path("access", "getEmployees"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "access.getEmployees")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "access.getEmployees response missing response array".to_string(),
            });
        };
        items.iter().map(parse_employee).collect()
    }

    pub async fn access_get_tablets(
        &self,
        params: &GetTabletsParams,
    ) -> Result<Vec<Tablet>, PosterError> {
        let spec = RequestSpec::get(legacy_path("access", "getTablets"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "access.getTablets")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "access.getTablets response missing response array".to_string(),
            });
        };
        items.iter().map(parse_tablet).collect()
    }

    pub async fn access_get_spots(
        &self,
        params: &GetAccessSpotsParams,
    ) -> Result<Vec<AccessSpot>, PosterError> {
        let spec = RequestSpec::get(legacy_path("access", "getSpots"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "access.getSpots")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "access.getSpots response missing response array".to_string(),
            });
        };
        items.iter().map(parse_access_spot).collect()
    }
    // BLOCKED stub: there is no deleteEmployee method, so a created
    // employee could not be cleaned up. Other blocked families have
    // distinct reasons (e.g. butcheries are pricing-plan restricted).
    // The first statement returns the contract's blocked_reason verbatim
    // and no request is ever made.
    pub async fn access_create_employee(
        &self,
        _params: &CreateEmployeeParams,
    ) -> Result<i64, PosterError> {
        Err(PosterError::Blocked {
            reason: "No deleteEmployee method exists, so a created employee cannot be cleaned up; validation probing was stopped before completion because a successful create would be permanent.".to_string(),
        })
    }

    pub async fn access_update_employee(
        &self,
        _params: &UpdateEmployeeParams,
    ) -> Result<i64, PosterError> {
        Err(PosterError::Blocked {
            reason: "No disposable employee can be created (no deleteEmployee) and pre-existing employees must never be edited; only unknown-id error 32 probes were possible.".to_string(),
        })
    }

    pub async fn access_update_tablet(
        &self,
        _params: &UpdateTabletParams,
    ) -> Result<i64, PosterError> {
        Err(PosterError::Blocked {
            reason: "No createTablet method exists, so no disposable register can be created for a valid update; only unknown-id error 32 probes were possible.".to_string(),
        })
    }

    pub async fn access_update_spot(&self, _params: &UpdateSpotParams) -> Result<i64, PosterError> {
        Err(PosterError::Blocked {
            reason: "No createSpot method exists, so no disposable location can be created for a valid update; only unknown-id error 32 probes were possible.".to_string(),
        })
    }
    pub async fn storage_get_butcheries(
        &self,
        _params: &GetButcheriesParams,
    ) -> Result<ButcheriesPage, PosterError> {
        Err(PosterError::Blocked {
            reason: "HTTP 200 flat error 512 'Pricing plan restriction' - the test account's tariff plan does not include this feature.".to_string(),
        })
    }
    pub async fn storage_get_butchery(
        &self,
        _params: &GetButcheryParams,
    ) -> Result<Butchery, PosterError> {
        Err(PosterError::Blocked {
            reason: "HTTP 200 flat error 512 'Pricing plan restriction' - the test account's tariff plan does not include this feature.".to_string(),
        })
    }
    pub async fn storage_create_butchery(
        &self,
        _params: &CreateButcheryParams,
    ) -> Result<Butchery, PosterError> {
        Err(PosterError::Blocked {
            reason: "HTTP 200 flat error 512 'Pricing plan restriction' - the test account's tariff plan does not include this feature.".to_string(),
        })
    }
    pub async fn storage_update_butchery(
        &self,
        _params: &UpdateButcheryParams,
    ) -> Result<Butchery, PosterError> {
        Err(PosterError::Blocked {
            reason: "HTTP 200 flat error 512 'Pricing plan restriction' - the test account's tariff plan does not include this feature.".to_string(),
        })
    }
    pub async fn storage_delete_butchery(
        &self,
        _params: &DeleteButcheryParams,
    ) -> Result<bool, PosterError> {
        Err(PosterError::Blocked {
            reason: "HTTP 200 flat error 512 'Pricing plan restriction' - the test account's tariff plan does not include this feature.".to_string(),
        })
    }
    pub async fn clients_add_clients_accumulations(
        &self,
        _params: &AddClientsAccumulationsParams,
    ) -> Result<bool, PosterError> {
        Err(PosterError::Blocked {
            reason: "Success requires a real accumulation/promotion/client linkage; fabricating ids for a pre-existing client is prohibited and no synthetic accumulation exists.".to_string(),
        })
    }

    pub async fn clients_add_ewallet_payment(
        &self,
        _params: &AddEWalletPaymentParams,
    ) -> Result<i64, PosterError> {
        Err(PosterError::Blocked {
            reason: "E-wallet appears disabled at account level: JSON, query-param and form POSTs all returned error 32 'client_id is undefined' even for a synthetic client in a use_ewallet=1 group.".to_string(),
        })
    }

    pub async fn clients_add_ewallet_transaction(
        &self,
        _params: &AddEWalletTransactionParams,
    ) -> Result<i64, PosterError> {
        Err(PosterError::Blocked {
            reason: "E-wallet appears disabled at account level: JSON, query-param and form POSTs all returned error 32 'client_id is undefined' even for a synthetic client in a use_ewallet=1 group.".to_string(),
        })
    }

    pub async fn clients_send_sms(&self, _params: &SendSmsParams) -> Result<bool, PosterError> {
        Err(PosterError::Blocked {
            reason:
                "Safety rule: the method was never called because it would send a real (paid) SMS."
                    .to_string(),
        })
    }

    pub async fn clients_feedbacks(&self, _params: &FeedbacksParams) -> Result<bool, PosterError> {
        Err(PosterError::Blocked {
            reason: "Success requires a real transaction_id; no safely removable synthetic feedback path was available (empty-body probe returned error 34 'rating is empty').".to_string(),
        })
    }
    pub async fn incoming_orders_create_incoming_order(
        &self,
        params: &CreateIncomingOrderParams,
    ) -> Result<IncomingOrder, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("incomingOrders", "createIncomingOrder"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "incomingOrders.createIncomingOrder")
            .await?;
        parse_created_incoming_order(&envelope, "incomingOrders.createIncomingOrder")
    }

    pub async fn incoming_orders_get_incoming_orders(
        &self,
        params: &GetIncomingOrdersParams,
    ) -> Result<Vec<IncomingOrder>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("incomingOrders", "getIncomingOrders"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "incomingOrders.getIncomingOrders")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "incomingOrders.getIncomingOrders response missing response array"
                    .to_string(),
            });
        };
        items.iter().map(parse_incoming_order).collect()
    }

    pub async fn incoming_orders_get_incoming_order(
        &self,
        params: &GetIncomingOrderParams,
    ) -> Result<IncomingOrder, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("incomingOrders", "getIncomingOrder"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "incomingOrders.getIncomingOrder")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "incomingOrders.getIncomingOrder response missing `response` object"
                    .to_string(),
            });
        };
        parse_incoming_order(response)
    }

    pub async fn incoming_orders_get_own_incoming_orders(
        &self,
        params: &GetOwnIncomingOrdersParams,
    ) -> Result<Vec<IncomingOrder>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("incomingOrders", "getOwnIncomingOrders"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "incomingOrders.getOwnIncomingOrders")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "incomingOrders.getOwnIncomingOrders response missing response array"
                    .to_string(),
            });
        };
        items.iter().map(parse_incoming_order).collect()
    }

    pub async fn incoming_orders_get_own_incoming_order(
        &self,
        params: &GetOwnIncomingOrderParams,
    ) -> Result<IncomingOrder, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("incomingOrders", "getOwnIncomingOrder"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "incomingOrders.getOwnIncomingOrder")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "incomingOrders.getOwnIncomingOrder response missing `response` object"
                    .to_string(),
            });
        };
        parse_incoming_order(response)
    }

    pub async fn incoming_orders_create_reservation(
        &self,
        _params: &CreateReservationParams,
    ) -> Result<IncomingOrder, PosterError> {
        Err(PosterError::Blocked {
            reason: "Account pricing plan returns error 512 'Pricing plan restriction' even with a valid free table, future date and duration 3600.".to_string(),
        })
    }

    pub async fn incoming_orders_get_tables_for_reservation(
        &self,
        params: &GetTablesForReservationParams,
    ) -> Result<Vec<ReservationTable>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("incomingOrders", "getTablesForReservation"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "incomingOrders.getTablesForReservation")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "incomingOrders.getTablesForReservation response missing `response` object"
                    .to_string(),
            });
        };
        let Some(tables) = response.get("freeTables").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "incomingOrders.getTablesForReservation response missing freeTables array"
                    .to_string(),
            });
        };
        tables.iter().map(parse_reservation_table).collect()
    }

    pub async fn incoming_orders_get_reservations(
        &self,
        params: &GetReservationsParams,
    ) -> Result<Vec<IncomingOrder>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("incomingOrders", "getReservations"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "incomingOrders.getReservations")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "incomingOrders.getReservations response missing response array"
                    .to_string(),
            });
        };
        items.iter().map(parse_incoming_order).collect()
    }

    pub async fn incoming_orders_get_reservation(
        &self,
        _params: &GetReservationParams,
    ) -> Result<IncomingOrder, PosterError> {
        Err(PosterError::Blocked {
            reason: "Only invalid-id probes were possible (error 42); no reservation could be created due to the error 512 pricing-plan restriction on createReservation.".to_string(),
        })
    }

    pub async fn incoming_orders_get_own_reservations(
        &self,
        params: &GetOwnReservationsParams,
    ) -> Result<Vec<IncomingOrder>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("incomingOrders", "getOwnReservations"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "incomingOrders.getOwnReservations")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "incomingOrders.getOwnReservations response missing response array"
                    .to_string(),
            });
        };
        items.iter().map(parse_incoming_order).collect()
    }

    pub async fn incoming_orders_get_own_reservation(
        &self,
        _params: &GetOwnReservationParams,
    ) -> Result<IncomingOrder, PosterError> {
        Err(PosterError::Blocked {
            reason: "Only invalid-id probes were possible (error 42); no reservation could be created due to the error 512 pricing-plan restriction on createReservation.".to_string(),
        })
    }

    pub async fn finance_get_cash_shifts(
        &self,
        params: &GetCashShiftsParams,
    ) -> Result<Vec<CashShift>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("finance", "getCashShifts"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "finance.getCashShifts")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "finance.getCashShifts response missing response array".to_string(),
            });
        };
        items.iter().map(parse_cash_shift).collect()
    }

    pub async fn finance_get_cash_shift(
        &self,
        params: &GetCashShiftParams,
    ) -> Result<CashShift, PosterError> {
        let spec = RequestSpec::get(legacy_path("finance", "getCashShift"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "finance.getCashShift")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "finance.getCashShift response missing response object".to_string(),
            });
        };
        parse_cash_shift(response)
    }

    pub async fn finance_open_cash_shift(
        &self,
        params: &OpenCashShiftParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("finance", "openCashShift"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.openCashShift")
            .await?;
        parse_response_object_id(&envelope, "finance.openCashShift", "cash_shift_id")
    }

    pub async fn finance_close_cash_shift(
        &self,
        params: &CloseCashShiftParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("finance", "closeCashShift"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.closeCashShift")
            .await?;
        parse_response_bool_ack(&envelope, "finance.closeCashShift")
    }

    pub async fn finance_get_cash_shift_transactions(
        &self,
        params: &GetCashShiftTransactionsParams,
    ) -> Result<Vec<CashShiftTransaction>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("finance", "getCashShiftTransactions"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "finance.getCashShiftTransactions")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "finance.getCashShiftTransactions response missing response array"
                    .to_string(),
            });
        };
        items.iter().map(parse_cash_shift_transaction).collect()
    }

    pub async fn finance_get_cash_shift_transaction(
        &self,
        params: &GetCashShiftTransactionParams,
    ) -> Result<CashShiftTransaction, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("finance", "getCashShiftTransaction"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "finance.getCashShiftTransaction")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "finance.getCashShiftTransaction response missing response object"
                    .to_string(),
            });
        };
        parse_cash_shift_transaction(response)
    }

    pub async fn finance_create_cash_shift_transaction(
        &self,
        params: &CreateCashShiftTransactionParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("finance", "createCashShiftTransaction"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.createCashShiftTransaction")
            .await?;
        parse_response_object_id(
            &envelope,
            "finance.createCashShiftTransaction",
            "cash_shift_transaction_id",
        )
    }

    pub async fn finance_update_cash_shift_transaction(
        &self,
        _params: &UpdateCashShiftTransactionParams,
    ) -> Result<i64, PosterError> {
        Err(PosterError::Blocked {
            reason: "Real synthetic-shift transactions returned nested error 52 'The time should be in cash shift period' for both time = creation time and creation + 1 minute; update behaviour is unresolved.".to_string(),
        })
    }

    pub async fn finance_remove_cash_shift_transaction(
        &self,
        params: &RemoveCashShiftTransactionParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("finance", "removeCashShiftTransaction"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.removeCashShiftTransaction")
            .await?;
        parse_response_bool_ack(&envelope, "finance.removeCashShiftTransaction")
    }

    pub async fn finance_get_transactions(
        &self,
        params: &GetTransactionsParams,
    ) -> Result<Vec<FinanceTransaction>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("finance", "getTransactions"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "finance.getTransactions")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "finance.getTransactions response missing response array".to_string(),
            });
        };
        items.iter().map(parse_finance_transaction).collect()
    }

    pub async fn finance_get_transaction(
        &self,
        params: &GetTransactionParams,
    ) -> Result<FinanceTransaction, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("finance", "getTransaction"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "finance.getTransaction")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "finance.getTransaction response missing response object".to_string(),
            });
        };
        parse_finance_transaction(response)
    }

    pub async fn finance_create_transactions(
        &self,
        params: &CreateTransactionsParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("finance", "createTransactions"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.createTransactions")
            .await?;
        parse_response_number_id(&envelope, "finance.createTransactions")
    }

    pub async fn finance_update_transactions(
        &self,
        params: &UpdateTransactionsParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("finance", "updateTransactions"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.updateTransactions")
            .await?;
        parse_response_number_id(&envelope, "finance.updateTransactions")
    }

    pub async fn finance_get_accounts(
        &self,
        params: &GetAccountsParams,
    ) -> Result<Vec<FinanceAccount>, PosterError> {
        let spec = RequestSpec::get(legacy_path("finance", "getAccounts"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "finance.getAccounts")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "finance.getAccounts response missing response array".to_string(),
            });
        };
        items.iter().map(parse_finance_account).collect()
    }

    pub async fn finance_get_account(
        &self,
        params: &GetAccountParams,
    ) -> Result<FinanceAccount, PosterError> {
        let spec = RequestSpec::get(legacy_path("finance", "getAccount"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "finance.getAccount")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "finance.getAccount response missing response object".to_string(),
            });
        };
        parse_finance_account(response)
    }

    pub async fn finance_create_account(
        &self,
        params: &CreateAccountParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("finance", "createAccount"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.createAccount")
            .await?;
        parse_response_bare_id(&envelope, "finance.createAccount")
    }

    pub async fn finance_update_account(
        &self,
        params: &UpdateAccountParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("finance", "updateAccount"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.updateAccount")
            .await?;
        parse_response_bare_id(&envelope, "finance.updateAccount")
    }

    pub async fn finance_get_categories(
        &self,
        params: &GetFinanceCategoriesParams,
    ) -> Result<Vec<FinanceCategory>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("finance", "getCategories"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "finance.getCategories")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "finance.getCategories response missing response array".to_string(),
            });
        };
        items.iter().map(parse_finance_category).collect()
    }

    pub async fn finance_create_category(
        &self,
        params: &CreateFinanceCategoryParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("finance", "createCategory"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.createCategory")
            .await?;
        parse_response_bare_id(&envelope, "finance.createCategory")
    }

    pub async fn finance_update_category(
        &self,
        params: &UpdateFinanceCategoryParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("finance", "updateCategory"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.updateCategory")
            .await?;
        parse_response_bare_id(&envelope, "finance.updateCategory")
    }

    pub async fn finance_get_report(
        &self,
        params: &GetReportParams,
    ) -> Result<FinanceReport, PosterError> {
        let spec = RequestSpec::get(legacy_path("finance", "getReport"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "finance.getReport")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "finance.getReport response missing response object".to_string(),
            });
        };
        parse_finance_report(response)
    }
    pub async fn finance_get_taxes(
        &self,
        params: &GetTaxesParams,
    ) -> Result<Vec<FinanceTax>, PosterError> {
        let spec = RequestSpec::get(legacy_path("finance", "getTaxes"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "finance.getTaxes")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "finance.getTaxes response missing response array".to_string(),
            });
        };
        items.iter().map(parse_finance_tax).collect()
    }

    pub async fn finance_get_tax(&self, params: &GetTaxParams) -> Result<FinanceTax, PosterError> {
        let spec = RequestSpec::get(legacy_path("finance", "getTax"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "finance.getTax")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "finance.getTax response missing response object".to_string(),
            });
        };
        parse_finance_tax(response)
    }

    pub async fn finance_create_tax(&self, params: &CreateTaxParams) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("finance", "createTax"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.createTax")
            .await?;
        parse_response_object_id(&envelope, "finance.createTax", "tax_id")
    }

    pub async fn finance_update_tax(&self, params: &UpdateTaxParams) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(legacy_path("finance", "updateTax"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.updateTax")
            .await?;
        parse_response_object_id(&envelope, "finance.updateTax", "tax_id")
    }

    pub async fn finance_remove_tax(&self, params: &RemoveTaxParams) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(legacy_path("finance", "removeTax"), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "finance.removeTax")
            .await?;
        parse_response_bool_ack(&envelope, "finance.removeTax")
    }

    pub async fn dash_get_transaction(
        &self,
        params: &GetDashTransactionParams,
    ) -> Result<Vec<DashTransaction>, PosterError> {
        let spec = RequestSpec::get(legacy_path("dash", "getTransaction"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getTransaction")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getTransaction response missing response array".to_string(),
            });
        };
        items.iter().map(parse_dash_transaction).collect()
    }

    pub async fn dash_get_transactions(
        &self,
        params: &GetDashTransactionsParams,
    ) -> Result<Vec<DashTransaction>, PosterError> {
        let spec = RequestSpec::get(legacy_path("dash", "getTransactions"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getTransactions")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getTransactions response missing response array".to_string(),
            });
        };
        items.iter().map(parse_dash_transaction).collect()
    }

    pub async fn dash_get_transaction_products(
        &self,
        params: &GetDashTransactionProductsParams,
    ) -> Result<Vec<DashTransactionProduct>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("dash", "getTransactionProducts"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getTransactionProducts")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getTransactionProducts response missing response array".to_string(),
            });
        };
        items.iter().map(parse_dash_transaction_product).collect()
    }

    pub async fn dash_get_transactions_products(
        &self,
        params: &GetDashTransactionsProductsParams,
    ) -> Result<Vec<DashTransactionProduct>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("dash", "getTransactionsProducts"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getTransactionsProducts")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getTransactionsProducts response missing response array".to_string(),
            });
        };
        items.iter().map(parse_dash_transaction_product).collect()
    }

    pub async fn dash_get_transaction_history(
        &self,
        params: &GetDashTransactionHistoryParams,
    ) -> Result<Vec<DashTransactionHistory>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("dash", "getTransactionHistory"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getTransactionHistory")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getTransactionHistory response missing response array".to_string(),
            });
        };
        items.iter().map(parse_dash_transaction_history).collect()
    }

    pub async fn dash_get_transaction_writeoffs(
        &self,
        params: &GetDashTransactionWriteoffsParams,
    ) -> Result<Vec<DashTransactionWriteoff>, PosterError> {
        // Live route uses lowercase "writeoffs"; the capital-O slug returns 405.
        let spec = RequestSpec::get(
            legacy_path("dash", "getTransactionWriteoffs"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getTransactionWriteoffs")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getTransactionWriteoffs response missing response array".to_string(),
            });
        };
        items.iter().map(parse_dash_transaction_writeoff).collect()
    }

    pub async fn dash_get_analytics(
        &self,
        params: &GetDashAnalyticsParams,
    ) -> Result<DashAnalytics, PosterError> {
        let spec = RequestSpec::get(legacy_path("dash", "getAnalytics"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getAnalytics")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getAnalytics response missing `response` payload".to_string(),
            });
        };
        parse_dash_analytics(response)
    }

    pub async fn dash_get_products_sales(
        &self,
        params: &GetDashProductsSalesParams,
    ) -> Result<Vec<DashProductSale>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("dash", "getProductsSales"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getProductsSales")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getProductsSales response missing response array".to_string(),
            });
        };
        items.iter().map(parse_dash_product_sale).collect()
    }

    pub async fn dash_get_categories_sales(
        &self,
        params: &GetDashCategoriesSalesParams,
    ) -> Result<Vec<DashCategorySale>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("dash", "getCategoriesSales"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getCategoriesSales")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getCategoriesSales response missing response array".to_string(),
            });
        };
        items.iter().map(parse_dash_category_sale).collect()
    }

    pub async fn dash_get_clients_sales(
        &self,
        params: &GetDashClientsSalesParams,
    ) -> Result<Vec<DashClientSale>, PosterError> {
        let spec = RequestSpec::get(legacy_path("dash", "getClientsSales"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getClientsSales")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getClientsSales response missing response array".to_string(),
            });
        };
        items.iter().map(parse_dash_client_sale).collect()
    }

    pub async fn dash_get_waiters_sales(
        &self,
        params: &GetDashWaitersSalesParams,
    ) -> Result<Vec<DashWaiterSale>, PosterError> {
        let spec = RequestSpec::get(legacy_path("dash", "getWaitersSales"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getWaitersSales")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getWaitersSales response missing response array".to_string(),
            });
        };
        items.iter().map(parse_dash_waiter_sale).collect()
    }

    pub async fn dash_get_spots_sales(
        &self,
        params: &GetDashSpotsSalesParams,
    ) -> Result<DashSpotsSales, PosterError> {
        let spec = RequestSpec::get(legacy_path("dash", "getSpotsSales"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getSpotsSales")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getSpotsSales response missing response object".to_string(),
            });
        };
        parse_dash_spots_sales(response)
    }

    pub async fn dash_get_payments_report(
        &self,
        params: &GetDashPaymentsReportParams,
    ) -> Result<DashPaymentsReport, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("dash", "getPaymentsReport"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "dash.getPaymentsReport")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "dash.getPaymentsReport response missing `response` object".to_string(),
            });
        };
        parse_dash_payments_report(response)
    }
    pub async fn spots_get_spots(&self, params: &GetSpotsParams) -> Result<Vec<Spot>, PosterError> {
        let spec = RequestSpec::get(legacy_path("spots", "getSpots"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "spots.getSpots")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "spots.getSpots response missing response array".to_string(),
            });
        };
        items.iter().map(parse_spot).collect()
    }

    pub async fn spots_get_spot(&self, params: &GetSpotParams) -> Result<Spot, PosterError> {
        let spec = RequestSpec::get(legacy_path("spots", "getSpot"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "spots.getSpot")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "spots.getSpot response missing `response` object".to_string(),
            });
        };
        parse_spot(response)
    }

    pub async fn spots_get_spot_tables_halls(
        &self,
        params: &GetSpotTablesHallsParams,
    ) -> Result<Vec<SpotHall>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("spots", "getSpotTablesHalls"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "spots.getSpotTablesHalls")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "spots.getSpotTablesHalls response missing response array".to_string(),
            });
        };
        items.iter().map(parse_spot_hall).collect()
    }

    pub async fn spots_get_table_hall_tables(
        &self,
        params: &GetTableHallTablesParams,
    ) -> Result<Vec<SpotTable>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("spots", "getTableHallTables"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "spots.getTableHallTables")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "spots.getTableHallTables response missing response array".to_string(),
            });
        };
        items.iter().map(parse_spot_table).collect()
    }

    pub async fn franchise_get_spots(
        &self,
        params: &GetFranchiseSpotsParams,
    ) -> Result<Vec<FranchiseSpot>, PosterError> {
        let spec = RequestSpec::get(legacy_path("franchise", "getSpots"), params.query_pairs());
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "franchise.getSpots")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "franchise.getSpots response missing response array".to_string(),
            });
        };
        items.iter().map(parse_franchise_spot).collect()
    }

    pub async fn transactions_get_transactions(
        &self,
        params: &GetTransactionsListParams,
    ) -> Result<TransactionsPage, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("transactions", "getTransactions"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "transactions.getTransactions")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "transactions.getTransactions response missing response object".to_string(),
            });
        };
        parse_transactions_page(response)
    }

    pub async fn transactions_get_transactions_write_offs(
        &self,
        params: &GetTransactionsWriteOffsParams,
    ) -> Result<TransactionsWriteOffsPage, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("transactions", "getTransactionsWriteOffs"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "transactions.getTransactionsWriteOffs")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "transactions.getTransactionsWriteOffs response missing response object"
                    .to_string(),
            });
        };
        parse_transactions_write_offs_page(response)
    }

    pub async fn transactions_get_transaction_dish_composition(
        &self,
        params: &GetTransactionDishCompositionParams,
    ) -> Result<DishComposition, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("transactions", "getTransactionDishComposition"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "transactions.getTransactionDishComposition")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason:
                    "transactions.getTransactionDishComposition response missing response object"
                        .to_string(),
            });
        };
        parse_dish_composition(response)
    }

    pub async fn transactions_create_order(
        &self,
        params: &CreateOrderParams,
    ) -> Result<CreatedOrder, PosterError> {
        let spec = RequestSpec::post(orders_path().to_string(), params.json_body());
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "transactions.createOrder")
            .await?;
        parse_created_order_ack(&envelope, "transactions.createOrder")
    }

    pub async fn transactions_create_transaction(
        &self,
        params: &CreateTransactionParams,
    ) -> Result<CreatedTransaction, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("transactions", "createTransaction"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "transactions.createTransaction")
            .await?;
        parse_created_transaction_ack(&envelope, "transactions.createTransaction")
    }

    pub async fn transactions_add_transaction_product(
        &self,
        params: &AddTransactionProductParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("transactions", "addTransactionProduct"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "transactions.addTransactionProduct")
            .await?;
        parse_added_transaction_product_ack(&envelope, "transactions.addTransactionProduct")
    }

    pub async fn transactions_change_transaction_product_count(
        &self,
        params: &ChangeTransactionProductCountParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("transactions", "changeTransactionProductCount"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "transactions.changeTransactionProductCount")
            .await?;
        parse_err_code_ack(
            &envelope,
            "transactions.changeTransactionProductCount",
            "err_code",
        )
    }

    pub async fn transactions_remove_transaction_product(
        &self,
        params: &RemoveTransactionProductParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("transactions", "removeTransactionProduct"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "transactions.removeTransactionProduct")
            .await?;
        parse_err_code_ack(
            &envelope,
            "transactions.removeTransactionProduct",
            "err_code",
        )
    }

    pub async fn transactions_change_client(
        &self,
        params: &ChangeClientParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("transactions", "changeClient"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "transactions.changeClient")
            .await?;
        parse_err_code_ack(&envelope, "transactions.changeClient", "err_code")
    }

    pub async fn transactions_change_comment(
        &self,
        params: &ChangeCommentParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("transactions", "changeComment"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "transactions.changeComment")
            .await?;
        parse_err_code_ack(&envelope, "transactions.changeComment", "err_code")
    }

    pub async fn transactions_change_fiscal_status(
        &self,
        _params: &ChangeFiscalStatusParams,
    ) -> Result<bool, PosterError> {
        Err(PosterError::Blocked {
            reason: "Test-account products are non-fiscal (live error 55 'Product is not fiscal') and creating a fiscal product was out of the permitted synthetic scope; the success shape is docs-only.".to_string(),
        })
    }

    pub async fn transactions_close_transaction(
        &self,
        params: &CloseTransactionParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("transactions", "closeTransaction"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "transactions.closeTransaction")
            .await?;
        parse_err_code_ack(&envelope, "transactions.closeTransaction", "err_code")
    }

    pub async fn transactions_remove_transaction(
        &self,
        params: &RemoveTransactionParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("transactions", "removeTransaction"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "transactions.removeTransaction")
            .await?;
        parse_err_code_ack(&envelope, "transactions.removeTransaction", "err_code")
    }

    pub async fn transactions_update_transaction(
        &self,
        params: &UpdateTransactionParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("transactions", "updateTransaction"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "transactions.updateTransaction")
            .await?;
        parse_err_code_ack(&envelope, "transactions.updateTransaction", "error_code")
    }

    pub async fn transactions_change_product_comment(
        &self,
        params: &ChangeProductCommentParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            slash_path("transactions/changeProductComment"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "transactions.changeProductComment")
            .await?;
        parse_err_code_ack(&envelope, "transactions.changeProductComment", "err_code")
    }

    pub async fn application_set_entity_extras(
        &self,
        params: &SetEntityExtrasParams,
    ) -> Result<bool, PosterError> {
        // An empty extras map writes no key/value, yet Poster still
        // answers {"response":true}. Reject
        // locally rather than confirm a write that did not happen.
        if params.extras.is_empty() {
            return Err(PosterError::Blocked {
                reason: "setEntityExtras with empty extras writes nothing".to_string(),
            });
        }
        let spec = RequestSpec::post(
            legacy_path("application", "setEntityExtras"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "application.setEntityExtras")
            .await?;
        parse_entity_extras_ack(&envelope, "application.setEntityExtras")
    }

    pub async fn application_delete_entity_extras(
        &self,
        params: &DeleteEntityExtrasParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("application", "deleteEntityExtras"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "application.deleteEntityExtras")
            .await?;
        parse_entity_extras_ack(&envelope, "application.deleteEntityExtras")
    }

    pub async fn application_get_info(
        &self,
        _params: &GetInfoParams,
    ) -> Result<ApplicationInfo, PosterError> {
        Err(PosterError::Blocked {
            reason: "Test token/account lacks rights (nested error code 20); the docs response shape therefore could not be observed live.".to_string(),
        })
    }

    pub async fn application_change_tariff(
        &self,
        _params: &ChangeTariffParams,
    ) -> Result<bool, PosterError> {
        Err(PosterError::Blocked {
            reason: "Rights gate (nested error code 20) fires before tariff_key validation with this token, and the correctly-spelled application.changeTariff route returns HTTP 404.".to_string(),
        })
    }

    pub async fn settings_get_all_settings(
        &self,
        params: &GetAllSettingsParams,
    ) -> Result<AccountSettings, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("settings", "getAllSettings"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "settings.getAllSettings")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "settings.getAllSettings response missing `response` object".to_string(),
            });
        };
        parse_account_settings(response)
    }

    pub async fn settings_get_order_sources(
        &self,
        params: &GetOrderSourcesParams,
    ) -> Result<Vec<OrderSource>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("settings", "getOrderSources"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "settings.getOrderSources")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "settings.getOrderSources response missing response array".to_string(),
            });
        };
        items.iter().map(parse_order_source).collect()
    }

    pub async fn settings_get_order_source(
        &self,
        params: &GetOrderSourceParams,
    ) -> Result<OrderSource, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("settings", "getOrderSource"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "settings.getOrderSource")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "settings.getOrderSource response missing `response` object".to_string(),
            });
        };
        parse_order_source(response)
    }

    pub async fn settings_get_payment_methods(
        &self,
        params: &GetPaymentMethodsParams,
    ) -> Result<Vec<PaymentMethod>, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("settings", "getPaymentMethods"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "settings.getPaymentMethods")
            .await?;
        let Some(items) = envelope.get("response").and_then(Value::as_array) else {
            return Err(PosterError::InvalidResponse {
                reason: "settings.getPaymentMethods response missing response array".to_string(),
            });
        };
        items.iter().map(parse_payment_method).collect()
    }

    pub async fn settings_get_payment_method(
        &self,
        params: &GetPaymentMethodParams,
    ) -> Result<PaymentMethod, PosterError> {
        let spec = RequestSpec::get(
            legacy_path("settings", "getPaymentMethod"),
            params.query_pairs(),
        );
        let envelope = self
            .inner
            .executor
            .execute_read(&spec, "settings.getPaymentMethod")
            .await?;
        let Some(response) = envelope.get("response") else {
            return Err(PosterError::InvalidResponse {
                reason: "settings.getPaymentMethod response missing `response` object".to_string(),
            });
        };
        parse_payment_method(response)
    }

    pub async fn settings_create_payment_method(
        &self,
        params: &CreatePaymentMethodParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("settings", "createPaymentMethod"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "settings.createPaymentMethod")
            .await?;
        parse_response_number_id(&envelope, "settings.createPaymentMethod")
    }

    pub async fn settings_update_payment_method(
        &self,
        params: &UpdatePaymentMethodParams,
    ) -> Result<i64, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("settings", "updatePaymentMethod"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "settings.updatePaymentMethod")
            .await?;
        parse_response_number_id(&envelope, "settings.updatePaymentMethod")
    }

    pub async fn settings_remove_payment_method(
        &self,
        params: &RemovePaymentMethodParams,
    ) -> Result<bool, PosterError> {
        let spec = RequestSpec::post(
            legacy_path("settings", "removePaymentMethod"),
            params.json_body(),
        );
        let envelope = self
            .inner
            .executor
            .execute_mutation(&spec, "settings.removePaymentMethod")
            .await?;
        parse_response_bool_ack(&envelope, "settings.removePaymentMethod")
    }

    pub async fn settings_change_settings(
        &self,
        _params: &ChangeSettingsParams,
    ) -> Result<bool, PosterError> {
        Err(PosterError::Blocked { reason: "No valid field value was ever sent (hard rule: never call with real values); the empty-body probe is only a no-op {response:true} and proves nothing about a real change.".to_string() })
    }

    pub async fn legal_get_legal_entities(
        &self,
        _params: &GetLegalEntitiesParams,
    ) -> Result<LegalEntitiesPage, PosterError> {
        Err(PosterError::Blocked {
            reason: "Test token lacks legal_entities permission (nested error code 20 pre-empts validation); response and pagination shape are docs-only.".to_string(),
        })
    }

    pub async fn legal_create_legal_entity(
        &self,
        _params: &CreateLegalEntityParams,
    ) -> Result<LegalEntity, PosterError> {
        Err(PosterError::Blocked {
            reason: "Test token lacks rights (nested error code 20 pre-empts all validation), and no deleteLegalEntity exists, so a created entity would be an unavoidable leftover.".to_string(),
        })
    }

    pub async fn legal_update_legal_entity(
        &self,
        _params: &UpdateLegalEntityParams,
    ) -> Result<LegalEntity, PosterError> {
        Err(PosterError::Blocked {
            reason: "Test token lacks rights (nested error code 20 pre-empts not-found/validation handling).".to_string(),
        })
    }

    pub async fn legal_get_legal_entity_spot_taxes(
        &self,
        _params: &GetLegalEntitySpotTaxesParams,
    ) -> Result<LegalEntitySpotTaxes, PosterError> {
        Err(PosterError::Blocked {
            reason: "Test token lacks rights (nested error code 20 pre-empts the documented 404 handling).".to_string(),
        })
    }

    pub async fn legal_update_legal_entity_spot_taxes(
        &self,
        _params: &UpdateLegalEntitySpotTaxesParams,
    ) -> Result<LegalEntitySpotTaxes, PosterError> {
        Err(PosterError::Blocked {
            reason: "Test token lacks rights (nested error code 20 pre-empts validation, including the 409 conflict case).".to_string(),
        })
    }

    pub async fn devices_create_fiscal_printer(
        &self,
        _params: &CreateFiscalPrinterParams,
    ) -> Result<FiscalPrinter, PosterError> {
        Err(PosterError::Blocked {
            reason: "Test token lacks rights (nested error code 20 pre-empts all validation), and no list/get fiscal-printers method exists to discover or verify a disposable printer.".to_string(),
        })
    }

    pub async fn devices_update_fiscal_printer(
        &self,
        _params: &UpdateFiscalPrinterParams,
    ) -> Result<FiscalPrinter, PosterError> {
        Err(PosterError::Blocked {
            reason: "Test token lacks rights (nested error code 20 pre-empts validation/not-found handling for unknown deviceUid).".to_string(),
        })
    }
}
