use laravel::testing::prelude::*;

#[laravel::test]
async fn shuffle_interleaves_the_halves(app: Application) {
    app.post("/api/shuffle")
        .json(json!({ "nums": [2, 5, 1, 3, 4, 7], "n": 3 }))
        .await
        .assert_ok()
        .assert_json(json!({ "result": [2, 3, 5, 4, 1, 7] }));
}

#[laravel::test]
async fn shuffle_rejects_a_wrong_length(app: Application) {
    app.post("/api/shuffle")
        .json(json!({ "nums": [1, 2, 3], "n": 3 }))
        .await
        .assert_unprocessable()
        .assert_json(json!({ "errors": { "nums": ["The nums array length must be exactly 2 * n."] } }));
}

#[laravel::test]
async fn parity_transform_replaces_and_sorts(app: Application) {
    app.get("/api/transform-array-by-parity?nums[]=4&nums[]=3&nums[]=2&nums[]=1")
        .await
        .assert_ok()
        .assert_json(json!({ "results": [0, 0, 1, 1] }));
}

#[laravel::test]
async fn parity_transform_requires_numbers(app: Application) {
    app.get("/api/transform-array-by-parity").await.assert_unprocessable();
}

#[laravel::test]
async fn valid_parentheses_are_reported(app: Application) {
    app.post("/api/valid-parentheses")
        .json(json!({ "input": "{[()]}" }))
        .await
        .assert_ok()
        .assert_json(json!({ "input": "{[()]}", "valid": true }));
    app.post("/api/valid-parentheses")
        .json(json!({ "input": "(]" }))
        .await
        .assert_json(json!({ "input": "(]", "valid": false }));
}

#[laravel::test]
async fn parentheses_input_is_validated(app: Application) {
    for body in [
        json!({}),
        json!({ "input": "" }),
        json!({ "input": "(a)" }),
        json!({ "input": "(".repeat(1001) }),
    ] {
        app.post("/api/valid-parentheses")
            .json(body)
            .await
            .assert_unprocessable();
    }
}

#[laravel::test]
async fn fizzbuzz_applies_custom_rules(app: Application) {
    app.post("/api/v2/fizzbuzz")
        .json(json!({ "start": 1, "end": 35, "rules": { "3": "Fizz", "5": "Buzz", "7": "Jazz" } }))
        .await
        .assert_ok()
        .assert_json_path("result.2", "Fizz")
        .assert_json_path("result.14", "FizzBuzz")
        .assert_json_path("result.34", "BuzzJazz");
}

#[laravel::test]
async fn fizzbuzz_rejects_bad_input(app: Application) {
    let bodies = [
        json!({ "start": 1, "end": 5, "rules": { "x": "Fizz" } }),
        json!({ "start": 1, "end": 5 }),
        json!({ "start": 9, "end": 5, "rules": { "3": "Fizz" } }),
        json!({ "start": 1, "end": 20000, "rules": { "3": "Fizz" } }),
    ];

    for body in bodies {
        app.post("/api/v2/fizzbuzz").json(body).await.assert_unprocessable();
    }
}
