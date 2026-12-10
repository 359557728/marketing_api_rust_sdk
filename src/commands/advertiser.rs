use anyhow::Result;
use reqwest::Client;

use crate::AdvArgs;
use crate::api::agency::AgencyGetParams;
use crate::api::{advertiser_api as adv_api, fetch_agencies as agency_api};
use crate::concurrent::paginate;
use crate::csv::write_output;
use crate::models::{AdvInfo, PaginationMode};

#[derive(Clone)]
struct AdvState {
    cursor: Option<i64>,
    page: i64,
}

#[derive(Clone)]
struct AdvParam {
    client: Client,
    token: String,
    fields: Vec<String>,
    mode: PaginationMode,
    page_size: i64,
    verbose: bool,
    agency_id: Option<i64>,
}

pub async fn advertiser_get(client: &Client, args: &AdvArgs) -> Result<Vec<AdvInfo>> {
    let agencies = agency_api(
        client,
        AgencyGetParams {
            token: &args.auth.token,
            account_id: None,
            fields: &["account_id".to_string()],
            page: 1,
            page_size: 100,
            verbose: args.verbose,
        },
    )
    .await?;

    let agency_ids: Vec<Option<i64>> = agencies
        .list
        .into_iter()
        .map(|a| a.account_id)
        .collect::<Vec<_>>();

    if agency_ids.is_empty() {
        return Ok(Vec::new());
    }

    let mut all_rds: Vec<AdvInfo> = Vec::new();
    for agency_id in agency_ids {
        let state = AdvState {
            cursor: None,
            page: args.page,
        };

        let ctx = AdvParam {
            client: client.clone(),
            token: args.auth.token.clone(),
            fields: args.fields.clone(),
            mode: args.mode,
            page_size: args.page_size,
            verbose: args.verbose,
            agency_id,
        };

        let rds = paginate(
            args.mode,
            state,
            move |state: AdvState| {
                let ctx = ctx.clone();
                async move {
                    let response = adv_api(
                        &ctx.client,
                        crate::api::advertiser::AdvGetParams {
                            token: &ctx.token,
                            account_id: None,
                            agency_id: ctx.agency_id,
                            fields: &ctx.fields,
                            mode: ctx.mode,
                            page: (ctx.mode == PaginationMode::Normal).then_some(state.page),
                            page_size: ctx.page_size,
                            cursor: state.cursor,
                            filter_field: None,
                            filter_op: None,
                            filter_values: &Vec::new(),
                            verbose: ctx.verbose,
                        },
                    )
                    .await?;

                    let (more, next_cursor, next_page, total_page) = match ctx.mode {
                        PaginationMode::Cursor => {
                            let cpi = response.cursor_page_info;
                            match cpi {
                                Some(info) => (info.has_more, info.cursor, None, None),
                                None => (false, None, None, None),
                            }
                        }
                        PaginationMode::Normal => {
                            let pi = response.page_info;
                            match pi {
                                Some(info) => {
                                    let more = state.page < info.total_page;
                                    let next_page = state.page + 1;
                                    (more, None, Some(next_page), Some(info.total_page))
                                }
                                None => (false, None, None, None),
                            }
                        }
                    };

                    Ok((
                        response.list,
                        more,
                        total_page,
                        AdvState {
                            cursor: next_cursor,
                            page: next_page.unwrap_or(state.page),
                        },
                    ))
                }
            },
            |page| AdvState { cursor: None, page },
        )
        .await?;

        all_rds.extend(rds);
    }

    Ok(all_rds)
}

pub async fn run(client: &Client, args: AdvArgs) -> Result<()> {
    let rds = advertiser_get(client, &args).await?;
    let rds: Vec<Vec<String>> = rds
        .iter()
        .map(|item| {
            vec![
                item.account_id.map(|v| v.to_string()).unwrap_or_default(),
                item.daily_budget.map(|v| v.to_string()).unwrap_or_default(),
                item.agency_account_id
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
                item.system_status.clone().unwrap_or_default(),
            ]
        })
        .collect();
    write_output(
        args.output.as_deref(),
        &[
            "account_id".to_owned(),
            "daily_budget".to_owned(),
            "agency_account_id".to_owned(),
            "system_status".to_owned(),
        ],
        &rds,
    )?;
    Ok(())
}
