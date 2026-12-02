use laravel::config::Section;
use laravel::http::client;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::bad_version::first_bad_version;
use crate::config::services::BadVersionApi;
use crate::services::slow_order::UpstreamError;

const LAST_VERSION: u32 = 1 << 20;

pub async fn index(api: Section<BadVersionApi>) -> laravel::Result<Json<serde_json::Value>> {
    let version = first_bad_version(1, LAST_VERSION, |version| {
        let url = format!("{}/bad-version", api.url);

        async move { is_bad(&url, version).await }
    })
    .await?;

    Ok(Json(json!({ "version": version })))
}

async fn is_bad(url: &str, version: u32) -> laravel::Result<bool> {
    let response = client::get(url).query([("version", version)]).await?;

    if !response.successful() {
        return Err(UpstreamError::Failed(response.status().as_u16()).into());
    }

    let body: serde_json::Value = response.json()?;

    Ok(body["isBad"].as_bool().unwrap_or_default())
}
