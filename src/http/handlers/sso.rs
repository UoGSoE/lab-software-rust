use laravel::auth::Auth;
use laravel::auth::social;
use laravel::config::Section;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::config::sso::Sso;
use crate::http::handlers::{courses, login};
use crate::models::User;

const PROVIDER: &str = "keycloak";

pub async fn redirect(sso: Section<Sso>, session: Session) -> laravel::Result<Redirect> {
    if !sso.enabled {
        return Ok(redirect!(login::show));
    }

    let provider = social::provider(PROVIDER);

    if session.pull::<bool>("force_reauth").unwrap_or(false) {
        return provider.with([("max_age", "0")]).redirect();
    }

    provider.redirect()
}

pub async fn callback(auth: Auth<User>, sso: Section<Sso>) -> laravel::Result<Redirect> {
    laravel::abort_unless(sso.enabled, 404)?;

    let profile = match social::user(PROVIDER).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(redirect!(login::show)),
        Err(error) => return Err(error.into()),
    };

    let details = SsoDetails::from(&profile);

    if details.email.is_empty() || details.username.is_empty() {
        tracing::warn!("Denying SSO login without an email address or username");
        laravel::abort!(403, "Authentication failed");
    }

    if details.is_student() && !sso.allow_students {
        tracing::warn!(email = %details.email, "Denying student login attempt");
        laravel::abort!(403, "Students are not allowed to login");
    }

    let mut user = find_user(&details).await?;

    if sso.admins_only && !user.as_ref().is_some_and(|user| user.is_admin) {
        tracing::warn!(email = %details.email, "Denying login attempt by non-admin");
        laravel::abort!(403, "Only admins can login");
    }

    if user.is_none() && sso.autocreate_new_users {
        user = Some(create_user(&details).await?);
    }

    let Some(mut user) = user else {
        tracing::warn!(email = %details.email, "Denying login attempt for unknown user");
        laravel::abort!(403, "Authentication failed");
    };

    refresh_user(&mut user, &details).await?;

    auth.login(&user).await?;

    Ok(Redirect::intended(courses::index, ()))
}

/// Finds the person by their GUID, which never changes. Falls back to their email address for people who
/// were added before they ever logged in (such as by the spreadsheet import), who have no GUID yet.
async fn find_user(details: &SsoDetails) -> laravel::Result<Option<User>> {
    if let Some(user) = User::first_where(User::username.eq(&details.username)).await? {
        return Ok(Some(user));
    }

    User::first_where(User::email.eq(&details.email)).await
}

/// Keeps names and email addresses in step with Keycloak, so a name change shows up at the next login.
/// A blank name from Keycloak never overwrites the one we have.
async fn refresh_user(user: &mut User, details: &SsoDetails) -> laravel::Result<()> {
    let keep_or = |current: &str, new: &str| {
        if new.is_empty() {
            current.to_owned()
        } else {
            new.to_owned()
        }
    };
    let surname = keep_or(&user.surname, &details.surname);
    let forenames = keep_or(&user.forenames, &details.forenames);

    update!(user {
        username: &details.username,
        email: &details.email,
        surname: surname,
        forenames: forenames,
    })
    .await
}

async fn create_user(details: &SsoDetails) -> laravel::Result<User> {
    create!(User {
        username: &details.username,
        email: &details.email,
        surname: &details.surname,
        forenames: &details.forenames,
        is_staff: !details.is_student(),
        password: laravel::str::random(64),
    })
    .await
}

struct SsoDetails {
    email: String,
    username: String,
    surname: String,
    forenames: String,
}

impl SsoDetails {
    fn is_student(&self) -> bool {
        let username = self.username.as_bytes();

        username.len() == 8 && username[..7].iter().all(u8::is_ascii_digit) && username[7].is_ascii_alphabetic()
    }
}

impl From<&social::User> for SsoDetails {
    fn from(profile: &social::User) -> Self {
        let claim = |name: &str| profile.raw[name].as_str().unwrap_or_default().trim().to_owned();

        Self {
            email: profile
                .email
                .as_ref()
                .map(|email| email.address.trim().to_lowercase())
                .unwrap_or_default(),
            username: claim("preferred_username").to_lowercase(),
            surname: claim("family_name"),
            forenames: claim("given_name"),
        }
    }
}
