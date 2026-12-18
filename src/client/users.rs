use super::{Client, Paged, SoundList};
use crate::error::Result;
use crate::models::{Pack, User};

impl Client {
    pub async fn user(&self, username: &str) -> Result<User> {
        self.get(&format!("/users/{username}/"), &[]).await
    }

    pub fn user_sounds(&self, username: &str) -> SoundList<'_> {
        SoundList::new(self, format!("/users/{username}/sounds/"))
    }

    pub fn user_packs(&self, username: &str) -> Paged<'_, Pack> {
        Paged::new(self, format!("/users/{username}/packs/"))
    }

    pub async fn me(&self) -> Result<User> {
        self.get("/me/", &[]).await
    }
}
