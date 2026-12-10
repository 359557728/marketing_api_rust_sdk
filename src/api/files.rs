use crate::api::FILE_API_BASE;
use crate::api::get_bytes;
use anyhow::Result;
use reqwest::Client;

pub struct FileGetParams<'a> {
    pub token: &'a str,
    pub account_id: i64,
    pub task_id: i64,
    pub file_id: i64,
    pub verbose: bool,
}

pub async fn file_get(client: &Client, params: FileGetParams<'_>) -> Result<Vec<u8>> {
    let mut query = Vec::new();
    query.push(("account_id".to_owned(), params.account_id.to_string()));
    query.push(("task_id".to_owned(), params.task_id.to_string()));
    query.push(("file_id".to_owned(), params.file_id.to_string()));
    let url = format!("{FILE_API_BASE}/async_report_files/get");
    get_bytes(client, &url, params.token, query, params.verbose).await
}
