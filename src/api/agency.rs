use crate::api::{API_BASE, get_json, push_opt};
use crate::models::AgencyRes;
use anyhow::Result;
use reqwest::Client;
use serde_json;

pub struct AgencyGetParams<'a> {
    pub token: &'a str,
    pub account_id: Option<i64>,
    pub fields: &'a [String],
    pub page: i64,
    pub page_size: i64,
    pub verbose: bool,
}

pub async fn fetch_agencies(client: &Client, params: AgencyGetParams<'_>) -> Result<AgencyRes> {
    let mut query = Vec::new();
    push_opt(&mut query, "account_id", params.account_id);
    query.push(("fields".to_owned(), serde_json::to_string(params.fields)?));
    query.push(("page".to_owned(), params.page.to_string()));
    query.push(("page_size".to_owned(), params.page_size.to_string()));
    let url = format!("{API_BASE}/agency/get");
    get_json(client, &url, params.token, query, params.verbose).await
}
