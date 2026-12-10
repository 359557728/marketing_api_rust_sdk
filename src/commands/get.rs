use anyhow::Result;
use reqwest::Client;

use crate::api::{TaskGetParams, task_get as task_api};
use crate::csv::write_output;
use crate::models::FilterOperator;

pub struct GetTaskParams<'a> {
    pub token: &'a str,
    pub account_id: i64,
    pub task_ids: Vec<i64>,
    pub filter_field: Option<&'a str>,
    pub filter_op: Option<FilterOperator>,
    pub filter_values: &'a [String],
    pub page: i64,
    pub page_size: i64,
}

pub async fn task_get(client: &Client, params: GetTaskParams<'_>) -> Result<Vec<Vec<String>>> {
    let res = task_api(
        client,
        TaskGetParams {
            token: params.token,
            account_id: params.account_id,
            task_ids: params.task_ids,
            filter_field: params.filter_field,
            filter_op: params.filter_op,
            filter_values: params.filter_values,
            page: Some(params.page),
            page_size: Some(params.page_size),
            verbose: false,
        },
    )
    .await?;

    Ok(res
        .list
        .iter()
        .flat_map(|item| {
            let task_id = item.get("task_id").and_then(|v| v.as_i64()).unwrap_or(0);
            let status = item
                .get("status")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let file_ids: Vec<Option<i64>> = item
                .get("result")
                .and_then(|r| r.get("data"))
                .and_then(|d| d.get("file_info_list"))
                .and_then(|fl| fl.as_array())
                .map(|arr| {
                    arr.iter()
                        .map(|finfo| finfo.get("file_id").and_then(|v| v.as_i64()))
                        .collect()
                })
                .unwrap_or_default();
            file_ids.into_iter().map(move |fid| {
                vec![
                    params.account_id.to_string(),
                    task_id.to_string(),
                    status.to_owned(),
                    fid.map(|v| v.to_string()).unwrap_or_default(),
                ]
            })
        })
        .collect())
}

pub async fn run(client: &Client, args: crate::GetArgs) -> Result<()> {
    let rds = task_get(
        client,
        GetTaskParams {
            token: &args.auth.token,
            account_id: args.account_id,
            task_ids: args.task_ids,
            filter_field: args.filter_field.as_deref(),
            filter_op: args.filter_op,
            filter_values: &args.filter_values,
            page: args.page,
            page_size: args.page_size,
        },
    )
    .await?;

    write_output(
        args.output.as_deref(),
        &[
            "account_id".to_owned(),
            "task_id".to_owned(),
            "task_status".to_owned(),
            "file_id".to_owned(),
        ],
        &rds,
    )?;

    Ok(())
}
