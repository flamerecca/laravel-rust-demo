use laravel::prelude::*;
use serde_json::json;

use crate::actions::roman;
use crate::http::errors::invalid;

#[laravel::query]
pub struct NumberQuery {
    number: Option<String>,
}

#[laravel::query]
pub struct RomanQuery {
    roman: Option<String>,
}

pub async fn to_roman(Query(query): Query<NumberQuery>) -> Response {
    let number = query.number.as_deref().and_then(|number| number.parse::<u32>().ok());

    match number.and_then(roman::to_roman) {
        Some(roman) => Json(json!({ "roman": roman })).into_response(),
        None => invalid("The 'number' parameter must be an integer between 1 and 3999."),
    }
}

pub async fn to_integer(Query(query): Query<RomanQuery>) -> Response {
    match query.roman.as_deref().and_then(roman::from_roman) {
        Some(integer) => Json(json!({ "integer": integer })).into_response(),
        None => invalid("The 'roman' parameter must be a valid roman numeral between I and MMMCMXCIX."),
    }
}
