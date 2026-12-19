use app::seeders;
use laravel::testing::prelude::*;

fn local_login() -> Application {
    app::testing::configure().with_env("SSO_ENABLED", "false").create()
}

fn local_login_with_seed_password() -> Application {
    app::testing::configure()
        .with_env("SSO_ENABLED", "false")
        .with_env("SEED_PASSWORD", "a-longer-demo-password")
        .create()
}

#[laravel::test(app = local_login)]
async fn the_seeded_logins_use_secret_by_default(app: Application) -> laravel::Result<()> {
    app.seed(seeders::test_data).await;

    app.post("/login")
        .form([("username", "admin2x"), ("password", "secret")])
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test(app = local_login_with_seed_password)]
async fn the_seeded_logins_use_seed_password_when_it_is_set(app: Application) -> laravel::Result<()> {
    app.seed(seeders::test_data).await;

    app.post("/login")
        .form([("username", "testuser2x"), ("password", "secret")])
        .await
        .assert_guest();
    app.post("/login")
        .form([("username", "testuser2x"), ("password", "a-longer-demo-password")])
        .await
        .assert_redirect_to("/");

    Ok(())
}
