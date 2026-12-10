use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! impl_api_display {
    ($enum:ident, $($variant:ident => $str:literal),*) => {
        impl fmt::Display for $enum {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    $($enum::$variant => write!(f, $str),)*
                }
            }
        }
    };
}

#[derive(Debug, Clone, PartialEq, Eq, clap::ValueEnum)]
pub enum ReportLevel {
    #[value(name = "report_level_advertiser")]
    Advertiser,
    #[value(name = "report_level_adgroup")]
    Adgroup,
    #[value(name = "report_level_bidword")]
    Bidword,
    #[value(name = "report_level_queryword")]
    Queryword,
    #[value(name = "report_level_age")]
    Age,
    #[value(name = "report_level_gender")]
    Gender,
    #[value(name = "report_level_region")]
    Region,
    #[value(name = "report_level_city")]
    City,
}

impl_api_display! {
    ReportLevel,
    Advertiser => "REPORT_LEVEL_ADVERTISER",
    Adgroup => "REPORT_LEVEL_ADGROUP",
    Bidword => "REPORT_LEVEL_BIDWORD",
    Queryword => "REPORT_LEVEL_QUERYWORD",
    Age => "REPORT_LEVEL_AGE",
    Gender => "REPORT_LEVEL_GENDER",
    Region => "REPORT_LEVEL_REGION",
    City => "REPORT_LEVEL_CITY"
}

#[derive(Debug, Clone, PartialEq, Eq, clap::ValueEnum)]
pub enum Granularity {
    #[value(name = "hourly")]
    Hourly,
    #[value(name = "daily")]
    Daily,
}

impl_api_display! {
    Granularity,
    Hourly => "HOURLY",
    Daily => "DAILY"
}

#[derive(Debug, Clone, PartialEq, Eq, clap::ValueEnum)]
pub enum TimeLine {
    #[value(name = "request_time")]
    Request,
    #[value(name = "reporting_time")]
    Reporting,
    #[value(name = "active_time")]
    Active,
}

impl_api_display! {
    TimeLine,
    Request => "REQUEST_TIME",
    Reporting => "REPORTING_TIME",
    Active => "ACTIVE_TIME"
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum FilterOperator {
    #[value(name = "equals")]
    Equals,
    #[value(name = "contains")]
    Contains,
    #[value(name = "in")]
    In,
}

impl_api_display! {
    FilterOperator,
    Equals => "EQUALS",
    Contains => "CONTAINS",
    In => "IN"
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskReq {
    pub account_id: i64,
    pub task_name: String,
    pub report_fields: Vec<String>,
    pub level: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_line: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub group_by: Vec<String>,
    pub granularity: String,
    pub date: String,
}

#[derive(Debug, Deserialize)]
pub struct TaskAddRes {
    pub task_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct TaskGetRes {
    pub list: Vec<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct AgencyRes {
    pub list: Vec<AgencyInfo>,
}

#[derive(Debug, Deserialize)]
pub struct AgencyInfo {
    pub account_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct AdvRes {
    pub list: Vec<AdvInfo>,
    pub page_info: Option<PageInfo>,
    pub cursor_page_info: Option<CursorInfo>,
}

#[derive(Debug, Deserialize)]
pub struct PageInfo {
    pub total_page: i64,
}

#[derive(Debug, Deserialize)]
pub struct CursorInfo {
    pub has_more: bool,
    pub cursor: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct AdvInfo {
    pub account_id: Option<i64>,
    pub daily_budget: Option<i64>,
    pub agency_account_id: Option<i64>,
    pub system_status: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum PaginationMode {
    #[value(name = "PAGINATION_MODE_CURSOR")]
    Cursor,
    #[value(name = "PAGINATION_MODE_NORMAL")]
    Normal,
}

impl_api_display! {
    PaginationMode,
    Cursor => "PAGINATION_MODE_CURSOR",
    Normal => "PAGINATION_MODE_NORMAL"
}
