use serde::de::Error;

pub struct Config {
    pub username: String,
    pub repo: String,
    pub token: String
}

pub fn load() -> Result<Config, Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let full_repo = std::env::var("GITHUB_REPOSITORY")?;

    let parts: Vec<&str> = full_repo.split("/").collect();
    let username = parts.get(0).unwrap_or(&"").to_string();
    let repo = parts.get(1).unwrap_or(&"").to_string();

    let token = std::env::var("GITHUB_TOKEN")
        .or(Err("GITHUB_TOKEN environment variable must be set"))?;

    Ok(Config { username, repo, token})
}