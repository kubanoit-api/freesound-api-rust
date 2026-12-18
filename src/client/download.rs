use super::Client;
use crate::error::Result;
use tokio::io::{AsyncWrite, AsyncWriteExt};

impl Client {
    pub async fn download(&self, url: &str) -> Result<Vec<u8>> {
        let mut buffer = Vec::new();
        self.download_to(url, &mut buffer).await?;
        Ok(buffer)
    }

    pub async fn download_to<W>(&self, url: &str, writer: W) -> Result<u64>
    where
        W: AsyncWrite + Unpin,
    {
        let mut writer = writer;
        let mut response = self.send_authorized(url).await?;
        let status = response.status();
        if !status.is_success() {
            let body = response.bytes().await?.to_vec();
            return super::decode(status, &body);
        }
        let mut written = 0u64;
        while let Some(chunk) = response.chunk().await? {
            writer.write_all(&chunk).await?;
            written += chunk.len() as u64;
        }
        Ok(written)
    }
}
