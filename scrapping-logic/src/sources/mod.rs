pub mod remoteok;
pub mod telegram;

use crate::models::job_offer::JobOffer; 
use crate::services::fetch_remoteok_jobs::fetch_remoteok;   

pub async fn fetch_all_sources() -> Vec<JobOffer> {
    let mut all = Vec::new();

    let remoteok = fetch_remoteok().await;
    // let telegram = telegram::fetch_telegram().await;


    all.extend(remoteok);
    all
}
