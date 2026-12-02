use app::events::OrderShipped;
use app::listeners::reward_gift_card;
use app::models::{GiftCard, Order, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_customer_receives_a_gift_card(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let order = Order::factory().shipped().for_(Order::user, &user).create().await?;

    app.listener(reward_gift_card, OrderShipped { order_id: order.id })
        .await?;

    let cards = GiftCard::query().filter(GiftCard::user_id.eq(user.id)).get().await?;
    assert_eq!(cards.len(), 1);
    assert!(!cards[0].code.is_empty());
    assert!(
        GiftCard::query()
            .filter(GiftCard::user_id.eq(other.id))
            .get()
            .await?
            .is_empty()
    );

    Ok(())
}
