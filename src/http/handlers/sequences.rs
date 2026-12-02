use std::collections::BTreeMap;

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::sequences;
use crate::http::errors::invalid;

const MAX_FIZZBUZZ_LENGTH: i64 = 10_000;
const MAX_PARENTHESES_LENGTH: usize = 1000;

#[laravel::query]
pub struct ParityQuery {
    nums: Option<Vec<i64>>,
}

pub async fn shuffle(request: Request) -> Response {
    let body = request.json::<Value>().unwrap_or(Value::Null);
    let n = body["n"].as_u64().filter(|n| *n > 0);
    let nums: Option<Vec<i64>> = body["nums"]
        .as_array()
        .and_then(|nums| nums.iter().map(Value::as_i64).collect());

    let (Some(n), Some(nums)) = (n, nums) else {
        return unprocessable(json!({ "errors": { "nums": ["The nums array length must be exactly 2 * n."] } }));
    };

    match sequences::shuffle(&nums, n as usize) {
        Some(result) => Json(json!({ "result": result })).into_response(),
        None => unprocessable(json!({ "errors": { "nums": ["The nums array length must be exactly 2 * n."] } })),
    }
}

pub async fn transform_by_parity(Query(query): Query<ParityQuery>) -> Response {
    match query.nums {
        Some(nums) if !nums.is_empty() => {
            Json(json!({ "results": sequences::transform_by_parity(&nums) })).into_response()
        }
        _ => invalid("The 'nums' parameter must be a list of integers."),
    }
}

pub async fn valid_parentheses(request: Request) -> Response {
    let body = request.json::<Value>().unwrap_or(Value::Null);

    let Some(input) = body["input"].as_str().filter(|input| !input.is_empty()) else {
        return unprocessable(errors("The input field is required."));
    };

    let only_brackets = input.chars().all(|symbol| "(){}[]".contains(symbol));
    if !only_brackets || input.chars().count() > MAX_PARENTHESES_LENGTH {
        return unprocessable(errors(
            "The 'input' field must only contain (), {}, [] and at most 1000 characters.",
        ));
    }

    Json(json!({ "input": input, "valid": sequences::is_valid_parentheses(input) })).into_response()
}

pub async fn fizzbuzz(request: Request) -> Response {
    let body = request.json::<Value>().unwrap_or(Value::Null);
    let start = body["start"].as_i64();
    let end = body["end"].as_i64();
    let rules = parse_rules(&body["rules"]);

    let (Some(start), Some(end), Some(rules)) = (start, end, rules) else {
        return invalid("Missing or invalid 'rules' parameter. Must be a JSON object with integer keys.");
    };

    if start > end || end.saturating_sub(start) >= MAX_FIZZBUZZ_LENGTH {
        return invalid("The range must satisfy start <= end and contain at most 10000 numbers.");
    }

    Json(json!({
        "start": start,
        "end": end,
        "rules": body["rules"],
        "result": sequences::fizzbuzz(start, end, &rules),
    }))
    .into_response()
}

fn parse_rules(rules: &Value) -> Option<Vec<(i64, String)>> {
    let mut parsed = BTreeMap::new();

    for (key, word) in rules.as_object()? {
        let divisor: i64 = key.parse().ok().filter(|divisor| *divisor > 0)?;
        parsed.insert(divisor, word.as_str()?.to_string());
    }

    (!parsed.is_empty()).then(|| parsed.into_iter().collect())
}

fn errors(message: &str) -> Value {
    json!({ "message": message, "errors": { "input": [message] } })
}

fn unprocessable(body: Value) -> Response {
    (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
}
