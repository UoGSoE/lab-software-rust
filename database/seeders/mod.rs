use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::ToSpan;

use crate::config::seeding::Seeding;
use crate::models::{AcademicSession, Course, School, Setting, Software, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let session = AcademicSession::factory().current().create().await?;

    let today = Setting::today()?;
    create!(Setting {
        requests_open_on: today,
        requests_close_on: today.checked_add(14_i32.days())?,
        reminder_days: 0,
    })
    .await?;

    let password = laravel::config().section::<Seeding>().password.clone();

    create!(User::factory() {
        username: "admin2x",
        email: "admin2x@example.com",
        password: password.as_str(),
        is_admin: true,
    })
    .await?;

    create!(User::factory() {
        username: "testuser2x",
        email: "testuser2x@example.com",
        password: password.as_str(),
    })
    .await?;

    let staff = User::factory().count(50).create().await?;

    create!([
        School {
            name: "Engineering",
            course_prefix: "ENG"
        },
        School {
            name: "Physics",
            course_prefix: "PHAS"
        },
        School {
            name: "Maths",
            course_prefix: "MATH"
        },
        School {
            name: "Chemistry",
            course_prefix: "CHEM"
        },
        School {
            name: "Geoscience",
            course_prefix: "GES"
        },
        School {
            name: "Computer Science",
            course_prefix: "COMP"
        },
    ])
    .await?;

    Course::factory()
        .count(200)
        .has(Course::software, Software::factory().count(2))
        .recycle(&session)
        .recycle(&staff)
        .create()
        .await?;

    Ok(())
}
