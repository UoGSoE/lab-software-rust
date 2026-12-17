use laravel::db::Condition;
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{AcademicSession, Software, User};

#[model]
pub struct Course {
    pub id: u64,
    pub title: String,
    pub code: String,
    pub academic_session_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub academic_session: BelongsTo<AcademicSession>,
    #[has_many]
    pub software: HasMany<Software>,
    #[belongs_to_many]
    pub users: BelongsToMany<User>,
}

impl Course {
    pub async fn sign_off(&self, user: &User) -> laravel::Result<()> {
        if self.is_signed_off_by(user).await? {
            return Ok(());
        }

        self.users().attach(user).await?;

        Ok(())
    }

    pub async fn is_signed_off_by(&self, user: &User) -> laravel::Result<bool> {
        self.users().query().filter(User::id.eq(user.id)).exists().await
    }

    pub fn in_session(session: &AcademicSession) -> Condition {
        Course::academic_session_id.eq(session.id)
    }
}

#[factory(Course)]
pub struct CourseFactory;

impl CourseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Course> {
        let prefix = fake.pick(&["ENG", "PHAS", "MATH", "CHEM", "GES", "COMP"]);
        let number: u32 = fake.unique().number(1000..=9999);

        create!(Course {
            title: fake.sentence(),
            code: format!("{prefix}{number}"),
            academic_session: AcademicSession::factory(),
        })
    }
}
