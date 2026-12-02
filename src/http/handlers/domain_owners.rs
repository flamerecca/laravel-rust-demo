use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde::Serialize;
use serde_json::json;

use crate::http::errors::not_found;
use crate::models::DomainOwner;

#[laravel::input(fills = DomainOwner)]
#[validate(anyone)]
pub struct NewDomainOwner {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(max_length(255))]
    pub company: Option<String>,
}

#[laravel::input(fills = DomainOwner)]
#[validate(anyone)]
pub struct EditDomainOwner {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    #[validate(required, email, max_length(255))]
    pub email: Sometimes<String>,
    #[validate(max_length(255))]
    pub company: Sometimes<Option<String>>,
}

#[derive(Serialize)]
pub struct DomainOwnerResource {
    pub id: String,
    pub name: String,
    pub email: String,
    pub company: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&DomainOwner> for DomainOwnerResource {
    fn from(owner: &DomainOwner) -> Self {
        Self {
            id: owner.id.to_string(),
            name: owner.name.clone(),
            email: owner.email.clone(),
            company: owner.company.clone(),
            created_at: owner.created_at.to_string(),
            updated_at: owner.updated_at.to_string(),
        }
    }
}

pub async fn index() -> laravel::Result<Json<serde_json::Value>> {
    let owners = DomainOwner::query().order_by(DomainOwner::id).get().await?;
    let data: Vec<DomainOwnerResource> = owners.iter().map(DomainOwnerResource::from).collect();

    Ok(Json(json!({ "data": data })))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Response> {
    Ok(match DomainOwner::find(id).await? {
        Some(owner) => Json(DomainOwnerResource::from(&owner)).into_response(),
        None => not_found("Domain owner not found."),
    })
}

pub async fn store(Valid(input): Valid<NewDomainOwner>) -> laravel::Result<Created<DomainOwnerResource>> {
    let owner = create!(DomainOwner { ..input }).await?;

    Ok(Created(DomainOwnerResource::from(&owner)))
}

pub async fn update(Params(id): Params<i64>, Valid(input): Valid<EditDomainOwner>) -> laravel::Result<Response> {
    let Some(mut owner) = DomainOwner::find(id).await? else {
        return Ok(not_found("Domain owner not found."));
    };

    update!(owner { ..input }).await?;

    Ok(Json(DomainOwnerResource::from(&owner)).into_response())
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Response> {
    let Some(owner) = DomainOwner::find(id).await? else {
        return Ok(not_found("Domain owner not found."));
    };

    owner.delete().await?;

    Ok(NoContent.into_response())
}
