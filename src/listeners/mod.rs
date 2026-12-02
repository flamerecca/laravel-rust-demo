use laravel::event::{Event, listener};

use crate::actions::gift_cards;
use crate::events::OrderShipped;
use crate::models::Order;

#[listener(queued)]
pub async fn reward_gift_card(event: Event<OrderShipped>) -> laravel::Result<()> {
    let order = Order::find_or_fail(event.order_id).await?;

    gift_cards::create_for_customer(order.user_id).await?;

    Ok(())
}
