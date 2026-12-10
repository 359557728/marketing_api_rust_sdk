use anyhow::Result;
use reqwest::Client;
use std::fs::File;
use std::io::Write;

use crate::api::{FileGetParams, file_get as file_api};

pub struct GetFileParams<'a> {
    pub token: &'a str,
    pub account_id: i64,
    pub task_id: i64,
    pub file_id: i64,
}

pub async fn file_get(client: &Client, params: GetFileParams<'_>) -> Result<Vec<u8>> {
    file_api(
        client,
        FileGetParams {
            token: params.token,
            account_id: params.account_id,
            task_id: params.task_id,
            file_id: params.file_id,
            verbose: false,
        },
    )
    .await
}

pub async fn run(client: &Client, args: crate::FilesArgs) -> Result<()> {
    let data = file_get(
        client,
        GetFileParams {
            token: &args.auth.token,
            account_id: args.account_id,
            task_id: args.task_id,
            file_id: args.file_id,
        },
    )
    .await?;

    match args.output {
        Some(path) => {
            let mut f = File::create(path)?;
            f.write_all(&data)?;
        }
        None => {
            std::io::stdout().write_all(&data)?;
        }
    }

    Ok(())
}
