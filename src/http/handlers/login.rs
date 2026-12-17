use laravel::auth::Auth;
use laravel::config::Section;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use crate::config::sso::Sso;
use crate::http::handlers::courses;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, max_length(255))]
    username: String,
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn show(sso: Section<Sso>) -> Page {
    inertia::render("auth/Login", props! { ssoEnabled => sso.enabled })
}

pub async fn store(auth: Auth<User>, sso: Section<Sso>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    if sso.enabled {
        laravel::abort!(403, "SSO is enabled");
    }

    let limit = Limit::per_minute(5);
    let key = format!("local-login:{}|{}", login.username, login.request().ip());

    rate_limit::check(&key, limit).await??;

    if let Err(error) = auth.attempt(&login.username, &login.password).await {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(courses::index, ()))
}
