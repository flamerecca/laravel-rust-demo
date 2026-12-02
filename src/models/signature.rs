use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Signature {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub comment: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Signature)]
pub struct SignatureFactory;

impl SignatureFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Signature> {
        create!(Signature {
            name: fake.name(),
            email: fake.unique().email(),
        })
    }
}
