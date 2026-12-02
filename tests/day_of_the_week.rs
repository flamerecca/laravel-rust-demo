use laravel::testing::prelude::*;

#[laravel::test]
async fn several_dates_are_named_in_the_locale(app: Application) {
    app.get("/api/v3/day-of-the-week?dates[]=2025-04-22&dates[]=invalid&dates[]=2025-12-25&locale=zh_TW")
        .await
        .assert_ok()
        .assert_json(json!({
            "locale": "zh_TW",
            "results": [
                { "date": "2025-04-22", "dayOfWeek": "星期二" },
                { "date": "invalid", "error": "Invalid date format" },
                { "date": "2025-12-25", "dayOfWeek": "星期四" },
            ],
        }));
}

#[laravel::test]
async fn locale_defaults_to_english(app: Application) {
    app.get("/api/v3/day-of-the-week?dates[]=2025-04-22")
        .await
        .assert_json(json!({ "locale": "en", "results": [{ "date": "2025-04-22", "dayOfWeek": "Tuesday" }] }));
}

#[laravel::test]
async fn unsupported_locale_and_missing_dates_are_rejected(app: Application) {
    app.get("/api/v3/day-of-the-week?dates[]=2025-04-22&locale=fr")
        .await
        .assert_unprocessable();
    app.get("/api/v3/day-of-the-week").await.assert_unprocessable();
}
