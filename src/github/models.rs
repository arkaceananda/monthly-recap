use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Commit {
    pub sha: String,
    pub commit: CommitDetail,
}

#[derive(Deserialize, Debug)]
pub struct CommitDetail {
    pub message: String,
    pub author: Author,
}

#[derive(Deserialize, Debug)]
pub struct Author {
    pub name: String,
    pub date: String,
}