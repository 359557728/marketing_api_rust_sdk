use anyhow::Result;
use reqwest::Client;

use crate::api::task_add as add_api;
use crate::concurrent::par_map;
use crate::csv::write_output;
use crate::models::{Granularity, ReportLevel, TaskReq, TimeLine};
use crate::utils::nonce;

pub struct AddTaskParams<'a> {
    pub token: &'a str,
    pub account_ids: Vec<i64>,
    pub report_fields: Vec<String>,
    pub level: ReportLevel,
    pub granularity: Granularity,
    pub date: String,
    pub time_line: TimeLine,
    pub group_by: Vec<String>,
    pub verbose: bool,
}

pub async fn task_add(client: &Client, params: AddTaskParams<'_>) -> Result<Vec<(i64, i64)>> {
    let client = client.clone();
    let token = params.token.to_owned();
    let level = params.level.to_string();
    let granularity = params.granularity.to_string();
    let time_line = params.time_line.to_string();

    let rds = par_map(params.account_ids, move |acct_id| {
        let client = client.clone();
        let token = token.clone();
        let report_fields = params.report_fields.clone();
        let verbose = params.verbose;
        let time_line = time_line.clone();
        let group_by = params.group_by.clone();
        let granularity = granularity.clone();
        let date = params.date.clone();
        let level = level.clone();

        async move {
            let task_name = nonce();
            let request = TaskReq {
                account_id: acct_id,
                task_name,
                report_fields,
                level,
                time_line: Some(time_line),
                group_by,
                granularity,
                date,
            };
            let task_id = add_api(&client, &token, &request, verbose).await?;
            Ok((acct_id, task_id))
        }
    })
    .await?;

    Ok(rds)
}

pub async fn run(client: &Client, args: crate::AddArgs) -> Result<()> {
    let rds = task_add(
        client,
        AddTaskParams {
            token: &args.auth.token,
            account_ids: args.account_ids,
            report_fields: args.report_fields,
            level: args.level,
            granularity: args.granularity,
            date: args.date,
            time_line: args.time_line,
            group_by: args.group_by,
            verbose: args.verbose,
        },
    )
    .await?;

    let rds: Vec<Vec<String>> = rds
        .iter()
        .map(|(a, t)| vec![a.to_string(), t.to_string()])
        .collect();

    write_output(
        args.output.as_deref(),
        &["account_id".to_owned(), "task_id".to_owned()],
        &rds,
    )?;

    Ok(())
}
