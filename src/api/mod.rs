pub mod add;
pub mod advertiser;
pub mod agency;
pub mod files;
pub mod get;

use crate::utils::auth_params;
use anyhow::Result;
use reqwest::{Client, Response};
use std::future::Future;

pub const API_BASE: &str = "https://api.e.qq.com/v3.0";
pub const FILE_API_BASE: &str = "https://dl.e.qq.com/v3.0";

pub async fn retry<F, Fut, T>(mut f: F) -> Result<T>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, anyhow::Error>> + Send,
    T: Send + 'static,
{
    const MAX_RETRIES: u32 = 5;
    let delays = retry::delay::Exponential::from_millis(1000).take(MAX_RETRIES as usize);
    let mut last_err = None;
    for delay in delays {
        match f().await {
            Ok(v) => return Ok(v),
            Err(e) => last_err = Some(e),
        }
        tokio::time::sleep(delay).await;
    }
    Err(last_err.unwrap_or_else(|| anyhow::anyhow!("request failed after {MAX_RETRIES} retries")))
}

pub fn push_opt<T: ToString>(qp: &mut Vec<(String, String)>, key: &str, value: Option<T>) {
    if let Some(v) = value {
        qp.push((key.to_owned(), v.to_string()));
    }
}

pub async fn get_bytes(
    client: &Client,
    url: &str,
    token: &str,
    params: Vec<(String, String)>,
    verbose: bool,
) -> Result<Vec<u8>> {
    let client = client.clone();
    let url = url.to_owned();
    let token = token.to_owned();
    retry(move || {
        let client = client.clone();
        let url = url.clone();
        let token = token.clone();
        let mut query = auth_params(&token);
        query.extend(params.clone());
        async move {
            let request = client.get(&url).query(&query).build()?;
            if verbose {
                eprintln!("Request URL: {}", request.url());
            }
            let res = client.execute(request).await?;
            let status = res.status();
            if !status.is_success() {
                let body = res.text().await?;
                anyhow::bail!("http error (status {}): {}", status, body);
            }
            Ok(res.bytes().await.map(|b| b.to_vec())?)
        }
    })
    .await
}

pub async fn get_json<T: serde::de::DeserializeOwned + Send + 'static>(
    client: &Client,
    url: &str,
    token: &str,
    params: Vec<(String, String)>,
    verbose: bool,
) -> Result<T> {
    let client = client.clone();
    let url = url.to_owned();
    let token = token.to_owned();
    retry(move || {
        let client = client.clone();
        let url = url.clone();
        let token = token.clone();
        let mut query = auth_params(&token);
        query.extend(params.clone());
        async move {
            let request = client.get(&url).query(&query).build()?;
            if verbose {
                eprintln!("Request URL: {}", request.url());
            }
            let res = client.execute(request).await?;
            parse_res(res).await
        }
    })
    .await
}

pub async fn post_json<
    T: serde::de::DeserializeOwned + Send + 'static,
    S: serde::Serialize + Clone + Send + 'static,
>(
    client: &Client,
    url: &str,
    token: &str,
    params: Vec<(String, String)>,
    json: &S,
    verbose: bool,
) -> Result<T> {
    let client = client.clone();
    let url = url.to_owned();
    let token = token.to_owned();
    let json = json.clone();
    retry(move || {
        let client = client.clone();
        let url = url.clone();
        let token = token.clone();
        let json = json.clone();
        let mut query = auth_params(&token);
        query.extend(params.clone());
        async move {
            let request = client.post(&url).query(&query).json(&json).build()?;
            if verbose {
                eprintln!("Request URL: {}", request.url());
            }
            let res = client.execute(request).await?;
            parse_res(res).await
        }
    })
    .await
}

pub async fn parse_res<T: serde::de::DeserializeOwned>(response: Response) -> Result<T> {
    let status = response.status();
    let body = response.text().await?;
    if !status.is_success() {
        anyhow::bail!("http error (status {}): {}", status, body);
    }
    #[derive(serde::Deserialize)]
    struct Envelope<T> {
        code: Option<i64>,
        #[serde(default)]
        message: String,
        #[serde(default)]
        message_cn: String,
        data: T,
    }
    let env: Envelope<T> = serde_json::from_str(&body)?;
    let code = env.code.unwrap_or(-1);
    if code != 0 {
        anyhow::bail!(
            "api error (code={code}): {} {}",
            env.message,
            env.message_cn
        );
    }
    Ok(env.data)
}

pub use add::task_add;
pub use advertiser::advertiser_api;
pub use agency::fetch_agencies;
pub use files::{FileGetParams, file_get};
pub use get::{TaskGetParams, task_get};
