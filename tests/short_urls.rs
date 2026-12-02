use app::models::ShortUrl;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_short_url_is_created_with_defaults(app: Application) {
    app.post("/api/short-urls")
        .json(json!({ "original_url": "https://www.example.com/some/very/long/url" }))
        .await
        .assert_created()
        .assert_json_path("original_url", "https://www.example.com/some/very/long/url")
        .assert_json_path("is_active", true)
        .assert_json_path_where("slug", |slug: String| slug.len() == 10)
        .assert_json_path("domain_tags", json!([]));
}

#[laravel::test]
async fn the_active_window_defaults_to_one_year(app: Application) {
    let today = laravel::time::today();

    app.post("/api/short-urls")
        .json(json!({ "original_url": "https://example.com" }))
        .await
        .assert_created()
        .assert_json_path("started_at", today.to_string())
        .assert_json_path_where("ended_at", move |ended: String| {
            ended != today.to_string() && ended.starts_with(&(today.year() + 1).to_string())
        });
}

#[laravel::test]
async fn activation_settings_can_be_given(app: Application) {
    app.post("/api/short-urls")
        .json(json!({
            "original_url": "https://example.com",
            "is_active": false,
            "started_at": "2025-04-26",
            "ended_at": "2030-04-26",
        }))
        .await
        .assert_created()
        .assert_json_path("is_active", false)
        .assert_json_path("started_at", "2025-04-26")
        .assert_json_path("ended_at", "2030-04-26");
}

#[laravel::test]
async fn invalid_urls_are_rejected(app: Application) {
    app.post("/api/short-urls")
        .json(json!({ "original_url": "not a url" }))
        .await
        .assert_invalid(&["original_url"]);
    app.post("/api/short-urls")
        .json(json!({}))
        .await
        .assert_invalid(&["original_url"]);
}

#[laravel::test]
async fn updating_the_url_keeps_the_slug(app: Application) -> laravel::Result<()> {
    let short_url = ShortUrl::factory().create().await?;

    app.put(format!("/api/short-urls/{}", short_url.id))
        .json(json!({ "original_url": "https://www.new-url.com" }))
        .await
        .assert_ok()
        .assert_json_path("original_url", "https://www.new-url.com")
        .assert_json_path("slug", short_url.slug.as_str());

    Ok(())
}

#[laravel::test]
async fn a_short_url_can_be_deleted(app: Application) -> laravel::Result<()> {
    let short_url = ShortUrl::factory().create().await?;
    let url = format!("/api/short-urls/{}", short_url.id);

    app.delete(&url).await.assert_no_content();
    app.get(&url)
        .await
        .assert_not_found()
        .assert_json(json!({ "error": "Short URL not found." }));

    Ok(())
}

#[laravel::test]
async fn the_index_leaves_out_tags(app: Application) -> laravel::Result<()> {
    ShortUrl::factory().create().await?;

    app.get("/api/short-urls")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_missing_path("data.0.domain_tags");

    Ok(())
}
