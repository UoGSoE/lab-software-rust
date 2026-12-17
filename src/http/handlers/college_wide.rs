//! Software installed on every student PC on campus, so nobody needs to request it for a course.

use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::events::SomethingNoteworthyHappened;
use crate::http::handlers::courses::SoftwareRow;
use crate::http::{chosen_session_owning, success_toast};
use crate::models::{AcademicSession, Os, Software, User};

#[laravel::input(fills = Software)]
#[validate(authenticated)]
pub struct CollegeWideForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(255))]
    pub version: Option<String>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(distinct)]
    pub os: Vec<Os>,
    #[validate(max_length(1024))]
    pub config: Option<String>,
    #[validate(max_length(1024))]
    pub notes: Option<String>,
    #[serde(default)]
    pub is_free: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let academic_session = AcademicSession::chosen(&session, &user).await?;
    let can_edit = user.is_admin && user.can_edit_in(&academic_session).await?;
    let software: Vec<SoftwareRow> = Software::query()
        .filter(Software::in_session(&academic_session) & Software::course_id.is_null())
        .order_by(Software::name.asc())
        .get()
        .await?
        .into_iter()
        .map(SoftwareRow::from)
        .collect();

    Ok(inertia::render(
        "CollegeWide/Index",
        props! {
            academicSession => academic_session.name,
            isPastYear => !academic_session.is_default,
            canEdit => can_edit,
            software,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<CollegeWideForm>,
) -> laravel::Result<Redirect> {
    let academic_session = AcademicSession::chosen(&session, &user).await?;

    create!(Software {
        creator: &user,
        academic_session: &academic_session,
        os: Json(input.os.clone()),
        ..&input
    })
    .await?;

    SomethingNoteworthyHappened::by(&user, format!("Added {} to the college-wide software.", input.name))
        .dispatch()
        .await?;
    success_toast(format!("{} added to the college-wide software.", input.name))?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    session: Session,
    mut software: Software,
    Valid(input): Valid<CollegeWideForm>,
) -> laravel::Result<Redirect> {
    chosen_session_owning(&session, &user, software.academic_session_id).await?;
    laravel::abort_unless(software.course_id.is_none(), 404)?;
    let old_name = software.name.clone();

    update!(software {
        os: Json(input.os.clone()),
        ..&input
    })
    .await?;

    SomethingNoteworthyHappened::by(&user, format!("Changed the college-wide software {old_name}."))
        .dispatch()
        .await?;
    success_toast(format!("{} updated!", software.name))?;

    Ok(Redirect::back())
}
