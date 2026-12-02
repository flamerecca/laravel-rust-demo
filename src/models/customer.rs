use laravel::crypt::Encrypted;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Customer {
    pub id: i64,
    pub name: String,
    #[serde(skip)]
    pub email: Encrypted<String>,
    #[serde(skip)]
    pub phone: Encrypted<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Customer {
    pub fn mask_phone(phone: &str) -> String {
        let length = phone.chars().count();

        if length <= 4 {
            return "*".repeat(length);
        }

        let tail: String = phone.chars().skip(length - 4).collect();

        format!("{}{tail}", "*".repeat(length - 4))
    }
}

#[factory(Customer)]
pub struct CustomerFactory;

impl CustomerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
        create!(Customer {
            name: fake.name(),
            email: fake.unique().email(),
            phone: "0912345678",
        })
    }
}
