use crate::models::job_offer::JobOffer;
use crate::sources::remoteok::RemoteOkJob;
use reqwest;

pub async fn fetch_remoteok() -> Vec<JobOffer> {
    let url = "https://remoteok.com/api";

    let response = reqwest::get(url)
        .await
        .expect("Error al hacer request a RemoteOK");

    // Leer JSON dinámico para debug
    let json_value: serde_json::Value = response
        .json()
        .await
        .expect("Error al parsear JSON de RemoteOK");

    // Convertir JSON dinámico a tu struct RemoteOkJob
    let jobs: Vec<RemoteOkJob> =
        serde_json::from_value(json_value).expect("Error convirtiendo JSON a RemoteOkJob");

    // Imprimir structs parseados
    println!("PARSED JOBS:\n{:#?}", jobs);

    jobs.into_iter()
        .filter_map(|job| {
            Some(JobOffer {
                id: job.id.unwrap_or_default(),
                company: job.company.unwrap_or_default(),
                title: job.position.unwrap_or_default(),
                date: job.date.unwrap_or_default(),
                description: job.description.unwrap_or_default(),
                tags: job.tags.unwrap_or_default(),
                url: job.url.unwrap_or_default(),
                apply_url: job.apply_url.unwrap_or_default(),
                salary_max: job.salary_max,
                salary_min: job.salary_min,
                location: "Remote".into(),
            })
        })
        .collect()
}
