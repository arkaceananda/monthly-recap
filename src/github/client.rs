use crate::config::Config;
use crate::github::models::Commit;

pub fn fetch(cfg: &Config) -> Vec<Commit> {
    let url = format!("https://api.github.com/repos/{}/{}/commits", cfg.username, cfg.repo);

    let client = reqwest::blocking::Client::new();
    let response = client
        .get(&url)
        .header("User-Agent", "monthly-recap-rust")
        .bearer_auth(&cfg.token)
        .send()
        .expect("request failed");

    response.json::<Vec<Commit>>().unwrap_or_else(|err| panic!("{}", err))
}