use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::model::update;
use laravel::prelude::*;
use laravel::view::Html;
use serde::Serialize;

use crate::events::SomethingNoteworthyHappened;
use crate::http::success_toast;
use crate::mail::{SystemClosing, SystemOpen};
use crate::models::{AcademicSession, Course, Setting, User};

#[laravel::query]
#[derive(Serialize)]
pub struct UserFilters {
    #[default]
    #[validate(max_length(100))]
    search: String,
    #[default]
    admins: bool,
    #[default]
    not_signed_off: bool,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<UserFilters>,
) -> laravel::Result<Page> {
    let academic_session = AcademicSession::chosen(&session, &user).await?;
    let year = academic_session.id;
    let search = filters.search.trim().to_owned();

    let mut users = User::query()
        .with(User::courses.query(move |courses| {
            courses
                .filter(Course::academic_session_id.eq(year))
                .order_by(Course::code.asc())
        }))
        .order_by(User::surname.asc())
        .order_by(User::forenames.asc());

    if !search.is_empty() {
        users = users.filter(db::any(vec![
            User::surname.contains(&search),
            User::forenames.contains(&search),
            User::email.contains(&search),
            User::username.contains(&search),
        ]));
    }
    if filters.admins {
        users = users.filter(User::is_admin.eq(true));
    }
    if filters.not_signed_off {
        users = users.doesnt_have_where(User::courses, Course::academic_session_id.eq(year));
    }

    let me = user.id;
    let users = users
        .paginate(50)
        .await?
        .with_query_string()
        .map(move |user| UserRow::new(user, me));

    Ok(inertia::render(
        "Users/Index",
        props! {
            academicSession => academic_session.name,
            users,
            filters,
        },
    ))
}

/// Makes someone an admin, or takes their admin rights away. Admins can't demote themselves, so the
/// app can't end up with nobody able to run it.
pub async fn toggle_admin(Authenticated(admin): Authenticated<User>, mut user: User) -> laravel::Result<Redirect> {
    laravel::abort_if(user.id == admin.id, 403)?;

    let is_admin = !user.is_admin;
    update!(user { is_admin }).await?;

    let message = if is_admin {
        format!("Made {} an admin.", user.full_name())
    } else {
        format!("Removed {}'s admin rights.", user.full_name())
    };
    SomethingNoteworthyHappened::by(&admin, message.clone())
        .dispatch()
        .await?;
    success_toast(message)?;

    Ok(Redirect::back())
}

/// What this person's email will look like on the day requests open. Nothing is sent, and the sign-off
/// button goes nowhere, so an admin looking at it can't sign anything off on their behalf.
pub async fn preview_opening_email(user: User) -> laravel::Result<Html> {
    let mut email = SystemOpen::for_user(&user).await?;
    if email.sign_off_url.is_some() {
        email.sign_off_url = Some("#".to_owned());
    }

    rendered(mail::render(email)?)
}

/// The reminder sent before requests close. It's the same for everyone who gets it.
pub async fn preview_closing_email() -> laravel::Result<Html> {
    let setting = Setting::current().await?;
    let closes_on = setting.requests_close_on.unwrap_or(Setting::today()?);

    rendered(mail::render(SystemClosing::new(closes_on))?)
}

fn rendered(email: laravel::mail::Email) -> laravel::Result<Html> {
    Ok(Html::raw(email.html().unwrap_or_default()))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserRow {
    id: u64,
    name: String,
    username: String,
    email: String,
    is_admin: bool,
    is_you: bool,
    signed_off: Vec<String>,
}

impl UserRow {
    fn new(user: User, me: u64) -> Self {
        Self {
            id: user.id,
            name: user.full_name(),
            signed_off: user.courses.iter().map(|course| course.code.clone()).collect(),
            is_you: user.id == me,
            username: user.username,
            email: user.email,
            is_admin: user.is_admin,
        }
    }
}
