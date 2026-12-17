use laravel::db;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::session::Session;
use laravel::time::Timestamp;

use crate::models::{Course, Software, User};

#[model]
pub struct AcademicSession {
    pub id: u64,
    pub name: String,
    #[default]
    pub is_default: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub courses: HasMany<Course>,
    #[has_many]
    pub software: HasMany<Software>,
}

impl AcademicSession {
    pub async fn find_or_create_course(&self, code: &str) -> laravel::Result<Course> {
        Course::first_or_create(
            Course::academic_session_id.eq(self.id) & Course::code.eq(code),
            create!(Course { title: code, .. }),
        )
        .await
    }

    /// The year the user is working in. Only admins may switch to another year; everyone else always gets the current one.
    pub async fn chosen(session: &Session, user: &User) -> laravel::Result<AcademicSession> {
        if user.is_admin
            && let Some(id) = session.get::<u64>("academic_session_id")
            && let Some(chosen) = AcademicSession::find(id).await?
        {
            return Ok(chosen);
        }

        AcademicSession::current().await
    }

    /// Makes this the year everyone works in, and the only default.
    pub async fn make_default(&mut self) -> laravel::Result<()> {
        db::transaction(async |_| {
            update!(AcademicSession::query().filter(AcademicSession::is_default.eq(true)) { is_default: false })
                .await?;
            update!(self { is_default: true }).await?;

            Ok(())
        })
        .await
    }

    /// Starts a new academic year: copies the current year's courses and software into it and makes it the current year.
    /// Sign-offs aren't copied, so everyone confirms their courses again.
    pub async fn start_new_year(name: &str) -> laravel::Result<AcademicSession> {
        db::transaction(async |_| {
            let current = AcademicSession::current().await?;
            let mut new_year = create!(AcademicSession { name }).await?;

            current.copy_forward_to(&new_year).await?;
            new_year.make_default().await?;

            Ok(new_year)
        })
        .await
    }

    /// Copies this year's courses and software into another year. Software marked for removal stays marked,
    /// so the sysadmins can see whether anyone else still needs it before taking it off the lab images.
    ///
    /// Each copy is a single INSERT ... SELECT, so the database does the work in two round trips however
    /// many thousands of rows there are. Software finds its new course by code, which is unique within a year.
    async fn copy_forward_to(&self, new_year: &AcademicSession) -> laravel::Result<()> {
        let (from, to) = (self.id, new_year.id);

        db::query!(
            "INSERT INTO courses (title, code, academic_session_id, created_at, updated_at)
             SELECT title, code, {to}, now(), now()
             FROM courses
             WHERE academic_session_id = {from}"
        )
        .insert()
        .await?;

        db::query!(
            "INSERT INTO software (
                 name, version, os, lab, config, notes, is_new, is_free, licence_type, licence_details,
                 created_by, removed_by, removed_at, academic_session_id, course_id, created_at, updated_at
             )
             SELECT
                 software.name, software.version, software.os, software.lab, software.config, software.notes,
                 software.is_new, software.is_free, software.licence_type, software.licence_details,
                 software.created_by, software.removed_by, software.removed_at, {to}, new_course.id, now(), now()
             FROM software
             LEFT JOIN courses AS old_course ON old_course.id = software.course_id
             LEFT JOIN courses AS new_course
                 ON new_course.academic_session_id = {to} AND new_course.code = old_course.code
             WHERE software.academic_session_id = {from}"
        )
        .insert()
        .await?;

        Ok(())
    }

    /// The academic session before this one. Session names are like "2025-2026", so they sort by year.
    pub async fn previous(&self) -> laravel::Result<Option<AcademicSession>> {
        AcademicSession::query()
            .filter(AcademicSession::name.lt(&self.name))
            .order_by(AcademicSession::name.desc())
            .first()
            .await
    }

    pub async fn current() -> laravel::Result<AcademicSession> {
        AcademicSession::query()
            .filter(AcademicSession::is_default.eq(true))
            .first_or_fail()
            .await
    }
}

#[factory(AcademicSession)]
pub struct AcademicSessionFactory;

impl AcademicSessionFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<AcademicSession> {
        let year = laravel::now().year();

        create!(AcademicSession {
            name: format!("{}-{}", year, year + 1),
        })
    }

    pub fn current(self) -> Self {
        self.state(|session, _| session.is_default(true))
    }
}
