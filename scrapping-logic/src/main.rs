mod filters;
mod models;
mod services;
mod sources;
// use filters::{Profile, filter_offers};
use sources::fetch_all_sources;
use std::io::{self, Read};

#[tokio::main]
async fn main() {
    // let profile = Profile {
    //     keywords: vec!["rust".into(), "frontend".into()],
    //     remote_only: true,
    // };

    let offers = fetch_all_sources().await;
    // let filtered = filter_offers(offers, &profile);

    println!("Ofertas encontradas: {}", offers.len());
    // for job in filtered {
    //     println!("{} - {} ({})", job.title, job.company, job.location);
    // }
    wait_for_exit();
}

fn wait_for_exit() {
    println!("Presiona ENTER para salir...");
    let _ = io::stdin().read(&mut [0u8]).unwrap();
}
