use rand::RngExt;
use time::OffsetDateTime;

pub fn yesterday() -> String {
    let now = OffsetDateTime::now_utc() + time::Duration::hours(8) - time::Duration::days(1);
    format!(
        "{:04}-{:02}-{:02}",
        now.year(),
        u8::from(now.month()),
        now.day()
    )
}

pub fn now_ts() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

pub fn nonce() -> String {
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::rng();
    (0..32)
        .map(|_| {
            let idx = rng.random_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

pub fn auth_params(token: &str) -> Vec<(String, String)> {
    vec![
        ("access_token".to_owned(), token.to_owned()),
        ("timestamp".to_owned(), now_ts().to_string()),
        ("nonce".to_owned(), nonce()),
    ]
}
