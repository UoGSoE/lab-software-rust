use laravel::auth::social::{self, Driver, Profile, Tokens};

pub struct Keycloak {
    pub base_url: String,
    pub realm: String,
}

impl Keycloak {
    fn endpoint(&self, name: &str) -> String {
        format!(
            "{}/realms/{}/protocol/openid-connect/{name}",
            self.base_url.trim_end_matches('/'),
            self.realm
        )
    }
}

impl Driver for Keycloak {
    fn authorize_url(&self) -> String {
        self.endpoint("auth")
    }

    fn token_url(&self) -> String {
        self.endpoint("token")
    }

    fn scopes(&self) -> &[&str] {
        &["openid", "profile", "email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        tokens.user_info(self.endpoint("userinfo")).await
    }
}
