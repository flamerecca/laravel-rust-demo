use laravel::config::Section;
use laravel::prelude::*;

use crate::config::services::SlowApi;
use crate::services::slow_order::{self, SlowOrderResult};

#[laravel::input]
#[validate(anyone)]
pub struct NewSlowOrder {
    #[validate(required)]
    pub user: String,
    pub usd: i64,
    #[validate(required)]
    pub date: String,
}

pub async fn store(api: Section<SlowApi>, Valid(input): Valid<NewSlowOrder>) -> laravel::Result<Json<SlowOrderResult>> {
    let result = slow_order::check(&api.url, &input.user, input.usd, &input.date).await?;

    Ok(Json(result))
}
