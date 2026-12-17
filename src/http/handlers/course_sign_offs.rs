use laravel::prelude::*;

use crate::http::{chosen_session_owning, success_toast};
use crate::models::{Course, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    course: Course,
) -> laravel::Result<Redirect> {
    chosen_session_owning(&session, &user, course.academic_session_id).await?;

    course.sign_off(&user).await?;

    success_toast(format!("{} signed off!", course.code))?;

    Ok(Redirect::back())
}
