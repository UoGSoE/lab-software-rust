use laravel::model::update;
use laravel::prelude::*;

use crate::events::SomethingNoteworthyHappened;
use crate::http::{chosen_session_owning, success_toast};
use crate::models::{Software, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    mut software: Software,
) -> laravel::Result<Redirect> {
    chosen_session_owning(&session, &user, software.academic_session_id).await?;
    ensure_can_remove(&user, &software)?;

    update!(software {
        removed_by: user.id,
        removed_at: laravel::now()
    })
    .await?;

    if software.course_id.is_none() {
        SomethingNoteworthyHappened::by(
            &user,
            format!("Marked the college-wide software {} for removal.", software.name),
        )
        .dispatch()
        .await?;
    }
    success_toast(format!("{} marked for removal!", software.name))?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    session: Session,
    mut software: Software,
) -> laravel::Result<Redirect> {
    chosen_session_owning(&session, &user, software.academic_session_id).await?;
    ensure_can_remove(&user, &software)?;

    update!(software {
        removed_by: None,
        removed_at: None
    })
    .await?;

    if software.course_id.is_none() {
        SomethingNoteworthyHappened::by(
            &user,
            format!("Kept the college-wide software {} after all.", software.name),
        )
        .dispatch()
        .await?;
    }
    success_toast(format!("{} is no longer marked for removal.", software.name))?;

    Ok(Redirect::back())
}

/// Anyone may mark a course's software for removal, but only admins may touch the college-wide list.
fn ensure_can_remove(user: &User, software: &Software) -> laravel::Result<()> {
    laravel::abort_unless(software.course_id.is_some() || user.is_admin, 403)
}
