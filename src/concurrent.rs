use crate::models::PaginationMode;
use anyhow::Result;
use futures::future::join_all;
use governor::{Quota, RateLimiter};
use std::future::Future;
use std::num::NonZeroU32;
use std::sync::Arc;

pub async fn par_map<F, Fut, T, R>(items: Vec<T>, f: F) -> Result<Vec<R>>
where
    F: Fn(T) -> Fut + Clone,
    Fut: Future<Output = Result<R>> + Send,
    T: Clone + Send + 'static,
    R: Send + 'static,
{
    let limiter = Arc::new(RateLimiter::direct(Quota::per_second(
        NonZeroU32::new(10).unwrap(),
    )));

    let mut futures = Vec::new();
    for item in items {
        let limiter = limiter.clone();
        let f = f.clone();
        futures.push(async move {
            limiter.until_ready().await;
            f(item).await
        });
    }

    let mut results = Vec::new();
    for result in join_all(futures).await {
        results.push(result?);
    }
    Ok(results)
}

pub async fn paginate<F, Fut, G, T, S>(
    mode: PaginationMode,
    state: S,
    fetch: F,
    mut next_state: G,
) -> Result<Vec<T>>
where
    F: Fn(S) -> Fut + Clone,
    Fut: Future<Output = Result<(Vec<T>, bool, Option<i64>, S)>> + Send,
    G: FnMut(i64) -> S,
    S: Clone + Send + 'static,
    T: Send + 'static,
{
    let limiter = Arc::new(RateLimiter::direct(Quota::per_second(
        NonZeroU32::new(10).unwrap(),
    )));

    match mode {
        PaginationMode::Cursor => {
            let mut items = Vec::new();
            let mut state = state;
            loop {
                let limiter = limiter.clone();
                let fetch = fetch.clone();
                let s = state.clone();
                limiter.until_ready().await;
                let (batch, more, _, next) = fetch(s).await?;
                items.extend(batch);
                if !more {
                    break;
                }
                state = next;
            }
            Ok(items)
        }
        PaginationMode::Normal => {
            let s = state.clone();
            let limiter = limiter.clone();
            limiter.until_ready().await;
            let first = fetch.clone();
            let (mut items, _, total_page, _) = first(s).await?;
            let total_page = total_page.unwrap_or(1);
            if total_page <= 1 {
                return Ok(items);
            }
            let mut futures = Vec::new();
            for page in 2..=total_page {
                let limiter = limiter.clone();
                let fetch = fetch.clone();
                let state = next_state(page);
                futures.push(async move {
                    limiter.until_ready().await;
                    let (batch, _, _, _) = fetch(state).await?;
                    Ok::<Vec<T>, anyhow::Error>(batch)
                });
            }
            for result in join_all(futures).await {
                items.extend(result?);
            }
            Ok(items)
        }
    }
}
