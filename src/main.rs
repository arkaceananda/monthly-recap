use crate::github::fetch;
use std::time::Instant;

mod github;
mod analyzer;
mod output;
mod config;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    let cfg = config::load()?;

    println!("DEBUG username: '{}'", cfg.username);
    println!("DEBUG repo: '{}'", cfg.repo);

    let commits = fetch(&cfg);

    let this_month = analyzer::filter_current_month(&commits);
    let stats = analyzer::calculate(&this_month);

    for c in &commits {
        println!("{} - {}", c.commit.author.date, c.commit.message);
        println!("Total commits: {}", stats.total_commits);
    }

    let elapsed = start.elapsed();
    println!("Total elapsed time: {:.?}", elapsed);
    
    Ok(())
}
