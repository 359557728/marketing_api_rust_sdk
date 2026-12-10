use crate::concurrent::par_map;
use anyhow::Result;
use csv::{ReaderBuilder, Writer};
use reqwest::Client;
use std::collections::HashMap;
use std::time::Duration;
use tokio::time::sleep;

const SLEEP_SECS: u64 = 10 * 60;
const COL_ACCOUNT: usize = 0;
const COL_TASK: usize = 1;
const COL_STATUS: usize = 2;
const COL_FILE: usize = 3;

pub async fn run(client: &Client, args: crate::WorkflowArgs) -> Result<()> {
    if args.batch_size == 0 {
        anyhow::bail!("batch_size must be greater than zero");
    }

    let advertisers = crate::commands::advertiser::advertiser_get(
        client,
        &crate::AdvArgs {
            auth: crate::AuthArgs {
                token: args.token.clone(),
            },
            fields: args.fields.clone(),
            mode: args.mode,
            page: args.page,
            page_size: args.page_size,
            output: None,
            verbose: args.verbose,
        },
    )
    .await?;

    let account_ids: Vec<i64> = advertisers
        .into_iter()
        .filter(|info| {
            info.system_status
                .as_deref()
                .map(|s| s.contains("NORMAL"))
                .unwrap_or(false)
        })
        .filter_map(|info| info.account_id)
        .collect();

    let mut pairs: Vec<(i64, i64)> = Vec::new();
    for batch in account_ids.chunks(args.batch_size) {
        let batch = crate::commands::add::task_add(
            client,
            crate::commands::add::AddTaskParams {
                token: &args.token,
                account_ids: batch.to_vec(),
                report_fields: args.report_fields.clone(),
                level: args.level.clone(),
                granularity: args.granularity.clone(),
                date: args.date.clone(),
                time_line: args.time_line.clone(),
                group_by: args.group_by.clone(),
                verbose: args.verbose,
            },
        )
        .await?;
        pairs.extend(batch);
    }

    sleep(Duration::from_secs(SLEEP_SECS)).await;

    let mut tasks: HashMap<i64, Vec<i64>> = HashMap::new();
    for (acct_id, task_id) in &pairs {
        tasks.entry(*acct_id).or_default().push(*task_id);
    }

    let tasks: Vec<(i64, Vec<i64>)> = tasks.into_iter().collect();

    let fetched: Vec<Vec<Vec<String>>> = par_map(tasks, |(acct_id, task_ids)| {
        let client = client.clone();
        let token = args.token.clone();
        let page_size = task_ids.len() as i64;

        async move {
            crate::commands::get::task_get(
                &client,
                crate::commands::get::GetTaskParams {
                    token: &token,
                    account_id: acct_id,
                    task_ids,
                    filter_field: None,
                    filter_op: None,
                    filter_values: &Vec::new(),
                    page: 1,
                    page_size,
                },
            )
            .await
        }
    })
    .await?;

    let mut rds: Vec<Vec<String>> = Vec::new();
    for rd in fetched {
        for row in rd {
            if row[COL_STATUS] != "TASK_STATUS_COMPLETED" {
                continue;
            }
            rds.push(row);
        }
    }

    let rds: Vec<(i64, i64, i64)> = rds
        .iter()
        .filter_map(|row| {
            let acct_id: i64 = row[COL_ACCOUNT].parse().unwrap_or(0);
            let task_id: i64 = row[COL_TASK].parse().unwrap_or(0);
            let fid: i64 = row[COL_FILE].parse().unwrap_or(0);
            if fid != 0 {
                Some((acct_id, task_id, fid))
            } else {
                None
            }
        })
        .collect();

    if rds.is_empty() {
        eprintln!("no files to download");
        return Ok(());
    }

    let path = args
        .output
        .clone()
        .unwrap_or_else(|| "report.csv".to_owned());

    let downloaded: Vec<Vec<u8>> = par_map(rds, |(acct_id, task_id, fid)| {
        let client = client.clone();
        let token = args.token.clone();
        async move {
            crate::commands::files::file_get(
                &client,
                crate::commands::files::GetFileParams {
                    token: &token,
                    account_id: acct_id,
                    task_id,
                    file_id: fid,
                },
            )
            .await
        }
    })
    .await?;

    let mut out = Writer::from_path(&path)?;
    let mut wrote_header = false;
    for data in downloaded {
        let mut reader = ReaderBuilder::new().from_reader(data.as_slice());
        if !wrote_header {
            out.write_record(reader.headers()?)?;
            wrote_header = true;
        }
        for record in reader.records() {
            out.write_record(&record?)?;
        }
    }
    out.flush()?;

    Ok(())
}
