use laravel::prelude::*;
use laravel::session::Session;
use laravel::validation::invalid;

use crate::events::SomethingNoteworthyHappened;
use crate::http::success_toast;
use crate::models::{AcademicSession, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewAcademicYear {
    #[validate(
        required,
        regex(r"\A[0-9]{4}-[0-9]{4}\z").message("Academic years look like 2027-2028."),
        unique(AcademicSession::name),
        label = "academic year"
    )]
    pub name: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewAcademicYear>,
) -> laravel::Result<Redirect> {
    let current = AcademicSession::current().await?;

    if !follows_on(&input.name) {
        invalid!(name => "The second year should be the one after the first, like 2027-2028.");
    }
    if input.name <= current.name {
        invalid!(name => format!("The new academic year must come after {}.", current.name));
    }

    let new_year = AcademicSession::start_new_year(&input.name).await?;
    session.put("academic_session_id", new_year.id);

    SomethingNoteworthyHappened::by(
        &user,
        format!(
            "Started {}, copying the courses and software from {}.",
            new_year.name, current.name
        ),
    )
    .dispatch()
    .await?;

    success_toast(format!(
        "{} has started, with the courses and software from {}.",
        new_year.name, current.name
    ))?;

    Ok(Redirect::back())
}

/// Lets an admin look at another academic year. Only the current one can be changed.
pub async fn switch(session: Session, academic_session: AcademicSession) -> Redirect {
    session.put("academic_session_id", academic_session.id);

    Redirect::to("/")
}

/// "2027-2028" follows on; "2027-2029" doesn't.
fn follows_on(name: &str) -> bool {
    let Some((first, second)) = name.split_once('-') else {
        return false;
    };

    matches!((first.parse::<u32>(), second.parse::<u32>()), (Ok(first), Ok(second)) if second == first + 1)
}
