use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    Shipped,
}

#[model]
pub struct Order {
    pub id: i64,
    pub user_id: i64,
    pub status: OrderStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            status: OrderStatus::Pending,
            ..
        })
    }

    pub fn shipped(self) -> Self {
        self.state(|order, _| order.status(OrderStatus::Shipped))
    }
}
