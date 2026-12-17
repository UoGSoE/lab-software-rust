mod common;

use app::events::SomethingNoteworthyHappened;
use app::http::handlers::users;
use app::models::{AcademicSession, Course, User};
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_see_everyone_with_this_years_sign_offs(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { surname: "Admin", forenames: "Test", is_admin: true }).await?;
    let academic = create!(User::factory() { surname: "User", forenames: "Academic" }).await?;
    let current = AcademicSession::factory().current().create().await?;
    let previous = AcademicSession::factory().create().await?;
    let this_year = create!(Course::factory() { code: "ENG1001", academic_session: &current }).await?;
    let last_year = create!(Course::factory() { code: "ENG9999", academic_session: &previous }).await?;
    this_year.sign_off(&academic).await?;
    last_year.sign_off(&academic).await?;

    app.get(route!(users::index)?)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Users/Index")
        .has_count("users.data", 2)
        .equals("users.data.0.isYou", true)
        .equals("users.data.1.name", "Academic User")
        .equals("users.data.1.signedOff", json!(["ENG1001"]));

    Ok(())
}

#[laravel::test]
async fn users_can_be_searched_and_filtered(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { surname: "Admin", is_admin: true }).await?;
    let signed = create!(User::factory() { surname: "Signer", email: "signed-user@example.ac.uk" }).await?;
    create!(User::factory() { surname: "Unsigned" }).await?;
    let current = AcademicSession::factory().current().create().await?;
    create!(Course::factory() { academic_session: &current })
        .await?
        .sign_off(&signed)
        .await?;

    app.get("/users?search=SIGNER")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 1);
    app.get("/users?search=signed-user@")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 1);
    app.get("/users?admins=true")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 1)
        .equals("users.data.0.id", admin.id);
    app.get("/users?not_signed_off=true")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 2);

    Ok(())
}

#[laravel::test]
async fn admins_can_make_and_unmake_other_admins(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let academic = create!(User::factory() { surname: "User", forenames: "Academic" }).await?;
    let events = event::fake();

    app.post(route!(users::toggle_admin, &academic)?)
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(User::find(academic.id).await?.expect("still there").is_admin);

    app.post(route!(users::toggle_admin, &academic)?)
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(!User::find(academic.id).await?.expect("still there").is_admin);

    let messages: Vec<String> = events
        .dispatched::<SomethingNoteworthyHappened>()
        .iter()
        .map(|event| event.message.clone())
        .collect();
    assert_eq!(
        messages,
        ["Made Academic User an admin.", "Removed Academic User's admin rights."]
    );

    Ok(())
}

#[laravel::test]
async fn admins_cannot_take_away_their_own_admin_rights(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post(route!(users::toggle_admin, &admin)?)
        .acting_as(&admin)
        .await
        .assert_forbidden();
    assert!(User::find(admin.id).await?.expect("still there").is_admin);

    Ok(())
}

#[laravel::test]
async fn email_previews_send_nothing_and_have_no_working_sign_off_link(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let academic = User::factory().create().await?;
    let current = create!(AcademicSession::factory() { name: "2027-2028", is_default: true }).await?;
    let previous = create!(AcademicSession::factory() { name: "2026-2027" }).await?;
    create!(Course::factory() { code: "ENG1001", academic_session: &current }).await?;
    create!(Course::factory() { code: "ENG1001", academic_session: &previous })
        .await?
        .sign_off(&academic)
        .await?;
    common::open_software_requests().await?;
    let sent = laravel::mail::fake();

    let page = app
        .get(route!(users::preview_opening_email, &academic)?)
        .acting_as(&admin)
        .await;
    page.assert_ok();
    let html = page.text();
    assert!(html.contains("ENG1001"));
    assert!(html.contains("Looks good to me"));
    assert!(
        !html.contains("/signed-off/"),
        "the preview must not carry a working sign-off link"
    );

    app.get(route!(users::preview_closing_email)?)
        .acting_as(&admin)
        .await
        .assert_ok();
    sent.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn only_admins_can_manage_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.get(route!(users::index)?).acting_as(&user).await.assert_forbidden();
    app.post(route!(users::toggle_admin, &user)?)
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get(route!(users::preview_opening_email, &other)?)
        .acting_as(&user)
        .await
        .assert_forbidden();
    assert!(!User::find(user.id).await?.expect("still there").is_admin);

    Ok(())
}
