use anyhow::Result;
use clap::{Parser, Subcommand};
use std::time::Duration;

mod api;
mod commands;
mod concurrent;
mod csv;
mod models;
mod utils;
mod workflows;

use models::{FilterOperator, Granularity, PaginationMode, ReportLevel, TimeLine};
use utils::yesterday;
use workflows::combined::run as run_workflow;

#[derive(Parser, Debug)]
#[command(author, version, about = "Tencent Marketing API CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, clap::Args)]
pub(crate) struct AuthArgs {
    #[arg(short = 't', long, env = "MARKETING_ACCESS_TOKEN")]
    token: String,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Add(AddArgs),
    Advertiser(AdvArgs),
    Get(GetArgs),
    Files(FilesArgs),
    Workflow(WorkflowArgs),
}

#[derive(Debug, clap::Args)]
pub(crate) struct AdvArgs {
    #[command(flatten)]
    auth: AuthArgs,

    #[arg(short = 'f', long, value_delimiter = ',', required = true)]
    fields: Vec<String>,

    #[arg(
        short = 'm',
        long,
        value_enum,
        default_value = "PAGINATION_MODE_CURSOR"
    )]
    mode: PaginationMode,

    #[arg(short = 'p', long, default_value_t = 1)]
    page: i64,

    #[arg(short = 's', long, default_value_t = 100)]
    page_size: i64,

    #[arg(short = 'o', long)]
    output: Option<String>,

    #[arg(short = 'v', long, help = "print request URL for debugging")]
    verbose: bool,
}

#[derive(Debug, clap::Args)]
pub(crate) struct AddArgs {
    #[command(flatten)]
    auth: AuthArgs,

    #[arg(short = 'a', long, value_delimiter = ',', required = true)]
    account_ids: Vec<i64>,

    #[arg(short = 'r', long, value_delimiter = ',', required = true)]
    report_fields: Vec<String>,

    #[arg(
        short = 'l',
        long,
        value_enum,
        default_value = "report_level_advertiser"
    )]
    level: ReportLevel,

    #[arg(short = 'g', long, value_enum, default_value = "daily")]
    granularity: Granularity,

    #[arg(short = 'd', long, default_value_t = yesterday())]
    date: String,

    #[arg(long, value_enum, default_value = "request_time")]
    time_line: TimeLine,

    #[arg(short = 'b', long, value_delimiter = ',')]
    group_by: Vec<String>,

    #[arg(short = 'o', long)]
    output: Option<String>,

    #[arg(short = 'v', long, help = "print request URL for debugging")]
    verbose: bool,
}

#[derive(Debug, clap::Args)]
pub(crate) struct GetArgs {
    #[command(flatten)]
    auth: AuthArgs,

    #[arg(short = 'a', long, required = true)]
    account_id: i64,

    #[arg(short = 'i', long, value_delimiter = ',', required = true)]
    task_ids: Vec<i64>,

    #[arg(long)]
    filter_field: Option<String>,

    #[arg(long, value_enum)]
    filter_op: Option<FilterOperator>,

    #[arg(short = 'l', long, value_delimiter = ',')]
    filter_values: Vec<String>,

    #[arg(short = 'p', long, default_value_t = 1)]
    page: i64,

    #[arg(short = 's', long, default_value_t = 10)]
    page_size: i64,

    #[arg(short = 'o', long)]
    output: Option<String>,

    #[arg(short = 'v', long, help = "print request URL for debugging")]
    verbose: bool,
}

#[derive(Debug, clap::Args)]
pub(crate) struct FilesArgs {
    #[command(flatten)]
    auth: AuthArgs,

    #[arg(short = 'a', long, required = true)]
    account_id: i64,

    #[arg(short = 'i', long, required = true)]
    task_id: i64,

    #[arg(short = 'f', long, required = true)]
    file_id: i64,

    #[arg(short = 'o', long)]
    output: Option<String>,

    #[arg(short = 'v', long, help = "print request URL for debugging")]
    verbose: bool,
}

#[derive(Debug, clap::Args)]
pub(crate) struct WorkflowArgs {
    #[arg(short = 't', long, env = "MARKETING_ACCESS_TOKEN")]
    token: String,

    #[arg(short = 'f', long, value_delimiter = ',', required = true)]
    fields: Vec<String>,

    #[arg(
        short = 'm',
        long,
        value_enum,
        default_value = "PAGINATION_MODE_CURSOR"
    )]
    mode: PaginationMode,

    #[arg(short = 'p', long, default_value_t = 1)]
    page: i64,

    #[arg(short = 's', long, default_value_t = 100)]
    page_size: i64,

    #[arg(short = 'r', long, value_delimiter = ',', required = true)]
    report_fields: Vec<String>,

    #[arg(
        short = 'l',
        long,
        value_enum,
        default_value = "report_level_advertiser"
    )]
    level: ReportLevel,

    #[arg(short = 'g', long, value_enum, default_value = "daily")]
    granularity: Granularity,

    #[arg(short = 'd', long, default_value_t = yesterday())]
    date: String,

    #[arg(long, value_enum, default_value = "request_time")]
    time_line: TimeLine,

    #[arg(short = 'b', long, value_delimiter = ',')]
    group_by: Vec<String>,

    #[arg(short = 'o', long)]
    output: Option<String>,

    #[arg(long)]
    verbose: bool,

    #[arg(short = 'k', long, default_value_t = 50)]
    batch_size: usize,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .connect_timeout(Duration::from_secs(10))
        .build()?;
    match cli.command {
        Commands::Add(args) => commands::run_add(&client, args).await,
        Commands::Advertiser(args) => commands::run_advertiser(&client, args).await,
        Commands::Get(args) => commands::run_get(&client, args).await,
        Commands::Files(args) => commands::run_files(&client, args).await,
        Commands::Workflow(args) => run_workflow(&client, args).await,
    }
}
