use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::json;

use crate::events::SomethingNoteworthyHappened;
use crate::http::success_toast;
use crate::models::{AcademicSession, School, Setting, User};

#[laravel::input(fills = Setting)]
#[validate(authenticated)]
pub struct RequestPeriod {
    #[validate(required, label = "opening date")]
    pub requests_open_on: Date,
    #[validate(required, after_or_equal(requests_open_on), label = "closing date")]
    pub requests_close_on: Date,
    #[validate(required, min_value(0), max_value(60))]
    pub reminder_days: i32,
}

pub async fn show() -> laravel::Result<Page> {
    let setting = Setting::current().await?;
    let schools = School::query().order_by(School::name.asc()).get().await?;
    let academic_sessions = AcademicSession::query()
        .order_by(AcademicSession::name.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Settings/Index",
        props! {
            requestPeriod => json!({
                "requests_open_on": setting.requests_open_on,
                "requests_close_on": setting.requests_close_on,
                "reminder_days": setting.reminder_days,
            }),
            schools,
            academicSessions => academic_sessions,
        },
    ))
}

pub async fn update_request_period(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<RequestPeriod>,
) -> laravel::Result<Redirect> {
    let mut setting = Setting::current().await?;

    update!(setting { ..&input }).await?;

    SomethingNoteworthyHappened::by(
        &user,
        format!(
            "Set software requests to open on {} and close on {}, with reminders {} days before closing.",
            input.requests_open_on.strftime("%-d %B %Y"),
            input.requests_close_on.strftime("%-d %B %Y"),
            input.reminder_days
        ),
    )
    .dispatch()
    .await?;

    success_toast("Software request period updated!")?;

    Ok(Redirect::back())
}
