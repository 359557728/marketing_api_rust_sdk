pub mod add;
pub mod advertiser;
pub mod files;
pub mod get;

use anyhow::Result;
use reqwest::Client;

pub async fn run_add(client: &Client, args: crate::AddArgs) -> Result<()> {
    add::run(client, args).await
}

pub async fn run_advertiser(client: &Client, args: crate::AdvArgs) -> Result<()> {
    advertiser::run(client, args).await
}

pub async fn run_get(client: &Client, args: crate::GetArgs) -> Result<()> {
    get::run(client, args).await
}

pub async fn run_files(client: &Client, args: crate::FilesArgs) -> Result<()> {
    files::run(client, args).await
}
