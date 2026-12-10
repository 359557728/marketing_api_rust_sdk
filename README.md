# Tencent Marketing API CLI

A Rust CLI for Tencent Marketing API (https://developers.e.qq.com/).

## Installation

```bash
cargo build --release
```

## Usage

### Set access token (optional)

```bash
export MARKETING_ACCESS_TOKEN="your_access_token"
```

### `add` - Create async report tasks (POST /v3.0/async_reports/add)

Account IDs are processed concurrently (rate-limited to 10 req/s, 3 retries per request).

```bash
cargo run -- add \
  -t TOKEN \
  -a 111111,222222 \
  -n "daily_report" \
  -r date,account_id,cost \
  -l report_level_advertiser \
  -g daily \
  -d 2024-01-15 \
  -o tasks.csv
```

### `get` - Get async report task status (GET /v3.0/async_reports/get)

Pages are fetched concurrently in `PAGINATION_MODE_NORMAL`: page 1 is fetched first to get `total_page`, then remaining pages are fetched concurrently (rate-limited to 10 req/s, 3 retries per request).

```bash
cargo run -- get \
  -t TOKEN \
  -f date,account_id,cost \
  -p 1 \
  -s 10 \
  -o status.csv
```

### `advertiser` - Query advertiser info (GET /v3.0/advertiser/get)

- `PAGINATION_MODE_CURSOR`: sequential pagination with cursor
- `PAGINATION_MODE_NORMAL`: fetch page 1 to get `total_page`, then concurrently fetch remaining pages (rate-limited to 10 req/s, 3 retries per request)

```bash
cargo run -- advertiser \
  -t TOKEN \
  -f account_id,daily_budget,agency_account_id,system_status \
  -m PAGINATION_MODE_CURSOR \
  -s 100 \
  -o advertisers.csv
```

## Concurrency & Rate Limiting

- `add` subcommand: all account IDs are processed concurrently
- `get` / `advertiser` in `PAGINATION_MODE_NORMAL`: pages 2..=total_page are fetched concurrently after page 1
- All concurrent requests share a rate limiter of 10 requests/second
- Every API request is retried up to 3 times on failure

## Global Options

| Short | Long | Description |
|-------|------|-------------|
| `-t` | `--token` | OAuth 2.0 access token (env: `MARKETING_ACCESS_TOKEN`) |
| `-o` | `--output` | Output CSV file path (default: stdout) |
| `-v`/`-V` | `--verbose` | Print request URL for debugging |

## Subcommand: add

| Short | Long | Default | Description |
|-------|------|---------|-------------|
| `-a` | `--account-ids` | (required) | Comma-separated account IDs |
| `-n` | `--task-name` | (required) | Task name |
| `-r` | `--report-fields` | (required) | Comma-separated report fields |
| `-l` | `--level` | `channel` | Report level |
| `-g` | `--granularity` | `daily` | Report granularity |
| `-d` | `--date` | today | Date (YYYY-MM-DD) |
| `-T` | `--time-line` | `request_time` | Time line |
| `-F` | `--filter-field` | - | Filter field |
| `-P` | `--filter-op` | - | Filter operator |
| `-v` | `--filter-values` | - | Comma-separated filter values |
| `-b` | `--group-by` | - | Comma-separated group by fields |

## Subcommand: get

| Short | Long | Default | Description |
|-------|------|---------|-------------|
| `-a` | `--account-id` | - | Account ID |
| `-f` | `--fields` | (required) | Comma-separated fields |
| `-p` | `--page` | 1 | Page number |
| `-s` | `--page-size` | 10 | Page size |
| `-v` | `--verbose` | - | Debug URL |

## Subcommand: advertiser

| Short | Long | Default | Description |
|-------|------|---------|-------------|
| `-a` | `--account-id` | - | Advertiser account ID |
| `-g` | `--agency-id` | - | Agency ID |
| `-f` | `--fields` | (required) | Comma-separated fields |
| `-m` | `--mode` | `PAGINATION_MODE_CURSOR` | Pagination mode (`PAGINATION_MODE_CURSOR` or `PAGINATION_MODE_NORMAL`) |
| `-p` | `--page` | 1 | Page number (normal mode) |
| `-s` | `--page-size` | 100 | Page size |
| `-c` | `--cursor` | - | Cursor value (cursor mode) |

## Output

All subcommands support `-o`/`--output` to write CSV to a file. Without `-o`, output goes to stdout.

## License

MIT