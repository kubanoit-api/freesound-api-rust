use crate::client::Client;
use crate::error::Result;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Page<T> {
    pub count: u64,
    pub next: Option<String>,
    pub previous: Option<String>,
    pub results: Vec<T>,
}

impl<T> Page<T> {
    pub fn is_last(&self) -> bool {
        self.next.is_none()
    }
}

impl<T: DeserializeOwned + 'static> Page<T> {
    pub async fn next_page(&self, client: &Client) -> Result<Option<Page<T>>> {
        match &self.next {
            Some(next) => Ok(Some(client.get_by_url(next).await?)),
            None => Ok(None),
        }
    }
}
