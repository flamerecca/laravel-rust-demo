use app::models::{DomainOwner, ShortUrl};
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_owner_can_be_created_and_shown(app: Application) {
    let id = app
        .post("/api/domain-owners")
        .json(json!({ "name": "Alice Chen", "email": "alice@example.com", "company": "SuperDomain Inc." }))
        .await
        .assert_created()
        .assert_json_path("name", "Alice Chen")
        .json()["id"]
        .as_str()
        .unwrap()
        .to_string();

    app.get(format!("/api/domain-owners/{id}"))
        .await
        .assert_ok()
        .assert_json_path("company", "SuperDomain Inc.");
}

#[laravel::test]
async fn owners_are_listed_and_patched(app: Application) -> laravel::Result<()> {
    let owner = DomainOwner::factory().create().await?;

    app.get("/api/domain-owners")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);

    app.patch(format!("/api/domain-owners/{}", owner.id))
        .json(json!({ "email": "newemail@example.com", "company": "New Company Name" }))
        .await
        .assert_ok()
        .assert_json_path("name", owner.name.as_str())
        .assert_json_path("email", "newemail@example.com")
        .assert_json_path("company", "New Company Name");

    Ok(())
}

#[laravel::test]
async fn deleting_an_owner_detaches_its_short_urls(app: Application) -> laravel::Result<()> {
    let owner = DomainOwner::factory().create().await?;
    let short_url = ShortUrl::factory().create().await?;

    app.patch(format!("/api/short-urls/{}/domain-owner", short_url.id))
        .json(json!({ "domain_owner_id": owner.id }))
        .await
        .assert_ok()
        .assert_json_path("domain_owner.email", owner.email.as_str());

    app.get(format!("/api/short-urls/{}/domain-owner", short_url.id))
        .await
        .assert_ok()
        .assert_json_path("name", owner.name.as_str());

    app.delete(format!("/api/domain-owners/{}", owner.id))
        .await
        .assert_no_content();

    app.assert_database_has("short_urls", json!({ "id": short_url.id, "domain_owner_id": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn missing_owners_are_not_found(app: Application) -> laravel::Result<()> {
    let short_url = ShortUrl::factory().create().await?;

    app.get("/api/domain-owners/999999").await.assert_not_found();
    app.patch(format!("/api/short-urls/{}/domain-owner", short_url.id))
        .json(json!({ "domain_owner_id": 999999 }))
        .await
        .assert_not_found();

    Ok(())
}
