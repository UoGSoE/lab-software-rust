use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;

use crate::http::handlers::{
    academic_sessions, activity, college_wide, course_sign_offs, courses, exports, last_years_sign_offs, login, logout,
    removals, schools, settings, software, software_removals, sso, users,
};
use crate::http::middleware::{ensure_admin, ensure_requests_open};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", login::show);
        route.post("/login", login::store);
        route.get("/login/sso", sso::redirect);
        route.get("/auth/callback", sso::callback);
    });

    route.middleware(ValidateSignature).group(|route| {
        route.get("/signed-off/{user}", last_years_sign_offs::show);
        route.post("/signed-off/{user}", last_years_sign_offs::store);
    });

    route.post("/logout", logout::store);
    route.get("/logged-out", logout::show);

    route.middleware(Authenticate).group(|route| {
        route.get("/", courses::index);
        route.get("/college-wide", college_wide::index);

        route.middleware(ensure_requests_open).group(|route| {
            route.post("/courses/{course}/sign-off", course_sign_offs::store);
            route.post("/software", software::store);
            route.put("/software/{software}", software::update);
            route.post("/software/{software}/removal", software_removals::store);
            route.delete("/software/{software}/removal", software_removals::destroy);
        });

        route.middleware(ensure_admin).group(|route| {
            route.get("/settings", settings::show);
            route.get("/activity", activity::index);
            route.get("/removals", removals::index);
            route.get("/users", users::index);
            route.post("/users/{user}/admin", users::toggle_admin);
            route.get("/users/{user}/emails/opening", users::preview_opening_email);
            route.get("/emails/closing", users::preview_closing_email);
            route.middleware(ensure_requests_open).group(|route| {
                route.post("/college-wide", college_wide::store);
                route.put("/college-wide/{software}", college_wide::update);
                route.post("/removals/removed", removals::removed);
                route.post("/removals/kept", removals::kept);
            });
            route.get("/exports/software", exports::software);
            route.put("/settings/request-period", settings::update_request_period);
            route.post("/schools", schools::store);
            route.put("/schools/{school}", schools::update);
            route.delete("/schools/{school}", schools::destroy);
            route.post("/academic-sessions", academic_sessions::store);
            route.post(
                "/academic-sessions/{academic_session}/switch",
                academic_sessions::switch,
            );
        });
    });

    route.fallback(async || laravel::abort(404));
}
