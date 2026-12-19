# Lab Software

Staff at each school say which software their courses need on the lab computers each academic year, and sign their courses off. Admins (the IT team) then reconcile the requests and removals before the lab images are built.

This is a port of the PHP Laravel lab-software app to [Laravel for Rust](https://laravel.com/rust/docs), with Inertia, React and Flux for React on the frontend and MariaDB for the database. It started as a learning exercise in December 2026 and covers everything the PHP app did except the Help page, which was template text.

## Features

- **Courses** (the home page): every course in the current academic year with its software. Staff sign off their courses, request software, change entries and mark software for removal while requests are open.
- **College-wide**: software on every lab machine (software with no course). Everyone can see it; only admins change it.
- **Removals** (admin): software marked for removal, grouped by name, showing who marked it and which courses still use it. "Removed from the images" deletes the marked entries; "Kept on the images" deletes the marked course entries but leaves college-wide software in place.
- **Users** (admin): search people, filter to admins or to people who haven't signed anything off, grant or remove admin rights, and preview the opening and closing emails.
- **Activity log** (admin): who did what, for admin actions such as removals decisions, admin changes, new years, the request period and imports.
- **Settings** (admin): the request period and reminder timing, schools, and academic years. Starting a new year copies the courses and software forward (keeping removal marks, dropping sign-offs) and makes it the current year.
- **Excel export** (admin): every software entry in the chosen year, from the courses page.
- **Emails**: on the day requests open, and a reminder before they close to anyone who hasn't signed anything off. The emailed "looks good to me" link opens a confirm page.
- **Login**: Keycloak SSO, or username and password when `SSO_ENABLED=false`.

Staff always see the current year. Admins can look at past years, which are read-only for everyone.

## Requirements

- Rust (stable) and the [Laravel for Rust installer](https://laravel.com/rust/docs/installation)
- Docker, for MariaDB
- Node.js and npm 11.10 or later (for the supply-chain settings in `.npmrc`)
- [cargo-audit](https://crates.io/crates/cargo-audit), to check dependencies

## Setup

```bash
cp .env.example .env
laravel key:generate
docker compose up -d
npm ci
laravel migrate:fresh --seeder=test_data
```

`SSO_ENABLED` defaults to `true`, so for local password logins add `SSO_ENABLED=false` to your `.env`. The `test_data` seeder makes two users, both with the password `secret` (or `SEED_PASSWORD` if set): `admin2x` (an admin) and `testuser2x` (staff), plus fake schools, courses and software in one academic year with requests open.

## Running the app

```bash
npm run dev
```

This runs the server and a queue worker, both rebuilt when Rust files or `.env` change, and Vite. The app is on http://localhost:8000. To reach it from other machines, set `SERVER_HOST=0.0.0.0`.

The opening and closing emails are sent by the scheduler (`laravel schedule:work` locally), which works in UTC; see `src/console/mod.rs`.

## Importing the old spreadsheet

Seeding the system from the spreadsheet the app replaced is a one-off console command:

```bash
laravel labsoftware:import path/to/software.xlsx --as <admin-username> --dry-run
laravel labsoftware:import path/to/software.xlsx --as <admin-username>
```

It reads `.xlsx`, `.xls` and `.ods` into the current academic year. The dry run reports problems row by row (bad course codes, email addresses) without saving anything. People who haven't logged in yet are created from their email address and matched on their first SSO login.

## Tests and checks

```bash
cargo test
cargo clippy --all-targets
cargo audit
npm run types:check
npm run check
```

The tests need the MariaDB container running.

## Environment

The Laravel for Rust defaults are in `.env.example`. This app adds:

- `SSO_ENABLED`, `SSO_AUTOCREATE_NEW_USERS`, `SSO_ALLOW_STUDENTS`, `SSO_ADMINS_ONLY` (see `src/config/sso.rs`)
- `KEYCLOAK_BASE_URL`, `KEYCLOAK_REALM`, `KEYCLOAK_CLIENT_ID`, `KEYCLOAK_CLIENT_SECRET`
- `KEYCLOAK_REDIRECT_URI=/auth/callback`. Without it the framework expects `/auth/keycloak/callback`, which isn't the route this app (or the PHP one) uses.

## Code layout

- `src/routes/web.rs`: every route, grouped by who may use it (guests, signed links, anyone logged in, admins) and by whether requests must be open.
- `src/http/handlers/`: one module per resource. `src/http/middleware/` checks admin rights and whether requests are open. `AcademicSession::chosen` gives the year a request is about (the current one, or the past year an admin is looking at).
- `src/models/`: `AcademicSession`, `School`, `Course`, `Software`, `User`, `Setting` (one row) and `ActivityLog`. Courses belong to an academic year; users don't.
- `src/console/`: the import and the two email commands, and the schedule.
- `src/events/` and `src/listeners/`: `SomethingNoteworthyHappened`, recorded in the activity log.
- `src/exports.rs`: the Excel export. `src/mail.rs` and `resources/views/mail/`: the emails.
- `src/social.rs`: the Keycloak driver for SSO.
- `resources/js/pages/`: one React page per screen; `resources/js/layouts/AppLayout.tsx` is the sidebar layout.
- `tests/`: feature tests, one file per area.
