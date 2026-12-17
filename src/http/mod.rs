pub mod handlers;
pub mod middleware;

use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{AcademicSession, User};

/// Shows a green Flux toast on the next page.
pub fn success_toast(text: impl Into<String>) -> laravel::Result<()> {
    inertia::flash("flux:toast", json!({ "text": text.into(), "variant": "success" }))?;

    Ok(())
}

/// The academic session the visitor is looking at, or a 404 when the record belongs to another one.
pub async fn chosen_session_owning(
    session: &Session,
    user: &User,
    academic_session_id: u64,
) -> laravel::Result<AcademicSession> {
    let academic_session = AcademicSession::chosen(session, user).await?;
    laravel::abort_unless(academic_session.id == academic_session_id, 404)?;

    Ok(academic_session)
}
