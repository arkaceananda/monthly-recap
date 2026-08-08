use crate::github::fetch;

mod github;
mod analyzer;
mod output;
mod config;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = config::load()?;

    println!("DEBUG username: '{}'", cfg.username);
    println!("DEBUG repo: '{}'", cfg.repo);

    let commits = fetch(&cfg);

    for c in &commits {
        println!("{} - {}", c.commit.author.date, c.commit.message);
    }
    
    Ok(())
}
