use laravel::http::client;
use laravel::testing::prelude::*;

fn upstream() -> client::HttpFake {
    client::fake()
        .with(
            "*/user-check*",
            json!({ "user": "Alice", "response": "user information has been verified" }),
        )
        .with("*/exchange-rate*", json!({ "usd": 30, "twd": 900 }))
        .with("*/date-check*", json!({ "date": "2025-05-02", "isChecked": true }))
}

#[laravel::test]
async fn it_combines_the_three_upstream_checks(app: Application) {
    let http = upstream();

    app.post("/api/slow-order")
        .json(json!({ "user": "Alice", "usd": 30, "date": "2025-05-02" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "userChecked": "user information has been verified",
            "twd": 900,
            "dateChecked": true,
        }));

    http.assert_sent_count(3);
}

#[laravel::test]
async fn it_requires_every_field(app: Application) {
    let http = upstream();

    app.post("/api/slow-order")
        .json(json!({ "user": "Alice", "date": "2025-05-02" }))
        .await
        .assert_unprocessable();

    http.assert_nothing_sent();
}

#[laravel::test]
async fn a_failing_upstream_becomes_bad_gateway(app: Application) {
    let _http = client::fake().with("*/user-check*", 500).with("*", json!({}));

    app.post("/api/slow-order")
        .json(json!({ "user": "Alice", "usd": 30, "date": "2025-05-02" }))
        .await
        .assert_status(502);
}
