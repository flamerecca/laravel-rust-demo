use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{customers, day_of_the_week, first_bad_version, numbers, roman, sequences, signatures, slow_order, submissions};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.get("/is-prime", numbers::prime);
    route.get("/gcd", numbers::gcd);
    route.get("/is-power-of-two", numbers::power_of_two);
    route.get("/is-power-of-three", numbers::power_of_three);
    route.get("/is-power-of-four", numbers::power_of_four);
    route.get("/leap-year", numbers::leap_year);
    route.get("/three-divisors", numbers::three_divisors);

    route.get("/convert-to-roman", roman::to_roman);
    route.get("/roman-convert-to-integer", roman::to_integer);

    route.post("/shuffle", sequences::shuffle);
    route.get("/transform-array-by-parity", sequences::transform_by_parity);
    route.post("/valid-parentheses", sequences::valid_parentheses);
    route.post("/v2/fizzbuzz", sequences::fizzbuzz);

    route.get("/v3/day-of-the-week", day_of_the_week::index);

    route.get("/first-bad-version", first_bad_version::index);
    route.post("/slow-order", slow_order::store);
    route.post("/submissions", submissions::store);

    route.post("/signatures", signatures::store);

    route.get("/customers", customers::index);
    route.post("/customers", customers::store);
    route.get("/customers/{id}", customers::show);
    route.put("/customers/{id}", customers::update);
    route.patch("/customers/{id}", customers::patch);
    route.delete("/customers/{id}", customers::destroy);
}
