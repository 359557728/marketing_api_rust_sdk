use crate::api::{API_BASE, get_json, push_opt};
use crate::models::{AdvRes, FilterOperator, PaginationMode};
use anyhow::Result;
use reqwest::Client;
use serde_json;

pub struct AdvGetParams<'a> {
    pub token: &'a str,
    pub account_id: Option<i64>,
    pub agency_id: Option<i64>,
    pub fields: &'a [String],
    pub mode: PaginationMode,
    pub page: Option<i64>,
    pub page_size: i64,
    pub cursor: Option<i64>,
    pub filter_field: Option<&'a str>,
    pub filter_op: Option<FilterOperator>,
    pub filter_values: &'a [String],
    pub verbose: bool,
}

pub async fn advertiser_api(client: &Client, params: AdvGetParams<'_>) -> Result<AdvRes> {
    let mut query = Vec::new();
    push_opt(&mut query, "account_id", params.account_id);
    push_opt(&mut query, "agency_id", params.agency_id);
    query.push(("fields".to_owned(), serde_json::to_string(params.fields)?));
    query.push(("pagination_mode".to_owned(), params.mode.to_string()));
    match params.mode {
        PaginationMode::Cursor => push_opt(&mut query, "cursor", params.cursor),
        PaginationMode::Normal => {
            let page = params
                .page
                .ok_or_else(|| anyhow::anyhow!("page required in normal mode"))?;
            query.push(("page".to_owned(), page.to_string()));
        }
    }
    query.push(("page_size".to_owned(), params.page_size.to_string()));
    if let Some(f) = params.filter_field {
        let filtering = serde_json::json!([
            {
                "field": f,
                "operator": params.filter_op.map(|op| op.to_string()).unwrap_or_default(),
                "values": params.filter_values
            }
        ]);
        query.push(("filtering".to_owned(), filtering.to_string()));
    }
    let url = format!("{API_BASE}/advertiser/get");
    get_json(client, &url, params.token, query, params.verbose).await
}
