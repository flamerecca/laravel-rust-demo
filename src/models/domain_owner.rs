use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct DomainOwner {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub company: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(DomainOwner)]
pub struct DomainOwnerFactory;

impl DomainOwnerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<DomainOwner> {
        create!(DomainOwner {
            name: fake.name(),
            email: fake.unique().email(),
        })
    }
}
