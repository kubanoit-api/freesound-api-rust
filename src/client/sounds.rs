use super::list::ListOptions;
use super::{Client, Paged, SimilaritySpace};
use crate::error::Result;
use crate::models::{Analysis, Comment, Page, Sound};

pub struct SoundRequest<'a> {
    client: &'a Client,
    path: String,
    options: ListOptions,
}

impl<'a> SoundRequest<'a> {
    pub(super) fn new(client: &'a Client, id: u64) -> Self {
        Self {
            client,
            path: format!("/sounds/{id}/"),
            options: ListOptions::default(),
        }
    }
}

impl SoundList<'_> {
    pub(super) fn new(client: &Client, path: String) -> SoundList<'_> {
        SoundList {
            client,
            path,
            similarity_space: None,
            options: ListOptions::default(),
        }
    }
}

impl SoundRequest<'_> {
    pub fn fields(mut self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.options = self.options.fields(fields);
        self
    }

    pub async fn send(self) -> Result<Sound> {
        self.client.get(&self.path, &self.options_query()).await
    }

    fn options_query(&self) -> super::Query {
        let mut query = super::Query::new();
        self.options.apply(&mut query);
        query
    }
}

pub struct SoundList<'a> {
    client: &'a Client,
    path: String,
    similarity_space: Option<SimilaritySpace>,
    options: ListOptions,
}

impl SoundList<'_> {
    pub fn similarity_space(mut self, space: SimilaritySpace) -> Self {
        self.similarity_space = Some(space);
        self
    }

    pub fn fields(mut self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.options = self.options.fields(fields);
        self
    }

    pub fn page(mut self, page: u32) -> Self {
        self.options = self.options.page(page);
        self
    }

    pub fn page_size(mut self, page_size: u32) -> Self {
        self.options = self.options.page_size(page_size);
        self
    }

    pub async fn send(self) -> Result<Page<Sound>> {
        self.client.get(&self.path, &self.query()).await
    }

    fn query(&self) -> super::Query {
        let mut query = super::Query::new();
        if let Some(space) = self.similarity_space {
            query.push(("similarity_space", space.as_str().to_string()));
        }
        self.options.apply(&mut query);
        query
    }
}

impl Client {
    pub fn sound(&self, id: u64) -> SoundRequest<'_> {
        SoundRequest::new(self, id)
    }

    pub async fn sound_analysis(&self, id: u64) -> Result<Analysis> {
        self.get(&format!("/sounds/{id}/analysis/"), &[]).await
    }

    pub fn similar_sounds(&self, id: u64) -> SoundList<'_> {
        SoundList::new(self, format!("/sounds/{id}/similar/"))
    }

    pub fn sound_comments(&self, id: u64) -> Paged<'_, Comment> {
        Paged::new(self, format!("/sounds/{id}/comments/"))
    }
}
