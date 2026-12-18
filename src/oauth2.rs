use crate::error::{ApiError, Error, Result};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::Duration;

pub const DEFAULT_OAUTH_BASE_URL: &str = "https://freesound.org";

const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
const VERIFIER_BYTES: usize = 64;
const VERIFIER_ALPHABET: &[u8] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pkce {
    pub verifier: String,
    pub challenge: String,
}

impl Pkce {
    pub fn generate() -> Result<Self> {
        let mut bytes = [0u8; VERIFIER_BYTES];
        getrandom::fill(&mut bytes).map_err(Error::Random)?;
        let verifier: String = bytes
            .iter()
            .map(|byte| VERIFIER_ALPHABET[*byte as usize % VERIFIER_ALPHABET.len()] as char)
            .collect();
        Ok(Self::new(verifier))
    }

    pub fn new(verifier: impl Into<String>) -> Self {
        let verifier = verifier.into();
        let digest = Sha256::digest(verifier.as_bytes());
        let challenge = URL_SAFE_NO_PAD.encode(digest);
        Self {
            verifier,
            challenge,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenSet {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub token_type: Option<String>,
    pub scope: Option<String>,
    pub expires_in: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct OAuth {
    http: reqwest::Client,
    base_url: String,
    client_id: String,
    client_secret: String,
}

impl OAuth {
    pub fn new(client_id: impl Into<String>, client_secret: impl Into<String>) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(Error::Transport)?;
        Ok(Self {
            http,
            base_url: DEFAULT_OAUTH_BASE_URL.to_string(),
            client_id: client_id.into(),
            client_secret: client_secret.into(),
        })
    }

    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }

    pub fn authorization_url(&self, pkce: &Pkce, logout_first: bool) -> String {
        let path = if logout_first {
            "logout_and_authorize"
        } else {
            "authorize"
        };
        let mut url = reqwest::Url::parse(&format!("{}/apiv2/oauth2/{path}/", self.base_url))
            .expect("valid base url");
        url.query_pairs_mut()
            .append_pair("client_id", &self.client_id)
            .append_pair("response_type", "code")
            .append_pair("code_challenge", &pkce.challenge)
            .append_pair("code_challenge_method", "S256");
        url.to_string()
    }

    pub async fn exchange_code(&self, code: &str, pkce: &Pkce) -> Result<TokenSet> {
        self.token(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("code_verifier", &pkce.verifier),
        ])
        .await
    }

    pub async fn refresh(&self, refresh_token: &str) -> Result<TokenSet> {
        self.token(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ])
        .await
    }

    async fn token(&self, grant: &[(&str, &str)]) -> Result<TokenSet> {
        let mut form: Vec<(&str, &str)> = vec![("client_id", &self.client_id)];
        form.push(("client_secret", &self.client_secret));
        form.extend_from_slice(grant);
        let url = format!("{}/apiv2/oauth2/access_token/", self.base_url);
        let response = self
            .http
            .post(&url)
            .header(reqwest::header::ACCEPT, "application/json")
            .form(&form)
            .send()
            .await?;
        let status = response.status();
        let body = response.bytes().await?.to_vec();
        if !status.is_success() {
            return Err(Error::Api(oauth_error(status, &body)));
        }
        Ok(serde_json::from_slice(&body)?)
    }
}

fn oauth_error(status: StatusCode, body: &[u8]) -> ApiError {
    let code = status.as_u16();
    match serde_json::from_slice::<serde_json::Value>(body) {
        Ok(value) => {
            if let Some(error) = ApiError::parse(code, body) {
                return error;
            }
            let detail = value
                .get("error_description")
                .cloned()
                .or_else(|| value.get("error").cloned())
                .unwrap_or(value);
            ApiError {
                status: code,
                detail,
            }
        }
        Err(_) => ApiError {
            status: code,
            detail: String::from_utf8_lossy(body).into_owned().into(),
        },
    }
}
