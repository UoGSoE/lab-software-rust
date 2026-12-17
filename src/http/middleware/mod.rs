mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::{AcademicSession, User};

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

/// Lets only admins through, like the PHP app's `Admin` middleware.
#[middleware]
pub async fn ensure_admin(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;

    if !user.is_some_and(|user| user.is_admin) {
        laravel::abort!(403);
    }

    Ok(next.run(request).await)
}

/// Lets people change software and sign off courses only in the current academic year, and only while
/// requests are open (admins can work outside the request period).
#[middleware]
pub async fn ensure_requests_open(request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = request.user::<User>().await? else {
        laravel::abort!(403);
    };

    let academic_session = AcademicSession::chosen(request.session()?, &user).await?;
    if !academic_session.is_default {
        laravel::abort!(403, "Past academic years can't be changed.");
    }

    if !user.can_edit_software().await? {
        laravel::abort!(403, "Software requests are closed at the moment.");
    }

    Ok(next.run(request).await)
}
