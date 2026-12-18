mod download;
mod list;
mod packs;
mod search;
mod sounds;
mod usage;
mod users;

use crate::error::{ApiError, Error, Result};
use reqwest::StatusCode;
use reqwest::header::{ACCEPT, AUTHORIZATION};
use serde::de::DeserializeOwned;
use std::time::Duration;
use tokio::time::sleep;

pub use list::Paged;
pub use search::{Search, SimilarTo, SimilaritySpace, Sort};
pub use sounds::{SoundList, SoundRequest};

pub const DEFAULT_BASE_URL: &str = "https://freesound.org/apiv2";

const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
const DEFAULT_THROTTLE_RETRIES: u32 = 2;
const FALLBACK_THROTTLE_WAIT: Duration = Duration::from_secs(2);

pub type Query = Vec<(&'static str, String)>;

#[derive(Clone, Debug)]
enum Auth {
    Token(String),
    Bearer(String),
}

#[derive(Clone, Debug)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
    auth: Auth,
    throttle_retries: u32,
}

impl Client {
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Self::build(DEFAULT_BASE_URL, Auth::Token(api_key.into()))
    }

    pub fn with_access_token(access_token: impl Into<String>) -> Result<Self> {
        Self::build(DEFAULT_BASE_URL, Auth::Bearer(access_token.into()))
    }

    fn build(base_url: &str, auth: Auth) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(Error::Transport)?;
        Ok(Self {
            http,
            base_url: base_url.trim_end_matches('/').to_string(),
            auth,
            throttle_retries: DEFAULT_THROTTLE_RETRIES,
        })
    }

    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }

    pub fn with_throttle_retries(mut self, retries: u32) -> Self {
        self.throttle_retries = retries;
        self
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn search(&self) -> Search<'_> {
        Search::new(self)
    }

    pub async fn get_json(
        &self,
        path: &str,
        query: &[(&'static str, String)],
    ) -> Result<serde_json::Value> {
        self.get(path, query).await
    }

    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&'static str, String)],
    ) -> Result<T> {
        let mut url = self.url(path)?;
        url.query_pairs_mut().append_pair("format", "json");
        for (key, value) in query {
            url.query_pairs_mut().append_pair(key, value);
        }
        self.request(url).await
    }

    pub(crate) async fn get_by_url<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let url = parse_url(url)?;
        if !self.same_origin(&url)? {
            return Err(Error::InvalidUrl(url.to_string()));
        }
        self.request(url).await
    }

    fn same_origin(&self, url: &reqwest::Url) -> Result<bool> {
        Ok(url.origin() == parse_url(&self.base_url)?.origin())
    }

    fn url(&self, path: &str) -> Result<reqwest::Url> {
        parse_url(&format!("{}{}", self.base_url, path))
    }

    fn authorization(&self) -> String {
        match &self.auth {
            Auth::Token(key) => format!("Token {key}"),
            Auth::Bearer(token) => format!("Bearer {token}"),
        }
    }

    pub(crate) async fn send_authorized(&self, url: &str) -> Result<reqwest::Response> {
        let url = parse_url(url)?;
        let mut request = self.http.get(url.clone());
        if self.same_origin(&url)? {
            request = request.header(AUTHORIZATION, self.authorization());
        }
        Ok(request.send().await?)
    }

    async fn request<T: DeserializeOwned>(&self, url: reqwest::Url) -> Result<T> {
        let mut attempt = 0;
        loop {
            let response = self
                .http
                .get(url.clone())
                .header(ACCEPT, "application/json")
                .header(AUTHORIZATION, self.authorization())
                .send()
                .await?;
            let status = response.status();
            let body = response.bytes().await?.to_vec();
            if status != StatusCode::TOO_MANY_REQUESTS || attempt >= self.throttle_retries {
                return decode(status, &body);
            }
            let wait = ApiError::parse(status.as_u16(), &body)
                .and_then(|error| error.retry_after())
                .unwrap_or(FALLBACK_THROTTLE_WAIT * (attempt + 1));
            sleep(wait).await;
            attempt += 1;
        }
    }
}

fn parse_url(url: &str) -> Result<reqwest::Url> {
    reqwest::Url::parse(url).map_err(|_| Error::InvalidUrl(url.to_string()))
}

fn decode<T: DeserializeOwned>(status: StatusCode, body: &[u8]) -> Result<T> {
    if !status.is_success() {
        let error = ApiError::parse(status.as_u16(), body).unwrap_or_else(|| ApiError {
            status: status.as_u16(),
            detail: body_excerpt(body).into(),
        });
        return Err(Error::Api(error));
    }
    Ok(serde_json::from_slice(body)?)
}

const EXCERPT_CHARS: usize = 200;

fn body_excerpt(body: &[u8]) -> String {
    let text = String::from_utf8_lossy(body);
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.starts_with('<') {
        return "non-JSON response".to_string();
    }
    collapsed.chars().take(EXCERPT_CHARS).collect()
}
