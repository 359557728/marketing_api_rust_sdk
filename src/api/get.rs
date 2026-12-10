use crate::api::{API_BASE, get_json, push_opt};
use crate::models::{FilterOperator, TaskGetRes};
use anyhow::Result;
use reqwest::Client;
use serde_json;

pub struct TaskGetParams<'a> {
    pub token: &'a str,
    pub account_id: i64,
    pub task_ids: Vec<i64>,
    pub filter_field: Option<&'a str>,
    pub filter_op: Option<FilterOperator>,
    pub filter_values: &'a [String],
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub verbose: bool,
}

pub async fn task_get(client: &Client, params: TaskGetParams<'_>) -> Result<TaskGetRes> {
    let mut query = Vec::new();
    query.push(("account_id".to_owned(), params.account_id.to_string()));
    let filtering = serde_json::json!([{
        "field": params.filter_field.unwrap_or("task_id"),
        "operator": params.filter_op.map(|op| op.to_string()).unwrap_or_else(|| "IN".to_owned()),
        "values": if params.filter_field.is_some() {
            params.filter_values.to_vec()
        } else {
            params.task_ids.iter().map(|t| t.to_string()).collect::<Vec<_>>()
        }
    }]);
    query.push(("filtering".to_owned(), filtering.to_string()));
    push_opt(&mut query, "page", params.page);
    push_opt(&mut query, "page_size", params.page_size);
    let url = format!("{API_BASE}/async_reports/get");
    get_json(client, &url, params.token, query, params.verbose).await
}
