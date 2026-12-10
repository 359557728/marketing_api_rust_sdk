use crate::api::{API_BASE, post_json};
use crate::models::{TaskAddRes, TaskReq};
use anyhow::Result;
use reqwest::Client;

pub async fn task_add(
    client: &Client,
    token: &str,
    request: &TaskReq,
    verbose: bool,
) -> Result<i64> {
    let url = format!("{API_BASE}/async_reports/add");
    let res: TaskAddRes = post_json(client, &url, token, Vec::new(), request, verbose).await?;
    Ok(res.task_id)
}
