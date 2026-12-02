use laravel::event::Event;
use laravel::queue::Queueable;

#[derive(Event, Queueable)]
pub struct OrderShipped {
    pub order_id: i64,
}
