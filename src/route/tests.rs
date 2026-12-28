use super::*;

#[test]
fn route_families() {
    assert_eq!(
        legacy_path("menu", "getCategories"),
        "/api/menu.getCategories"
    );
    assert_eq!(rest_v2_path("spots"), "/api/v2/spots");
    assert_eq!(orders_path(), "/api/orders");
    assert_eq!(storage_path("butcheries"), "/api/storage/butcheries");
    assert_eq!(
        build_url("https://joinposter.com/", "/api/x"),
        "https://joinposter.com/api/x"
    );
}

#[test]
fn slash_exceptions_use_slash_paths() {
    assert_eq!(slash_path("feedbacks/stats"), "/api/feedbacks/stats");
    assert_eq!(
        slash_path("transactions/changeProductComment"),
        "/api/transactions/changeProductComment"
    );
}
