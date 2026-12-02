use laravel::model::create;

use crate::models::GiftCard;

pub async fn create_for_customer(user_id: i64) -> laravel::Result<GiftCard> {
    create!(GiftCard {
        user_id,
        code: laravel::str::random(16).to_uppercase(),
    })
    .await
}
