use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Seeding {
    /// The password for the seeded admin2x and testuser2x logins.
    #[env("SEED_PASSWORD", default = "secret")]
    pub password: String,
}
