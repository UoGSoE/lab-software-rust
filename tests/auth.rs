use app::models::User;
use laravel::auth::social;
use laravel::model::create;
use laravel::testing::prelude::*;

fn local_login() -> Application {
    app::testing::configure().with_env("SSO_ENABLED", "false").create()
}

fn sso_login() -> Application {
    sso_with(&[])
}

fn sso_without_students() -> Application {
    sso_with(&[("SSO_ALLOW_STUDENTS", "false")])
}

fn sso_admins_only() -> Application {
    sso_with(&[("SSO_ADMINS_ONLY", "true")])
}

fn sso_without_autocreate() -> Application {
    sso_with(&[("SSO_AUTOCREATE_NEW_USERS", "false")])
}

fn sso_with(overrides: &[(&str, &str)]) -> Application {
    let mut config = app::testing::configure()
        .with_env("SSO_ENABLED", "true")
        .with_env("KEYCLOAK_CLIENT_ID", "lab-software")
        .with_env("KEYCLOAK_CLIENT_SECRET", "not-a-real-secret");

    for &(name, value) in overrides {
        config = config.with_env(name, value);
    }

    config.create()
}

fn keycloak_user(username: &str, email: &str) -> social::FakeUser {
    social::User::fake(format!("keycloak-{username}"))
        .verified_email(email)
        .raw(json!({
            "preferred_username": username,
            "given_name": "Jenny",
            "family_name": "Smith",
        }))
}

#[laravel::test(app = local_login)]
async fn the_login_page_shows_the_password_form_when_sso_is_off(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .component("auth/Login")
        .equals("ssoEnabled", false);
}

#[laravel::test(app = sso_login)]
async fn the_login_page_offers_sso_when_it_is_on(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .component("auth/Login")
        .equals("ssoEnabled", true);
}

#[laravel::test(app = local_login)]
async fn staff_can_log_in_with_their_username_and_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { username: "jsmith2x", password: "secret" }).await?;

    app.post("/login")
        .form([("username", "JSmith2x"), ("password", "secret")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test(app = local_login)]
async fn a_wrong_password_does_not_log_anyone_in(app: Application) -> laravel::Result<()> {
    create!(User::factory() { username: "jsmith2x", password: "secret" }).await?;

    app.post("/login")
        .form([("username", "jsmith2x"), ("password", "wrong")])
        .await
        .assert_invalid(&["username"])
        .assert_guest();

    Ok(())
}

#[laravel::test(app = sso_login)]
async fn password_logins_are_refused_while_sso_is_on(app: Application) -> laravel::Result<()> {
    create!(User::factory() { username: "jsmith2x", password: "secret" }).await?;

    app.post("/login")
        .form([("username", "jsmith2x"), ("password", "secret")])
        .await
        .assert_forbidden()
        .assert_guest();

    Ok(())
}

#[laravel::test(app = local_login)]
async fn the_sso_button_goes_back_to_the_login_page_when_sso_is_off(app: Application) {
    app.get("/login/sso").await.assert_redirect_to("/login");
}

#[laravel::test(app = sso_login)]
async fn the_sso_button_sends_the_user_to_keycloak(app: Application) {
    let social = social::fake();

    app.get("/login/sso").await.assert_redirect();

    social.assert_redirected("keycloak");
}

#[laravel::test(app = sso_login)]
async fn sso_logs_in_an_existing_user(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { username: "jsmith2x", email: "jenny.smith@example.com" }).await?;
    let _social = social::fake().with("keycloak", keycloak_user("jsmith2x", "Jenny.Smith@example.com"));

    app.get("/auth/callback")
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test(app = sso_login)]
async fn sso_keeps_names_and_email_up_to_date(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        username: "jsmith2x",
        email: "jenny.smith@example.com",
        forenames: "Jenny",
        surname: "Smith",
    })
    .await?;
    let _social = social::fake().with(
        "keycloak",
        social::User::fake("keycloak-jsmith2x")
            .verified_email("jenny.jones@example.com")
            .raw(json!({
                "preferred_username": "jsmith2x",
                "given_name": "Jenny",
                "family_name": "Jones",
            })),
    );

    app.get("/auth/callback").await.assert_redirect_to("/");

    let refreshed = User::find_or_fail(user.id).await?;
    assert_eq!(refreshed.surname, "Jones");
    assert_eq!(refreshed.email, "jenny.jones@example.com");
    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test(app = sso_login)]
async fn sso_adopts_people_added_by_email_before_their_first_login(app: Application) -> laravel::Result<()> {
    let placeholder = create!(User::factory() {
        username: "jenny.smith@example.com",
        email: "jenny.smith@example.com",
        forenames: "JOHN",
        surname: "SMITH",
    })
    .await?;
    let _social = social::fake().with("keycloak", keycloak_user("jsmith2x", "jenny.smith@example.com"));

    app.get("/auth/callback").await.assert_redirect_to("/");

    let adopted = User::find_or_fail(placeholder.id).await?;
    assert_eq!(adopted.username, "jsmith2x");
    assert_eq!(adopted.forenames, "Jenny");
    assert_eq!(adopted.surname, "Smith");
    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test(app = sso_login)]
async fn sso_creates_a_new_user_on_their_first_login(app: Application) {
    let _social = social::fake().with("keycloak", keycloak_user("jsmith2x", "jenny.smith@example.com"));

    app.get("/auth/callback")
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({
            "username": "jsmith2x",
            "email": "jenny.smith@example.com",
            "forenames": "Jenny",
            "surname": "Smith",
            "is_staff": true,
            "is_admin": false,
        }),
    )
    .await;
}

#[laravel::test(app = sso_without_autocreate)]
async fn sso_refuses_unknown_users_when_new_users_are_not_created(app: Application) {
    let _social = social::fake().with("keycloak", keycloak_user("jsmith2x", "jenny.smith@example.com"));

    app.get("/auth/callback").await.assert_forbidden().assert_guest();

    app.assert_database_count("users", 0).await;
}

#[laravel::test(app = sso_without_students)]
async fn sso_refuses_students_when_they_are_not_allowed(app: Application) {
    let _social = social::fake().with("keycloak", keycloak_user("1234567s", "student@example.com"));

    app.get("/auth/callback").await.assert_forbidden().assert_guest();

    app.assert_database_count("users", 0).await;
}

#[laravel::test(app = sso_admins_only)]
async fn sso_refuses_non_admins_when_only_admins_may_log_in(app: Application) -> laravel::Result<()> {
    create!(User::factory() { username: "jsmith2x", email: "jenny.smith@example.com" }).await?;
    let _social = social::fake().with("keycloak", keycloak_user("jsmith2x", "jenny.smith@example.com"));

    app.get("/auth/callback").await.assert_forbidden().assert_guest();

    Ok(())
}

#[laravel::test(app = sso_admins_only)]
async fn sso_lets_admins_in_when_only_admins_may_log_in(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().email("admin@example.com").await?;
    let _social = social::fake().with("keycloak", keycloak_user("admin2x", "admin@example.com"));

    app.get("/auth/callback").await.assert_authenticated_as(&admin);

    Ok(())
}

#[laravel::test(app = sso_login)]
async fn a_user_who_cancels_at_keycloak_goes_back_to_the_login_page(app: Application) {
    let _social = social::fake().denied("keycloak");

    app.get("/auth/callback").await.assert_redirect_to("/login");
}

#[laravel::test(app = sso_login)]
async fn logging_out_shows_the_logged_out_page_and_forces_a_fresh_sso_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/logged-out")
        .assert_session_has("force_reauth", true)
        .assert_guest();

    Ok(())
}
