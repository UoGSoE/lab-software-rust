use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct School {
    pub id: u64,
    pub name: String,
    pub course_prefix: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(School)]
pub struct SchoolFactory;

impl SchoolFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<School> {
        create!(School {
            name: fake.company(),
            course_prefix: fake.unique().alphanumeric(4).to_uppercase(),
        })
    }
}
