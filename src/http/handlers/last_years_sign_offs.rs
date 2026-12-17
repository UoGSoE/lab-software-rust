use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::success_toast;
use crate::mail::LastYearsCourse;
use crate::models::User;

/// The page the "Looks good to me" link in the opening email leads to. It only shows what will happen,
/// because email security scanners open links by themselves; the button on the page does the signing off.
pub async fn show(user: User) -> laravel::Result<Page> {
    let courses = LastYearsCourse::for_user(&user).await?;
    let done = user.has_signed_off_last_years_courses().await?;

    Ok(inertia::render(
        "SignOffLastYear",
        props! {
            name => user.forenames.clone(),
            courses,
            done,
            requestsOpen => user.can_edit_software().await?,
        },
    ))
}

pub async fn store(user: User) -> laravel::Result<Redirect> {
    laravel::abort_unless(user.can_edit_software().await?, 403)?;

    user.sign_off_last_years_courses().await?;

    success_toast("Done! Last year's software will be used again this year.")?;

    Ok(Redirect::back())
}
