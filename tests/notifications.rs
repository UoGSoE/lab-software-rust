mod common;

use app::mail::{SystemClosing, SystemOpen};
use app::models::{AcademicSession, Course, Software, User};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn everyone_is_emailed_on_the_day_requests_open(app: Application) -> laravel::Result<()> {
    this_year().await?;
    common::requests_open_between(0, 14).await?;
    let staff = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let mail = mail::fake();

    app.command("labsoftware:notify-system-open").await.assert_successful();

    mail.assert_queued_times::<SystemOpen>(2);
    mail.assert_queued_where::<SystemOpen>(|queued| queued.has_to(&staff.email));
    mail.assert_queued_where::<SystemOpen>(|queued| queued.has_to(&admin.email));

    Ok(())
}

#[laravel::test]
async fn nobody_is_emailed_on_other_days(app: Application) -> laravel::Result<()> {
    this_year().await?;
    common::requests_open_between(2, 14).await?;
    User::factory().create().await?;
    let mail = mail::fake();

    app.command("labsoftware:notify-system-open").await.assert_successful();

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_opening_email_lists_last_years_courses_and_software(_app: Application) -> laravel::Result<()> {
    let last_year = last_year().await?;
    this_year().await?;
    let user = User::factory().create().await?;
    let engineering = add_course(&last_year, "ENG1001", &[("Matlab", Some("2024a")), ("Paraview", None)]).await?;
    let physics = add_course(&last_year, "PHAS2002", &[("Python", None)]).await?;
    let no_software = add_course(&last_year, "MATH3003", &[]).await?;
    add_course(&last_year, "CHEM4004", &[("Gaussian", None)]).await?;
    for course in [&engineering, &physics, &no_software] {
        course.sign_off(&user).await?;
    }

    let email = mail::render(SystemOpen::for_user(&user).await?)?;
    let html = email.html().unwrap_or_default();

    assert_eq!(email.subject(), "Lab Software System Open");
    assert!(html.contains("ENG1001"));
    assert!(html.contains("Matlab version 2024a"));
    assert!(html.contains("Paraview"));
    assert!(html.contains("PHAS2002"));
    assert!(html.contains("MATH3003"));
    assert!(html.contains("No special software"));
    assert!(!html.contains("CHEM4004"), "only the user's own courses are listed");
    assert!(html.contains("Looks good to me"));
    assert!(html.contains(&format!("/signed-off/{}?", user.id)));
    assert!(html.contains("The Lab Software Team"));

    Ok(())
}

#[laravel::test]
async fn people_whose_courses_need_no_software_still_get_the_short_cut(_app: Application) -> laravel::Result<()> {
    let last_year = last_year().await?;
    this_year().await?;
    let user = User::factory().create().await?;
    add_course(&last_year, "MATH3003", &[]).await?.sign_off(&user).await?;

    let email = mail::render(SystemOpen::for_user(&user).await?)?;
    let html = email.html().unwrap_or_default();

    assert!(html.contains("MATH3003"));
    assert!(html.contains("No special software"));
    assert!(html.contains("Looks good to me"));

    Ok(())
}

#[laravel::test]
async fn the_opening_email_just_asks_new_people_to_log_in(_app: Application) -> laravel::Result<()> {
    last_year().await?;
    this_year().await?;
    let user = User::factory().create().await?;

    let email = mail::render(SystemOpen::for_user(&user).await?)?;
    let html = email.html().unwrap_or_default();

    assert!(!html.contains("Looks good to me"));
    assert!(!html.contains("/signed-off/"));
    assert!(html.contains("Please log into the Lab Software System"));

    Ok(())
}

#[laravel::test]
async fn staff_who_have_not_signed_anything_off_are_reminded_before_requests_close(
    app: Application,
) -> laravel::Result<()> {
    let last_year = last_year().await?;
    let this_year = this_year().await?;
    common::requests_open_between(-7, 7).await?;
    let nothing_yet = User::factory().create().await?;
    let only_last_year = User::factory().create().await?;
    let done = User::factory().create().await?;
    User::factory().admin().create().await?;
    add_course(&last_year, "ENG1001", &[])
        .await?
        .sign_off(&only_last_year)
        .await?;
    add_course(&this_year, "ENG1001", &[]).await?.sign_off(&done).await?;
    let mail = mail::fake();

    app.command("labsoftware:notify-closing-deadline")
        .await
        .assert_successful();

    mail.assert_queued_times::<SystemClosing>(2);
    mail.assert_queued_where::<SystemClosing>(|queued| queued.has_to(&nothing_yet.email));
    mail.assert_queued_where::<SystemClosing>(|queued| queued.has_to(&only_last_year.email));

    Ok(())
}

#[laravel::test]
async fn closing_reminders_only_go_out_reminder_days_before_the_closing_date(app: Application) -> laravel::Result<()> {
    this_year().await?;
    common::requests_open_between(-7, 6).await?;
    User::factory().create().await?;
    let mail = mail::fake();

    app.command("labsoftware:notify-closing-deadline")
        .await
        .assert_successful();

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_closing_email_gives_the_closing_date(_app: Application) -> laravel::Result<()> {
    let closes_on = laravel::time::civil::date(2027, 4, 9);

    let email = mail::render(SystemClosing::new(closes_on))?;
    let html = email.html().unwrap_or_default();

    assert_eq!(email.subject(), "Lab Software System Closing");
    assert!(html.contains("The system is closing on 9 April"));
    assert!(html.contains("Log in to the system"));

    Ok(())
}

#[laravel::test]
async fn the_emailed_link_signs_off_this_years_copies_of_last_years_courses(app: Application) -> laravel::Result<()> {
    let last_year = last_year().await?;
    let this_year = this_year().await?;
    common::open_software_requests().await?;
    let user = User::factory().create().await?;
    add_course(&last_year, "ENG1001", &[("Matlab", None)])
        .await?
        .sign_off(&user)
        .await?;
    add_course(&last_year, "ENG9999", &[("Retired", None)])
        .await?
        .sign_off(&user)
        .await?;
    let this_years_copy = add_course(&this_year, "ENG1001", &[("Matlab", None)]).await?;
    let link = sign_off_link(&user).await?;

    app.get(&link)
        .await
        .assert_inertia()
        .component("SignOffLastYear")
        .equals("done", false)
        .has_count("courses", 2);
    assert!(
        !this_years_copy.is_signed_off_by(&user).await?,
        "opening the link changes nothing"
    );

    app.post(&link).from(&link).await.assert_redirect_back_without_errors();

    assert!(this_years_copy.is_signed_off_by(&user).await?);
    app.get(&link).await.assert_inertia().equals("done", true);

    Ok(())
}

#[laravel::test]
async fn the_emailed_link_is_refused_when_tampered_with(app: Application) -> laravel::Result<()> {
    let last_year = last_year().await?;
    this_year().await?;
    common::open_software_requests().await?;
    let user = User::factory().create().await?;
    let someone_else = User::factory().create().await?;
    add_course(&last_year, "ENG1001", &[("Matlab", None)])
        .await?
        .sign_off(&user)
        .await?;
    let link = sign_off_link(&user).await?.replace(
        &format!("/signed-off/{}?", user.id),
        &format!("/signed-off/{}?", someone_else.id),
    );

    app.get(&link).await.assert_forbidden();
    app.post(&link).await.assert_forbidden();

    Ok(())
}

async fn sign_off_link(user: &User) -> laravel::Result<String> {
    let email = mail::render(SystemOpen::for_user(user).await?)?;
    let html = email.html().unwrap_or_default();
    let start = html.find("/signed-off/").expect("the email has a sign-off link");
    let end = start + html[start..].find('"').expect("the link ends");

    Ok(html[start..end].replace("&amp;", "&"))
}

async fn last_year() -> laravel::Result<AcademicSession> {
    create!(AcademicSession::factory() { name: "2025-2026" }).await
}

async fn this_year() -> laravel::Result<AcademicSession> {
    create!(AcademicSession::factory() { name: "2026-2027", is_default: true }).await
}

async fn add_course(
    session: &AcademicSession,
    code: &str,
    software: &[(&str, Option<&str>)],
) -> laravel::Result<Course> {
    let course = create!(Course::factory() { code, academic_session: session }).await?;

    for &(name, version) in software {
        create!(Software::factory() { name, version, course: &course })
            .recycle(session)
            .await?;
    }

    Ok(course)
}
