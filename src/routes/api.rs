use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::numbers;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.get("/is-prime", numbers::prime);
    route.get("/gcd", numbers::gcd);
    route.get("/is-power-of-two", numbers::power_of_two);
    route.get("/is-power-of-three", numbers::power_of_three);
    route.get("/is-power-of-four", numbers::power_of_four);
    route.get("/leap-year", numbers::leap_year);
    route.get("/three-divisors", numbers::three_divisors);
}
