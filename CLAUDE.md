@AGENTS.md

# This app

A port of the PHP Laravel lab-software app; see README.md for what it does and how to run it. Load the global `laravel-rust-quirks` skill as well as the bundled skills in `.agents/skills/`.

## House conventions

- **Dates:** "today" means the UK date. Use `Setting::today()`, never `laravel::time::today()` (that's the UTC date). The scheduler only knows UTC.
- **Academic years:** query from the year (`academic_session.courses()`); there are no global scopes. Use `AcademicSession::chosen(&session, &user)` for the year a request is about. Staff only ever see the current year; past years are read-only for everyone, admins included.
- **Who can do what:** anyone logged in may add, change or mark course software for removal while requests are open. College-wide software (no `course_id`) and everything under Settings, Users, Removals and the Activity log are admin only. Routes are grouped that way in `src/routes/web.rs`.
- **Activity log:** admin actions dispatch `SomethingNoteworthyHappened::by(&user, "...")`, written as a sentence a person would read. Everyday staff edits are not logged.
- **Inertia props:** never pass a model to `props!`; map to a row struct with only the fields the page shows.
- **Course codes:** validated by `CourseCode` in `src/validation.rs`, deliberately loose until real data from every school has been seen.
- **Frontend formatting:** `npm run check:fix`. Don't use `npx` without `--no-install`.

## Local development

- MariaDB runs in Docker (`docker compose up -d`). Local password login needs `SSO_ENABLED=false`; logins `admin2x` and `testuser2x`, password `secret` (or `SEED_PASSWORD` if set).
- Nothing is deployed yet, so migrations may be edited in place followed by `laravel migrate:fresh --seeder=test_data`. Stop doing that once there is a production database.
- Work in progress is tracked with `ait` (e.g. the Excel exports epic, `ait list --tree`).
