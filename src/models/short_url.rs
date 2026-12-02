use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{DomainOwner, DomainTag};

#[model]
pub struct ShortUrl {
    pub id: i64,
    pub domain_owner_id: Option<i64>,
    pub original_url: String,
    pub slug: String,
    pub is_active: bool,
    pub started_at: Date,
    pub ended_at: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub domain_owner: BelongsTo<Option<DomainOwner>>,
    #[belongs_to_many]
    pub domain_tags: BelongsToMany<DomainTag>,
}

#[factory(ShortUrl)]
pub struct ShortUrlFactory;

impl ShortUrlFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ShortUrl> {
        create!(ShortUrl {
            original_url: "https://www.example.com/some/very/long/url",
            slug: laravel::str::random(10),
            is_active: true,
            started_at: laravel::time::today(),
            ended_at: laravel::time::today(),
        })
    }
}
