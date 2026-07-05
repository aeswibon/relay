use std::env;

#[derive(Clone, Debug)]
pub struct DevAuth {
    token: String,
}

impl DevAuth {
    pub fn from_env() -> Self {
        let token = env::var("RELAY_DEV_TOKEN").unwrap_or_else(|_| {
            tracing::warn!("RELAY_DEV_TOKEN not set; using default dev token (localhost only)");
            "relay-dev".to_string()
        });
        Self { token }
    }

    pub fn verify(&self, provided: Option<&str>) -> bool {
        matches!(provided, Some(value) if value == self.token)
    }
}
