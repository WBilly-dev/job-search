use crate::models::job_offer::JobOffer;

#[derive(Debug)]
pub struct Profile {
    pub keywords: Vec<String>,
    pub remote_only: bool,
}

pub fn filter_offers(offers: Vec<JobOffer>, profile: &Profile) -> Vec<JobOffer> {
    offers
        .into_iter()
        .filter(|offer| {
            let matches_keyword = profile.keywords.iter().any(|kw| {
                offer.title.to_lowercase().contains(&kw.to_lowercase())
            });

            let matches_remote = if profile.remote_only {
                offer.location.to_lowercase().contains("remote")
            } else {
                true
            };

            matches_keyword && matches_remote
        })
        .collect()
}
