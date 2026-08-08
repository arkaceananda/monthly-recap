use crate::analyzer::MonthlyStats;

pub fn generate_svg(stats: &MonthlyStats) -> String {
    format!(
        r##"<svg width="400" height="150" xmlns="http://www.w3.org/2000/svg">
        <rect width="400" height="150" rx="10" fill="#0d1117" stroke="#30363d"/>
        <text x="20" y="40" font-family="monospace" font-size="16" fill="#58a6ff">Monthly Recap</text>
        <text x="20" y="80" font-family="monospace" font-size="14" fill="#c9d1d9">Commits this month: {}</text>
        </svg>"##,
            stats.total_commits
    )
}