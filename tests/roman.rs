use laravel::testing::prelude::*;

#[laravel::test]
async fn integers_convert_to_roman(app: Application) {
    app.get("/api/convert-to-roman?number=3749")
        .await
        .assert_ok()
        .assert_json(json!({ "roman": "MMMDCCXLIX" }));
}

#[laravel::test]
async fn out_of_range_integers_are_rejected(app: Application) {
    for url in [
        "/api/convert-to-roman?number=0",
        "/api/convert-to-roman?number=4000",
        "/api/convert-to-roman?number=x",
    ] {
        app.get(url).await.assert_unprocessable();
    }
}

#[laravel::test]
async fn roman_numerals_convert_to_integers(app: Application) {
    app.get("/api/roman-convert-to-integer?roman=MMMDCCXLIX")
        .await
        .assert_ok()
        .assert_json(json!({ "integer": 3749 }));
}

#[laravel::test]
async fn malformed_roman_numerals_are_rejected(app: Application) {
    app.get("/api/roman-convert-to-integer?roman=IIII")
        .await
        .assert_unprocessable();
    app.get("/api/roman-convert-to-integer").await.assert_unprocessable();
}
