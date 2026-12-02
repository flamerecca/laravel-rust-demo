use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::calendar::{self, Locale};
use crate::http::errors::invalid;

#[laravel::query]
pub struct DatesQuery {
    dates: Option<Vec<String>>,
    locale: Option<String>,
}

pub async fn index(Query(query): Query<DatesQuery>) -> Response {
    let locale = match query.locale.as_deref() {
        None => Locale::En,
        Some(locale) => match Locale::parse(locale) {
            Some(locale) => locale,
            None => return invalid("The locale must be one of en, zh_TW, ja."),
        },
    };

    let Some(dates) = query.dates.filter(|dates| !dates.is_empty()) else {
        return invalid("The 'dates' parameter is required.");
    };

    let results: Vec<Value> = dates
        .iter()
        .map(|date| match calendar::day_of_week(date, locale) {
            Some(day) => json!({ "date": date, "dayOfWeek": day }),
            None => json!({ "date": date, "error": "Invalid date format" }),
        })
        .collect();

    Json(json!({ "locale": locale.code(), "results": results })).into_response()
}
