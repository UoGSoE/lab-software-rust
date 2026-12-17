use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sso {
    #[env("SSO_ENABLED", default = true)]
    pub enabled: bool,
    #[env("SSO_AUTOCREATE_NEW_USERS", default = true)]
    pub autocreate_new_users: bool,
    #[env("SSO_ALLOW_STUDENTS", default = true)]
    pub allow_students: bool,
    #[env("SSO_ADMINS_ONLY", default = false)]
    pub admins_only: bool,
}

#[derive(Debug, Clone, Section)]
pub struct Keycloak {
    #[env("KEYCLOAK_BASE_URL", default = "")]
    pub base_url: String,
    #[env("KEYCLOAK_REALM", default = "")]
    pub realm: String,
}
