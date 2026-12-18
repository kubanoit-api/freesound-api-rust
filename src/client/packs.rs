use super::{Client, SoundList};
use crate::error::Result;
use crate::models::Pack;

impl Client {
    pub async fn pack(&self, id: u64) -> Result<Pack> {
        self.get(&format!("/packs/{id}/"), &[]).await
    }

    pub fn pack_sounds(&self, id: u64) -> SoundList<'_> {
        SoundList::new(self, format!("/packs/{id}/sounds/"))
    }
}
