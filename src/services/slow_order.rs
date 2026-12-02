use laravel::errors::Status;
use laravel::http::client;
use laravel::task;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, thiserror::Error, Status)]
pub enum UpstreamError {
    #[error("The upstream service failed with status {0}")]
    #[status(502)]
    Failed(u16),
}

#[derive(Debug, Serialize, PartialEq)]
pub struct SlowOrderResult {
    #[serde(rename = "userChecked")]
    pub user_checked: String,
    pub twd: i64,
    #[serde(rename = "dateChecked")]
    pub date_checked: bool,
}

pub async fn check(base_url: &str, user: &str, usd: i64, date: &str) -> laravel::Result<SlowOrderResult> {
    let (user_check, exchange, date_check) = task::try_join!(
        client::get(format!("{base_url}/user-check"))
            .query([("user", user)])
            .send(),
        client::get(format!("{base_url}/exchange-rate"))
            .query([("usd", usd.to_string())])
            .send(),
        client::get(format!("{base_url}/date-check"))
            .query([("date", date)])
            .send(),
    )?;

    for response in [&user_check, &exchange, &date_check] {
        if !response.successful() {
            return Err(UpstreamError::Failed(response.status().as_u16()).into());
        }
    }

    let user_check: Value = user_check.json()?;
    let exchange: Value = exchange.json()?;
    let date_check: Value = date_check.json()?;

    Ok(SlowOrderResult {
        user_checked: user_check["response"].as_str().unwrap_or_default().to_string(),
        twd: exchange["twd"].as_i64().unwrap_or_default(),
        date_checked: date_check["isChecked"].as_bool().unwrap_or_default(),
    })
}
