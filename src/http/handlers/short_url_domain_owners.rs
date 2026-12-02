use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::http::errors::not_found;
use crate::http::handlers::domain_owners::DomainOwnerResource;
use crate::models::{DomainOwner, ShortUrl};

#[laravel::input]
#[validate(anyone)]
pub struct AssignOwner {
    #[validate(required)]
    pub domain_owner_id: i64,
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Response> {
    let Some(short_url) = ShortUrl::find(id).await? else {
        return Ok(not_found("Short URL not found."));
    };

    let Some(owner_id) = short_url.domain_owner_id else {
        return Ok(not_found("Domain owner not found."));
    };

    Ok(match DomainOwner::find(owner_id).await? {
        Some(owner) => Json(DomainOwnerResource::from(&owner)).into_response(),
        None => not_found("Domain owner not found."),
    })
}

pub async fn update(Params(id): Params<i64>, Valid(input): Valid<AssignOwner>) -> laravel::Result<Response> {
    let Some(mut short_url) = ShortUrl::find(id).await? else {
        return Ok(not_found("Short URL not found."));
    };

    let Some(owner) = DomainOwner::find(input.domain_owner_id).await? else {
        return Ok(not_found("Domain owner not found."));
    };

    update!(short_url { domain_owner: &owner }).await?;

    Ok(Json(json!({
        "id": short_url.id.to_string(),
        "original_url": short_url.original_url,
        "slug": short_url.slug,
        "domain_owner": DomainOwnerResource::from(&owner),
    }))
    .into_response())
}
