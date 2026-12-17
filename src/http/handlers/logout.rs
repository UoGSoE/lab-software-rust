use laravel::auth::Auth;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;

use crate::models::User;

pub async fn show() -> Page {
    inertia::render("auth/LoggedOut", props! {})
}

pub async fn store(auth: Auth<User>, inertia: Inertia, session: Session) -> laravel::Result<Redirect> {
    auth.logout().await?;
    session.put("force_reauth", true);

    inertia.clear_history();

    Ok(redirect!(show))
}
