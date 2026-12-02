use laravel::prelude::*;
use serde_json::json;

use crate::actions::numbers;
use crate::http::errors::invalid;

#[laravel::query]
pub struct NumberQuery {
    number: Option<String>,
}

#[laravel::query]
pub struct YearQuery {
    year: Option<String>,
}

#[laravel::query]
pub struct DivisorsQuery {
    n: Option<String>,
}

#[laravel::query]
pub struct PairQuery {
    a: Option<String>,
    b: Option<String>,
}

const INVALID_NUMBER: &str = "Missing or invalid 'number' parameter.";

fn integer(value: &Option<String>) -> Option<i64> {
    value.as_deref()?.parse().ok()
}

pub async fn prime(Query(query): Query<NumberQuery>) -> Response {
    let Some(number) = integer(&query.number) else {
        return invalid(INVALID_NUMBER);
    };

    Json(json!({ "number": number, "isPrime": numbers::is_prime(number) })).into_response()
}

pub async fn gcd(Query(query): Query<PairQuery>) -> Response {
    match (integer(&query.a), integer(&query.b)) {
        (Some(a), Some(b)) if a > 0 && b > 0 => {
            Json(json!({ "a": a, "b": b, "gcd": numbers::gcd(a as u64, b as u64) })).into_response()
        }
        _ => invalid("Invalid input. Parameters a and b must be positive integers."),
    }
}

pub async fn power_of_two(Query(query): Query<NumberQuery>) -> Response {
    power_of(2, "isPowerOfTwo", query)
}

pub async fn power_of_three(Query(query): Query<NumberQuery>) -> Response {
    power_of(3, "isPowerOfThree", query)
}

pub async fn power_of_four(Query(query): Query<NumberQuery>) -> Response {
    power_of(4, "isPowerOfFour", query)
}

pub async fn leap_year(Query(query): Query<YearQuery>) -> Response {
    let Some(year) = query.year.as_deref().and_then(|year| year.parse::<i32>().ok()) else {
        return invalid("Missing or invalid 'year' parameter.");
    };

    Json(json!({ "year": year, "isLeapYear": numbers::is_leap_year(year) })).into_response()
}

pub async fn three_divisors(Query(query): Query<DivisorsQuery>) -> Response {
    let Some(n) = query.n.as_deref().and_then(|n| n.parse::<i64>().ok()) else {
        return invalid("'n' must be an integer.");
    };

    let is_three = n > 0 && numbers::has_three_divisors(n as u64);

    Json(json!({ "n": n, "isThree": is_three })).into_response()
}

fn power_of(base: u32, key: &str, query: NumberQuery) -> Response {
    let Some(number) = integer(&query.number) else {
        return invalid(INVALID_NUMBER);
    };

    Json(json!({ "number": number, key: numbers::is_power_of(base, number) })).into_response()
}
