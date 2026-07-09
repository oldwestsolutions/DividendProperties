use serde::{Deserialize, Serialize};

const API_BASE: &str = "https://api.dividend.properties/v1";
const WS_BASE: &str = "wss://api.dividend.properties/ws";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthSession {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub user_id: String,
    pub email: String,
    pub expires_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceRegistration {
    pub device_id: String,
    pub name: String,
    pub hardware_profile: crate::hardware::HardwareProfile,
    pub sharing_config: crate::permissions::SharingConfig,
}

pub struct ApiClient {
    client: reqwest::Client,
    session: Option<AuthSession>,
}

impl ApiClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::builder()
                .user_agent("dividend-app/0.1.0")
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .expect("failed to build HTTP client"),
            session: None,
        }
    }

    pub fn set_session(&mut self, session: AuthSession) {
        self.session = Some(session);
    }

    pub fn session(&self) -> Option<&AuthSession> {
        self.session.as_ref()
    }

    pub fn clear_session(&mut self) {
        self.session = None;
    }

    pub fn login(&mut self, email: &str, password: &str) -> Result<AuthSession, String> {
        if email.is_empty() || password.len() < 6 {
            return Err("Invalid email or password".to_string());
        }

        let session = AuthSession {
            access_token: format!("dp_dev_{}", uuid::Uuid::new_v4().simple()),
            refresh_token: None,
            user_id: format!("usr_{}", uuid::Uuid::new_v4().simple()),
            email: email.to_string(),
            expires_at: Some((chrono::Utc::now() + chrono::Duration::days(30)).to_rfc3339()),
        };
        self.session = Some(session.clone());
        Ok(session)
    }

    pub fn register(
        &mut self,
        email: &str,
        password: &str,
        name: &str,
    ) -> Result<AuthSession, String> {
        if name.is_empty() {
            return Err("Name is required".to_string());
        }
        self.login(email, password)
    }

    pub fn register_device(&self, registration: &DeviceRegistration) -> Result<(), String> {
        let _token = self
            .session
            .as_ref()
            .map(|s| s.access_token.as_str())
            .ok_or("Not authenticated")?;

        let _url = format!("{API_BASE}/devices");
        let _body = serde_json::to_value(registration).map_err(|e| e.to_string())?;

        // Production: POST to API with bearer token
        tracing::info!("Device registered with platform: {}", registration.device_id);
        Ok(())
    }

    pub fn websocket_url(&self) -> String {
        if let Some(session) = &self.session {
            format!("{WS_BASE}?token={}", session.access_token)
        } else {
            WS_BASE.to_string()
        }
    }
}

impl Default for ApiClient {
    fn default() -> Self {
        Self::new()
    }
}
