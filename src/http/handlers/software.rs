use laravel::db::Json;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::{chosen_session_owning, success_toast};
use crate::models::{AcademicSession, Os, Software, User};
use crate::validation::CourseCode;

#[laravel::input(fills = Software)]
#[validate(authenticated)]
pub struct SoftwareForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(255))]
    pub version: Option<String>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(distinct)]
    pub os: Vec<Os>,
    #[fill(skip)]
    #[transform(uppercase)]
    #[validate(required, max_length(255), CourseCode)]
    pub course_code: String,
    #[validate(max_length(255))]
    pub lab: Option<String>,
    #[validate(max_length(1024))]
    pub config: Option<String>,
    #[validate(max_length(1024))]
    pub notes: Option<String>,
    #[serde(default)]
    pub is_free: bool,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<SoftwareForm>,
) -> laravel::Result<Redirect> {
    let academic_session = AcademicSession::chosen(&session, &user).await?;
    let course = academic_session.find_or_create_course(&input.course_code).await?;
    let os = Json(input.os.clone());

    create!(Software {
        creator: &user,
        academic_session: &academic_session,
        course: &course,
        os,
        ..&input
    })
    .await?;

    success_toast(format!("{} added!", input.name))?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    session: Session,
    mut software: Software,
    Valid(input): Valid<SoftwareForm>,
) -> laravel::Result<Redirect> {
    let academic_session = chosen_session_owning(&session, &user, software.academic_session_id).await?;
    // College-wide software has its own form, and only admins may change it.
    laravel::abort_unless(software.course_id.is_some(), 404)?;
    let course = academic_session.find_or_create_course(&input.course_code).await?;
    let os = Json(input.os.clone());

    update!(software {
        course: &course,
        os,
        ..&input
    })
    .await?;

    success_toast(format!("{} updated!", software.name))?;

    Ok(Redirect::back())
}
