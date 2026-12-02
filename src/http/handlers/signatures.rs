use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;

use crate::http::errors::invalid;
use crate::models::Signature;

#[laravel::input(fills = Signature)]
#[validate(anyone)]
pub struct NewSignature {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(max_length(255))]
    pub phone: Option<String>,
    pub comment: Option<String>,
}

pub async fn store(Valid(input): Valid<NewSignature>) -> laravel::Result<Response> {
    let signed = Signature::first_where(Signature::email.eq(&input.email)).await?;

    if signed.is_some() {
        return Ok(invalid("This email has already been used to sign."));
    }

    let signature = create!(Signature { ..input }).await?;

    Ok(Created(serde_json::json!({
        "id": signature.id,
        "name": signature.name,
        "email": signature.email,
        "phone": signature.phone,
        "comment": signature.comment,
        "created_at": signature.created_at,
    }))
    .into_response())
}
