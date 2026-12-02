use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn it_finds_the_first_bad_version(app: Application) {
    let http = client::fake().with("*/bad-version*", |request: &client::Request| {
        let version: u32 = request.url().split("version=").nth(1).unwrap().parse().unwrap();

        json!({ "isBad": version >= 21 })
    });

    app.get("/api/first-bad-version")
        .await
        .assert_ok()
        .assert_json(json!({ "version": 21 }));

    assert!(http.sent().len() <= 21);
}

#[laravel::test]
async fn upstream_failures_become_bad_gateway(app: Application) {
    let _http = client::fake().with("*/bad-version*", 500);

    app.get("/api/first-bad-version").await.assert_status(502);
}
