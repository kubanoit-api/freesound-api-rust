use super::{Client, Query};
use crate::error::Result;
use crate::models::Page;
use serde::de::DeserializeOwned;
use std::marker::PhantomData;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ListOptions {
    fields: Vec<String>,
    page: Option<u32>,
    page_size: Option<u32>,
}

impl ListOptions {
    pub(crate) fn fields(mut self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.fields = fields.into_iter().map(Into::into).collect();
        self
    }

    pub(crate) fn page(mut self, page: u32) -> Self {
        self.page = Some(page);
        self
    }

    pub(crate) fn page_size(mut self, page_size: u32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    pub(super) fn apply(&self, query: &mut Query) {
        if !self.fields.is_empty() {
            query.push(("fields", self.fields.join(",")));
        }
        if let Some(page) = self.page {
            query.push(("page", page.to_string()));
        }
        if let Some(page_size) = self.page_size {
            query.push(("page_size", page_size.to_string()));
        }
    }
}

pub struct Paged<'a, T> {
    client: &'a Client,
    path: String,
    options: ListOptions,
    marker: PhantomData<fn() -> T>,
}

impl<'a, T> Paged<'a, T> {
    pub(super) fn new(client: &'a Client, path: String) -> Self {
        Self {
            client,
            path,
            options: ListOptions::default(),
            marker: PhantomData,
        }
    }
}

impl<T> Paged<'_, T> {
    pub fn page(mut self, page: u32) -> Self {
        self.options = self.options.page(page);
        self
    }

    pub fn page_size(mut self, page_size: u32) -> Self {
        self.options = self.options.page_size(page_size);
        self
    }
}

impl<T: DeserializeOwned + 'static> Paged<'_, T> {
    pub async fn send(self) -> Result<Page<T>> {
        let mut query = Query::new();
        self.options.apply(&mut query);
        self.client.get(&self.path, &query).await
    }
}
