use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsToMany, Faker, IntoCreate, Relation, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{AcademicSession, Course, Setting, Software};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    #[auth(username)]
    pub username: String,
    pub surname: String,
    pub forenames: String,
    pub email: String,
    #[default]
    pub is_admin: bool,
    #[default]
    pub is_staff: bool,
    pub school: Option<String>,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub courses: BelongsToMany<Course>,
}

impl User {
    pub fn full_name(&self) -> String {
        format!("{} {}", self.forenames, self.surname)
    }

    /// Admins can always change things; everyone else only while software requests are open.
    pub async fn can_edit_software(&self) -> laravel::Result<bool> {
        if self.is_admin {
            return Ok(true);
        }

        Ok(Setting::current().await?.requests_are_open_on(Setting::today()?))
    }

    /// Only the current academic year can be changed; past years are a record of what was asked for.
    pub async fn can_edit_in(&self, academic_session: &AcademicSession) -> laravel::Result<bool> {
        Ok(academic_session.is_default && self.can_edit_software().await?)
    }

    /// The courses this user signed off in an academic session, with their software.
    pub async fn signed_off_courses_in(&self, session: &AcademicSession) -> laravel::Result<Vec<Course>> {
        self.courses()
            .query()
            .filter(Course::academic_session_id.eq(session.id))
            .with(Course::software.query(|software| software.order_by(Software::name.asc())))
            .order_by(Course::code.asc())
            .get()
            .await
    }

    /// This year's copies of the courses the user signed off last year.
    /// Courses that don't run this year are left out.
    async fn this_years_copies_of_last_years_courses(&self) -> laravel::Result<Vec<Course>> {
        let current = AcademicSession::current().await?;
        let Some(previous) = current.previous().await? else {
            return Ok(Vec::new());
        };

        let mut copies = Vec::new();
        for last_year in self.signed_off_courses_in(&previous).await? {
            let this_year =
                Course::first_where(Course::academic_session_id.eq(current.id) & Course::code.eq(&last_year.code))
                    .await?;
            copies.extend(this_year);
        }

        Ok(copies)
    }

    pub async fn sign_off_last_years_courses(&self) -> laravel::Result<()> {
        for course in self.this_years_copies_of_last_years_courses().await? {
            course.sign_off(self).await?;
        }

        Ok(())
    }

    /// True once every course from last year that runs again this year is signed off.
    pub async fn has_signed_off_last_years_courses(&self) -> laravel::Result<bool> {
        let copies = self.this_years_copies_of_last_years_courses().await?;
        if copies.is_empty() {
            return Ok(false);
        }

        for course in &copies {
            if !course.is_signed_off_by(self).await? {
                return Ok(false);
            }
        }

        Ok(true)
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        let name = user.full_name();
        let address = Address::new(&user.email);

        // People added by the spreadsheet import have no name until they first log in.
        if name.trim().is_empty() {
            address
        } else {
            address.with_name(name.trim())
        }
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            username: fake.unique().user_name(),
            surname: fake.last_name(),
            forenames: fake.first_name(),
            email: fake.unique().email(),
            is_staff: true,
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.is_admin(true))
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
