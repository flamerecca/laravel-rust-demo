use app::models::ShortUrl;
use laravel::testing::prelude::*;

#[laravel::test]
async fn tags_are_created_with_the_short_url(app: Application) {
    app.post("/api/short-urls")
        .json(json!({ "original_url": "https://example.com", "domain_tags": ["example", "https"] }))
        .await
        .assert_created()
        .assert_json_path_where("domain_tags", |tags: Vec<String>| {
            let mut tags = tags;
            tags.sort();
            tags == ["example", "https"]
        });
}

#[laravel::test]
async fn short_urls_share_tags_with_the_same_name(app: Application) {
    for _ in 0..2 {
        app.post("/api/short-urls")
            .json(json!({ "original_url": "https://example.com", "domain_tags": ["promotion"] }))
            .await
            .assert_created();
    }

    app.assert_database_count("domain_tags", 1).await;
    app.assert_database_count("domain_tag_short_url", 2).await;
}

#[laravel::test]
async fn updating_tags_replaces_the_old_ones(app: Application) -> laravel::Result<()> {
    let short_url = ShortUrl::factory().create().await?;
    let url = format!("/api/short-urls/{}/tags", short_url.id);

    app.put(&url)
        .json(json!({ "domain_tags": ["old", "stale"] }))
        .await
        .assert_ok();
    app.put(&url)
        .json(json!({ "domain_tags": ["promotion"] }))
        .await
        .assert_ok()
        .assert_json_path("domain_tags", json!(["promotion"]));

    app.get(format!("/api/short-urls/{}", short_url.id))
        .await
        .assert_json_path("domain_tags", json!(["promotion"]));

    app.put(&url)
        .json(json!({ "domain_tags": [] }))
        .await
        .assert_json_path("domain_tags", json!([]));

    Ok(())
}

#[laravel::test]
async fn tags_of_a_missing_short_url_are_not_found(app: Application) {
    app.put("/api/short-urls/999999/tags")
        .json(json!({ "domain_tags": ["x"] }))
        .await
        .assert_not_found();
}
