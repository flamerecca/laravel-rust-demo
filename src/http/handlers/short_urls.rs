use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Dates, ToSpan, civil::Date};
use laravel::validation::Sometimes;
use serde_json::{Value, json};

use crate::http::errors::not_found;
use crate::models::{DomainTag, ShortUrl};

#[laravel::input]
#[validate(anyone)]
pub struct NewShortUrl {
    #[validate(required, url, max_length(2048))]
    pub original_url: String,
    #[serde(default)]
    #[validate(max_items(50), each(max_length(255)))]
    pub domain_tags: Vec<String>,
    pub is_active: Option<bool>,
    pub started_at: Option<Date>,
    pub ended_at: Option<Date>,
}

#[laravel::input(fills = ShortUrl)]
#[validate(anyone)]
pub struct EditShortUrl {
    #[validate(required, url, max_length(2048))]
    pub original_url: String,
    pub is_active: Sometimes<bool>,
    pub started_at: Sometimes<Date>,
    pub ended_at: Sometimes<Date>,
}

pub async fn index() -> laravel::Result<Json<Value>> {
    let short_urls = ShortUrl::query().order_by(ShortUrl::id).get().await?;
    let data: Vec<Value> = short_urls.iter().map(|short_url| resource(short_url, false)).collect();

    Ok(Json(json!({ "data": data })))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Response> {
    Ok(match find_with_tags(id).await? {
        Some(short_url) => Json(resource(&short_url, true)).into_response(),
        None => not_found("Short URL not found."),
    })
}

pub async fn store(Valid(input): Valid<NewShortUrl>) -> laravel::Result<Created<Value>> {
    let today = laravel::time::today();

    let short_url = create!(ShortUrl {
        original_url: &input.original_url,
        slug: laravel::str::random(10),
        is_active: input.is_active.unwrap_or(true),
        started_at: input.started_at.unwrap_or(today),
        ended_at: input.ended_at.unwrap_or(today.plus(1.years())),
    })
    .await?;

    sync_tags(&short_url, &input.domain_tags).await?;

    let short_url = find_with_tags(short_url.id).await?.or_abort(404)?;

    Ok(Created(resource(&short_url, true)))
}

pub async fn update(Params(id): Params<i64>, Valid(input): Valid<EditShortUrl>) -> laravel::Result<Response> {
    let Some(mut short_url) = ShortUrl::find(id).await? else {
        return Ok(not_found("Short URL not found."));
    };

    update!(short_url { ..input }).await?;

    let short_url = find_with_tags(id).await?.or_abort(404)?;

    Ok(Json(resource(&short_url, true)).into_response())
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Response> {
    let Some(short_url) = ShortUrl::find(id).await? else {
        return Ok(not_found("Short URL not found."));
    };

    short_url.delete().await?;

    Ok(NoContent.into_response())
}

pub async fn find_with_tags(id: i64) -> laravel::Result<Option<ShortUrl>> {
    ShortUrl::query()
        .with(ShortUrl::domain_tags)
        .filter(ShortUrl::id.eq(id))
        .first()
        .await
}

pub async fn sync_tags(short_url: &ShortUrl, names: &[String]) -> laravel::Result<()> {
    let mut tag_ids = Vec::new();

    for name in names {
        let tag = DomainTag::first_or_create(DomainTag::name.eq(name), create!(DomainTag { .. })).await?;
        tag_ids.push(tag.id);
    }

    short_url.domain_tags().sync(&tag_ids).await?;

    Ok(())
}

pub fn resource(short_url: &ShortUrl, with_tags: bool) -> Value {
    let mut resource = json!({
        "id": short_url.id.to_string(),
        "slug": short_url.slug,
        "original_url": short_url.original_url,
        "is_active": short_url.is_active,
        "started_at": short_url.started_at.to_string(),
        "ended_at": short_url.ended_at.to_string(),
        "created_at": short_url.created_at.format("%Y-%m-%d %H:%M:%S").to_string(),
    });

    if with_tags {
        let tags: Vec<&str> = short_url.domain_tags.iter().map(|tag| tag.name.as_str()).collect();
        resource["domain_tags"] = json!(tags);
    }

    resource
}
