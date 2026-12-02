use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{
    customers, day_of_the_week, domain_owners, first_bad_version, mahjong, numbers, roman, sequences, shipped_orders,
    short_url_domain_owners, short_url_tags, short_urls, signatures, slow_order, submissions,
};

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

    route.get("/short-urls", short_urls::index);
    route.post("/short-urls", short_urls::store);
    route.get("/short-urls/{id}", short_urls::show);
    route.put("/short-urls/{id}", short_urls::update);
    route.delete("/short-urls/{id}", short_urls::destroy);
    route.put("/short-urls/{id}/tags", short_url_tags::update);
    route.get("/short-urls/{id}/domain-owner", short_url_domain_owners::show);
    route.patch("/short-urls/{id}/domain-owner", short_url_domain_owners::update);

    route.get("/domain-owners", domain_owners::index);
    route.post("/domain-owners", domain_owners::store);
    route.get("/domain-owners/{id}", domain_owners::show);
    route.patch("/domain-owners/{id}", domain_owners::update);
    route.delete("/domain-owners/{id}", domain_owners::destroy);

    route.post("/orders/{order}/shipped", shipped_orders::store);

    route.post("/mahjong/v6/check-winning", mahjong::check_winning);
    route.post("/mahjong/v6/analyze-discard", mahjong::analyze_discard);
}
