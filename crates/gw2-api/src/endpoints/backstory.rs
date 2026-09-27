//! `/v2/backstory/*` endpoints — character creation biography questions and answers.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::common::Profession;
use crate::endpoints::races::RaceId;

/// Handle for `/v2/backstory/*`. Access via `client.backstory()`.
#[gw2_endpoint(path = "backstory", namespace)]
pub struct Backstory;

/// A biography question.
#[gw2_endpoint(path = "backstory/questions", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackstoryQuestion {
    pub id: BackstoryQuestionId,
    pub title: String,
    pub description: String,
    pub answers: Vec<BackstoryAnswerId>,
    pub order: u32,
    /// Only asked of these races; empty for all.
    #[serde(default)]
    pub races: Vec<RaceId>,
    /// Only asked of these professions; empty for all.
    #[serde(default)]
    pub professions: Vec<Profession>,
}

/// A biography answer.
#[gw2_endpoint(path = "backstory/answers", id_type = String, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackstoryAnswer {
    /// E.g. `"7-54"`.
    pub id: BackstoryAnswerId,
    pub title: String,
    pub description: String,
    /// The line shown in the character's journal.
    pub journal: String,
    pub question: BackstoryQuestionId,
    #[serde(default)]
    pub races: Vec<RaceId>,
    #[serde(default)]
    pub professions: Vec<Profession>,
}
