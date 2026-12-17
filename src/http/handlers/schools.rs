use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::success_toast;
use crate::models::School;

#[laravel::input(fills = School)]
#[validate(authenticated)]
pub struct NewSchool {
    #[validate(required, max_length(255), unique(School::name))]
    pub name: String,
    #[transform(uppercase)]
    #[validate(
        required,
        max_length(20),
        regex(r"\A[A-Z]+\z").message("Course prefixes are letters only, like ENG or MATH."),
        unique(School::course_prefix)
    )]
    pub course_prefix: String,
}

/// The same as `NewSchool`, except a school may keep its own name and prefix.
#[laravel::input(fills = School)]
#[validate(authenticated)]
pub struct EditSchool {
    #[validate(required, max_length(255), unique(School::name, ignore = route("school")))]
    pub name: String,
    #[transform(uppercase)]
    #[validate(
        required,
        max_length(20),
        regex(r"\A[A-Z]+\z").message("Course prefixes are letters only, like ENG or MATH."),
        unique(School::course_prefix, ignore = route("school"))
    )]
    pub course_prefix: String,
}

pub async fn store(Valid(input): Valid<NewSchool>) -> laravel::Result<Redirect> {
    let school = create!(School { ..input }).await?;

    success_toast(format!("{} added!", school.name))?;

    Ok(Redirect::back())
}

pub async fn update(mut school: School, Valid(input): Valid<EditSchool>) -> laravel::Result<Redirect> {
    update!(school { ..input }).await?;

    success_toast(format!("{} updated!", school.name))?;

    Ok(Redirect::back())
}

pub async fn destroy(school: School) -> laravel::Result<Redirect> {
    let name = school.name.clone();
    school.delete().await?;

    success_toast(format!("{name} removed."))?;

    Ok(Redirect::back())
}
