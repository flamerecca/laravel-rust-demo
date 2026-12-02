use laravel::prelude::*;

use crate::http::errors::not_found;
use crate::http::handlers::short_urls::{find_with_tags, resource, sync_tags};
use crate::models::ShortUrl;

#[laravel::input]
#[validate(anyone)]
pub struct ReplaceTags {
    #[validate(max_items(50), each(max_length(255)))]
    pub domain_tags: Vec<String>,
}

pub async fn update(Params(id): Params<i64>, Valid(input): Valid<ReplaceTags>) -> laravel::Result<Response> {
    let Some(short_url) = ShortUrl::find(id).await? else {
        return Ok(not_found("Short URL not found."));
    };

    sync_tags(&short_url, &input.domain_tags).await?;

    let short_url = find_with_tags(id).await?.or_abort(404)?;

    Ok(Json(resource(&short_url, true)).into_response())
}
