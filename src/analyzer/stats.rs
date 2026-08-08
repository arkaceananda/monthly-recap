use crate::github::Commit;
use chrono::{DateTime, Utc, Datelike};

pub struct MonthlyStats {
    pub total_commits: usize,
}

pub fn filter_current_month(commits: &[Commit]) -> Vec<&Commit> {
    let now = Utc::now();

    commits
        .iter()
        .filter(|c| {
            match DateTime::parse_from_rfc3339(&c.commit.author.date) {
                Ok(date) => {
                    date.year() == now.year() && date.month() == now.month()
                }
                Err(_) => false,
            }
        })
        .collect()
}

pub fn calculate(commits: &[&Commit]) -> MonthlyStats {
    MonthlyStats {
        total_commits: commits.len(),
    }
}