use clap::Parser;

pub struct Config {
    pub username: String,
    pub repo: String,
    pub token: String,
    pub output: String,
}

pub fn load() -> Result<Config, Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let args = Args::parse();

    let (username, repo) = if let (Some(u), Some(r)) = (&args.username, &args.repo) {
        (u.clone(), r.clone())
    } else {
        let full_repo = std::env::var("GITHUB_REPOSITORY")?;
        let parts: Vec<&str> = full_repo.split('/').collect();
        (
            parts.get(0).unwrap_or(&"").to_string(),
            parts.get(1).unwrap_or(&"").to_string(),
        )
    };

    let token = std::env::var("GITHUB_TOKEN")
        .or(Err("GITHUB_TOKEN environment variable must be set"))?;

    Ok(Config { username, repo, token, output: args.output })
}

#[derive(Parser, Debug)]
#[command(name = "monthly-recap")]
#[command(about = "Generate a monthly Github activity recap svg")]
pub struct Args {
    // GitHub Username
    #[arg(short, long)]
    pub username: Option<String>,

    // GitHub repository's name
    #[arg(short, long)]
    pub repo: Option<String>,

    // Output file path
    #[arg(short, long, default_value = "recap.svg")]
    pub output: String
}