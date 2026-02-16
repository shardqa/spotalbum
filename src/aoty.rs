use anyhow::{Context, Result};
use regex::Regex;
use scraper::Html;
use std::time::sleep;

pub async fn get_track_scores(url: &str) -> Result<Option<Vec<(String, u8)>>> {
    sleep(Duration::from_secs(2)).await;

    let client = reqwest::Client::builder()
        .user_agent("spotalbum/0.1 (+https://github.com/shardqa/spotalbum)")
        .timeout(Duration::from_secs(20))
        .build()
        .context("erro ao criar cliente HTTP")?;

    let response = client
        .get(url)
        .send()
        .await
        .with_context(|| format!("erro ao buscar URL AOTY: {}", url))?;

    let status = response.status();
    if !status.is_success() {
        return Err(anyhow::anyhow!(
            "resposta HTTP não foi bem-sucedida: {}",
            status
        ));
    }
}
