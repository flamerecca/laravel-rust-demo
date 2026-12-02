use app::events::OrderShipped;
use app::listeners::reward_gift_card;
use app::models::{Order, OrderStatus, User};
use laravel::event::{self, Queued};
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn shipping_an_order_dispatches_the_event(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let order = Order::factory().for_(Order::user, &user).create().await?;
    let events = event::fake();

    app.post(format!("/api/orders/{}/shipped", order.id))
        .await
        .assert_ok()
        .assert_json_path("status", "shipped");

    events.assert_dispatched_where::<OrderShipped>(|event| event.order_id == order.id);
    assert_eq!(Order::find_or_fail(order.id).await?.status, OrderStatus::Shipped);

    Ok(())
}

#[laravel::test]
async fn the_reward_listener_is_queued(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let order = Order::factory().for_(Order::user, &user).create().await?;
    let queue = queue::fake();

    app.post(format!("/api/orders/{}/shipped", order.id)).await.assert_ok();

    queue.assert_pushed_where::<Queued<reward_gift_card>>(|job| job.order_id == order.id);

    Ok(())
}

#[laravel::test]
async fn an_order_cannot_ship_twice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let order = Order::factory().shipped().for_(Order::user, &user).create().await?;
    let events = event::fake();

    app.post(format!("/api/orders/{}/shipped", order.id))
        .await
        .assert_unprocessable();

    events.assert_nothing_dispatched();

    Ok(())
}

#[laravel::test]
async fn a_missing_order_is_not_found(app: Application) {
    app.post("/api/orders/999999/shipped").await.assert_not_found();
}
