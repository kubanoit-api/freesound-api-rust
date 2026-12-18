use super::{Client, Query};
use crate::error::Result;
use crate::models::{Page, Sound};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Score,
    DurationDesc,
    DurationAsc,
    CreatedDesc,
    CreatedAsc,
    DownloadsDesc,
    DownloadsAsc,
    RatingDesc,
    RatingAsc,
}

impl Sort {
    pub fn as_str(self) -> &'static str {
        match self {
            Sort::Score => "score",
            Sort::DurationDesc => "duration_desc",
            Sort::DurationAsc => "duration_asc",
            Sort::CreatedDesc => "created_desc",
            Sort::CreatedAsc => "created_asc",
            Sort::DownloadsDesc => "downloads_desc",
            Sort::DownloadsAsc => "downloads_asc",
            Sort::RatingDesc => "rating_desc",
            Sort::RatingAsc => "rating_asc",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimilaritySpace {
    LaionClap,
    FreesoundClassic,
}

impl SimilaritySpace {
    pub fn as_str(self) -> &'static str {
        match self {
            SimilaritySpace::LaionClap => "laion_clap",
            SimilaritySpace::FreesoundClassic => "freesound_classic",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SimilarTo {
    Sound(u64),
    Vector(Vec<f64>),
}

impl SimilarTo {
    fn to_param(&self) -> String {
        match self {
            SimilarTo::Sound(id) => id.to_string(),
            SimilarTo::Vector(vector) => vector
                .iter()
                .map(f64::to_string)
                .collect::<Vec<_>>()
                .join(","),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Search<'a> {
    client: &'a Client,
    query: Option<String>,
    filter: Option<String>,
    sort: Option<String>,
    similar_to: Option<SimilarTo>,
    similarity_space: Option<SimilaritySpace>,
    group_by_pack: bool,
    options: super::list::ListOptions,
}

impl<'a> Search<'a> {
    pub(super) fn new(client: &'a Client) -> Self {
        Self {
            client,
            query: None,
            filter: None,
            sort: None,
            similar_to: None,
            similarity_space: None,
            group_by_pack: false,
            options: super::list::ListOptions::default(),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }

    pub fn sort(mut self, sort: Sort) -> Self {
        self.sort = Some(sort.as_str().to_string());
        self
    }

    pub fn sort_target(mut self, target: &[(&str, f64)]) -> Self {
        self.sort = Some(
            target
                .iter()
                .map(|(field, value)| format!("{field}:{value}"))
                .collect::<Vec<_>>()
                .join(","),
        );
        self
    }

    pub fn similar_to(mut self, target: SimilarTo) -> Self {
        self.similar_to = Some(target);
        self
    }

    pub fn similarity_space(mut self, space: SimilaritySpace) -> Self {
        self.similarity_space = Some(space);
        self
    }

    pub fn group_by_pack(mut self) -> Self {
        self.group_by_pack = true;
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

    pub fn query_params(&self) -> Query {
        let mut query = Query::new();
        if let Some(query_text) = &self.query {
            query.push(("query", query_text.clone()));
        }
        if let Some(filter) = &self.filter {
            query.push(("filter", filter.clone()));
        }
        if let Some(sort) = &self.sort {
            query.push(("sort", sort.clone()));
        }
        if let Some(similar_to) = &self.similar_to {
            query.push(("similar_to", similar_to.to_param()));
        }
        if let Some(space) = self.similarity_space {
            query.push(("similarity_space", space.as_str().to_string()));
        }
        if self.group_by_pack {
            query.push(("group_by_pack", "1".to_string()));
        }
        self.options.apply(&mut query);
        query
    }

    pub async fn send(self) -> Result<Page<Sound>> {
        self.client.get("/search/", &self.query_params()).await
    }
}
