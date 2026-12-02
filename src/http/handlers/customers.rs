use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde::Serialize;
use serde_json::json;

use crate::models::Customer;

#[laravel::input(fills = Customer)]
#[validate(anyone)]
pub struct NewCustomer {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(required, max_length(32))]
    pub phone: String,
}

#[laravel::input(fills = Customer)]
#[validate(anyone)]
pub struct EditCustomer {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    #[validate(required, email, max_length(255))]
    pub email: Sometimes<String>,
    #[validate(required, max_length(32))]
    pub phone: Sometimes<String>,
}

#[laravel::query]
pub struct CustomerFilters {
    pub keyword: Option<String>,
    #[default = 10]
    #[validate(min_value(1), max_value(100))]
    pub per_page: u32,
}

#[derive(Serialize)]
pub struct CustomerResource {
    id: i64,
    name: String,
    email: String,
    phone: String,
    joined: String,
}

impl From<&Customer> for CustomerResource {
    fn from(customer: &Customer) -> Self {
        Self {
            id: customer.id,
            name: customer.name.clone(),
            email: customer.email.to_string(),
            phone: Customer::mask_phone(&customer.phone),
            joined: customer.created_at.format("%Y-%m-%d").to_string(),
        }
    }
}

pub async fn index(Query(filters): Query<CustomerFilters>) -> laravel::Result<Json<serde_json::Value>> {
    let mut query = Customer::query().order_by(Customer::id);

    if let Some(keyword) = &filters.keyword {
        query = query.filter(Customer::name.like(format!("%{keyword}%")));
    }

    let page = query.paginate(u64::from(filters.per_page)).await?;
    let data: Vec<CustomerResource> = page.items().iter().map(CustomerResource::from).collect();

    Ok(Json(json!({
        "data": data,
        "meta": {
            "current_page": page.current_page(),
            "per_page": filters.per_page,
            "total": page.total(),
        },
    })))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Response> {
    Ok(match Customer::find(id).await? {
        Some(customer) => Json(CustomerResource::from(&customer)).into_response(),
        None => not_found(),
    })
}

pub async fn store(Valid(input): Valid<NewCustomer>) -> laravel::Result<Created<CustomerResource>> {
    let customer = create!(Customer { ..input }).await?;

    Ok(Created(CustomerResource::from(&customer)))
}

pub async fn update(Params(id): Params<i64>, Valid(input): Valid<NewCustomer>) -> laravel::Result<Response> {
    let Some(mut customer) = Customer::find(id).await? else {
        return Ok(not_found());
    };

    update!(customer { ..input }).await?;

    Ok(Json(CustomerResource::from(&customer)).into_response())
}

pub async fn patch(Params(id): Params<i64>, Valid(input): Valid<EditCustomer>) -> laravel::Result<Response> {
    let Some(mut customer) = Customer::find(id).await? else {
        return Ok(not_found());
    };

    update!(customer { ..input }).await?;

    Ok(Json(CustomerResource::from(&customer)).into_response())
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Response> {
    let Some(customer) = Customer::find(id).await? else {
        return Ok(not_found());
    };

    customer.delete().await?;

    Ok(NoContent.into_response())
}

fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        Json(json!({
            "message": "找不到該客戶。",
            "errors": { "id": ["此客戶不存在。"] },
        })),
    )
        .into_response()
}
