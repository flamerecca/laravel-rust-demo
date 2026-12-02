use app::models::Customer;
use laravel::testing::prelude::*;

#[test]
fn phones_show_only_their_last_four_digits() {
    assert_eq!(Customer::mask_phone("0923562662"), "******2662");
    assert_eq!(Customer::mask_phone("12"), "**");
    assert_eq!(Customer::mask_phone(""), "");
}

#[laravel::test]
async fn a_customer_is_created_with_encrypted_columns(app: Application) {
    app.post("/api/customers")
        .json(json!({ "name": "Santina Kris", "email": "emiliano67@example.com", "phone": "0923562662" }))
        .await
        .assert_created()
        .assert_json_path("name", "Santina Kris")
        .assert_json_path("email", "emiliano67@example.com")
        .assert_json_path("phone", "******2662");

    app.assert_database_missing("customers", json!({ "email": "emiliano67@example.com" }))
        .await;
    app.assert_database_missing("customers", json!({ "phone": "0923562662" }))
        .await;
}

#[laravel::test]
async fn a_customer_can_be_shown(app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;

    app.get(format!("/api/customers/{}", customer.id))
        .await
        .assert_ok()
        .assert_json_path("id", customer.id)
        .assert_json_path("phone", "******5678");

    Ok(())
}

#[laravel::test]
async fn put_replaces_every_field(app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    let url = format!("/api/customers/{}", customer.id);

    app.put(&url)
        .json(json!({ "name": "Judge Kilback", "email": "agustina@example.org", "phone": "0923567044" }))
        .await
        .assert_ok()
        .assert_json_path("phone", "******7044");

    app.put(&url)
        .json(json!({ "name": "Judge Kilback", "phone": "0923567044" }))
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn patch_changes_only_what_is_sent(app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;

    app.patch(format!("/api/customers/{}", customer.id))
        .json(json!({ "phone": "0923563652" }))
        .await
        .assert_ok()
        .assert_json_path("name", customer.name.as_str())
        .assert_json_path("email", customer.email.as_str())
        .assert_json_path("phone", "******3652");

    Ok(())
}

#[laravel::test]
async fn a_deleted_customer_is_gone(app: Application) -> laravel::Result<()> {
    let customer = Customer::factory().create().await?;
    let url = format!("/api/customers/{}", customer.id);

    app.delete(&url).await.assert_no_content();
    app.get(&url).await.assert_not_found().assert_json(json!({
        "message": "找不到該客戶。",
        "errors": { "id": ["此客戶不存在。"] },
    }));

    Ok(())
}

#[laravel::test]
async fn customers_are_filtered_and_paginated(app: Application) -> laravel::Result<()> {
    for name in ["Alice Smith", "Alice Jones", "Bob Brown"] {
        Customer::factory()
            .state(move |customer, _| customer.name(name))
            .create()
            .await?;
    }

    app.get("/api/customers?keyword=Alice&per_page=1")
        .await
        .assert_ok()
        .assert_json_path("meta.per_page", 1)
        .assert_json_path_where("meta.total", |total: u64| total == 2)
        .assert_json_count_at("data", 1);

    Ok(())
}
