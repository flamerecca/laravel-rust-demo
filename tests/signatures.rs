use app::models::Signature;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_visitor_can_sign(app: Application) {
    app.post("/api/signatures")
        .json(json!({ "name": "陳大文", "email": "david.chen@example.com", "comment": "支持這個活動！" }))
        .await
        .assert_created()
        .assert_json_path("name", "陳大文")
        .assert_json_path("phone", json!(null))
        .assert_json_path("comment", "支持這個活動！");

    app.assert_database_has("signatures", json!({ "email": "david.chen@example.com" }))
        .await;
}

#[laravel::test]
async fn the_same_email_cannot_sign_twice(app: Application) -> laravel::Result<()> {
    let signature = Signature::factory().create().await?;

    app.post("/api/signatures")
        .json(json!({ "name": "Someone", "email": signature.email }))
        .await
        .assert_unprocessable()
        .assert_json(json!({ "error": "This email has already been used to sign." }));

    app.assert_database_count("signatures", 1).await;

    Ok(())
}

#[laravel::test]
async fn name_and_a_valid_email_are_required(app: Application) {
    app.post("/api/signatures")
        .json(json!({ "email": "david@example.com" }))
        .await
        .assert_invalid(&["name"]);
    app.post("/api/signatures")
        .json(json!({ "name": "David", "email": "not-an-email" }))
        .await
        .assert_invalid(&["email"]);
}
