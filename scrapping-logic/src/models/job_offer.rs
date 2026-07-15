use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct JobOffer {
    pub id: String,
    pub company: String,
    pub title: String,
    pub date: String,
    pub description: String,
    pub tags: Vec<String>,
    pub url: String,
    pub apply_url: String,
    pub salary_max: Option<i64>,
    pub salary_min: Option<i64>,
    pub location: String,
}
