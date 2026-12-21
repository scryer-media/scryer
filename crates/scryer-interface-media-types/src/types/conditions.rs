//! Condition inputs shared by the catalog, discovery, Wanted, calendar and
//! history filters.

use async_graphql::{Enum, InputObject};

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// How several conditions of one group combine.
pub enum TitleCatalogMatchValue {
    /// Every condition must pass.
    All,
    /// One passing condition is enough.
    Any,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// A numeric comparison. Bounds are inclusive.
pub enum TitleCatalogNumberOperatorValue {
    /// The value is at least `value`.
    AtLeast,
    /// The value is at most `value`.
    AtMost,
    /// The value equals `value`.
    Exactly,
    /// The value lies between `value` and `maximum`.
    Between,
}

#[derive(InputObject, Clone)]
/// One rating source compared on its own scale.
pub struct TitleCatalogRatingConditionInput {
    /// Rating source, such as `imdb`, `tomatoes`, `audience`, `metacritic`, `mcuser`, `letterboxd`, `tmdb`, `tvdb`, `trakt`, `mal`, `anilist`, `anidb` or `mdblist`.
    pub source: String,
    /// How the rating compares with `value`. `EXACTLY` is not accepted for ratings.
    pub operator: TitleCatalogNumberOperatorValue,
    /// The bound on the source's own scale, such as 7.5 on IMDb's 10 or 90 on Rotten Tomatoes' 100.
    pub value: f64,
    /// Upper bound for `BETWEEN`, on the same scale.
    pub maximum: Option<f64>,
    /// Least number of votes the rating must carry; null imposes none.
    pub minimum_votes: Option<i64>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// How a text condition compares. Matching ignores case.
pub enum TitleCatalogTextOperatorValue {
    /// The text contains the value.
    Contains,
    /// The text does not contain the value.
    DoesNotContain,
    /// The text starts with the value.
    StartsWith,
    /// The text does not start with the value.
    DoesNotStartWith,
    /// The text ends with the value.
    EndsWith,
    /// The text does not end with the value.
    DoesNotEndWith,
    /// The text equals the value.
    Is,
    /// The text does not equal the value.
    IsNot,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// How a date condition picks days. Relative operators count whole days from today.
pub enum TitleCatalogDateOperatorValue {
    /// From today through `days` days from now.
    InNext,
    /// From `days` days ago through today.
    InLast,
    /// No date from today through `days` days from now.
    NotInNext,
    /// No date from `days` days ago through today.
    NotInLast,
    /// Before `date`.
    Before,
    /// After `date`.
    After,
    /// From `date` through `endDate`.
    Between,
}
