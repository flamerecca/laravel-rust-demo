use laravel::testing::prelude::*;

#[laravel::test]
async fn prime_check_reports_composites(app: Application) {
    app.get("/api/is-prime?number=91")
        .await
        .assert_ok()
        .assert_json(json!({ "number": 91, "isPrime": false }));
}

#[laravel::test]
async fn prime_check_rejects_missing_number(app: Application) {
    app.get("/api/is-prime")
        .await
        .assert_unprocessable()
        .assert_json(json!({ "error": "Missing or invalid 'number' parameter." }));
}

#[laravel::test]
async fn gcd_returns_the_greatest_common_divisor(app: Application) {
    app.get("/api/gcd?a=21&b=14")
        .await
        .assert_ok()
        .assert_json(json!({ "a": 21, "b": 14, "gcd": 7 }));
}

#[laravel::test]
async fn gcd_rejects_non_positive_numbers(app: Application) {
    for url in [
        "/api/gcd?a=0&b=5",
        "/api/gcd?a=-3&b=5",
        "/api/gcd?a=x&b=5",
        "/api/gcd?a=3",
    ] {
        app.get(url).await.assert_unprocessable().assert_json(json!({
            "error": "Invalid input. Parameters a and b must be positive integers."
        }));
    }
}

#[laravel::test]
async fn powers_report_their_own_keys(app: Application) {
    app.get("/api/is-power-of-two?number=16")
        .await
        .assert_json(json!({ "number": 16, "isPowerOfTwo": true }));
    app.get("/api/is-power-of-three?number=81")
        .await
        .assert_json(json!({ "number": 81, "isPowerOfThree": true }));
    app.get("/api/is-power-of-four?number=8")
        .await
        .assert_json(json!({ "number": 8, "isPowerOfFour": false }));
}

#[laravel::test]
async fn powers_reject_invalid_numbers(app: Application) {
    app.get("/api/is-power-of-two?number=1.5")
        .await
        .assert_unprocessable()
        .assert_json(json!({ "error": "Missing or invalid 'number' parameter." }));
}

#[laravel::test]
async fn leap_year_is_reported(app: Application) {
    app.get("/api/leap-year?year=2025")
        .await
        .assert_json(json!({ "year": 2025, "isLeapYear": false }));
    app.get("/api/leap-year?year=abc")
        .await
        .assert_unprocessable()
        .assert_json(json!({ "error": "Missing or invalid 'year' parameter." }));
}

#[laravel::test]
async fn three_divisors_is_reported(app: Application) {
    app.get("/api/three-divisors?n=4")
        .await
        .assert_json(json!({ "n": 4, "isThree": true }));
    app.get("/api/three-divisors?n=x")
        .await
        .assert_unprocessable()
        .assert_json(json!({ "error": "'n' must be an integer." }));
}
