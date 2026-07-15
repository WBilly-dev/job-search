use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct RemoteOkJob {
    // pub slug: Option<String>,
    pub id: Option<String>,
    pub company: Option<String>,
    pub position: Option<String>,
    pub date: Option<String>,
    pub description: Option<String>,
    pub tags: Option<Vec<String>>,
    pub url: Option<String>,
    pub apply_url: Option<String>,
    pub salary_max: Option<i64>,
    pub salary_min: Option<i64>,
}
