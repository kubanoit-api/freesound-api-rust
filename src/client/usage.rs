use super::Client;
use crate::error::Result;
use crate::models::Usage;

impl Client {
    pub async fn usage(&self) -> Result<Usage> {
        self.get("/usage/", &[]).await
    }
}
