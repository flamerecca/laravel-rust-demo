use laravel::model::update;
use laravel::prelude::*;

use crate::events::OrderShipped;
use crate::http::errors::invalid;
use crate::models::{Order, OrderStatus};

pub async fn store(mut order: Order) -> laravel::Result<Response> {
    if order.status == OrderStatus::Shipped {
        return Ok(invalid("The order has already been shipped."));
    }

    update!(order {
        status: OrderStatus::Shipped
    })
    .await?;

    OrderShipped { order_id: order.id }.dispatch().await?;

    Ok(Json(&order).into_response())
}
