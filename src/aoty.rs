use anyhow::{Context, Result};
use regex::Regex;
use scraper::Html;
use std::time::Duration;
use tokio::time::sleep;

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
        anyhow::bail!("AOTY retornou status HTTP: {}", status);
    }

    let html = response
        .text()
        .await
        .context("erro ao ler resposta HTML da AOTY")?;
    Ok(scrape_track_scores(&html))
}

fn scrape_track_scores(html: &str) -> Option<Vec<(String, u8)>> {
    let doc = Html::parse_document(html);

    let raw_text = doc.root_element().text().collect::<Vec<_>>().join("\n");
    let mut lines = raw_text
        .lines()
        .map(normalize_ws)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>();

    if lines.is_empty() {
        return None;
    }

    let has_track_ratings = lines
        .iter()
        .any(|l| l.eq_ignore_ascii_case("Track Ratings"));

    if !has_track_ratings {
        return None;
    }

    let re = Regex::new(r"^\d+\s*\|\s*(.+?)\s*/\s*(\d{1,3})$").ok()?;

    let mut in_section = false;
    let mut out = Vec::new();

    for line in lines.drain(..) {
        if line.eq_ignore_ascii_case("Track Ratings") {
            in_section = true;
            continue;
        }

        if !in_section {
            continue;
        }

        if line.eq_ignore_ascii_case("Play This On")
            || line.eq_ignore_ascii_case("Comments")
            || line.eq_ignore_ascii_case("Sign in to comment.")
        {
            break;
        }

        if let Some(caps) = re.captures(&line) {
            let title = caps.get(1).map(|m| m.as_str().trim().to_string())?;
            let score: u8 = caps.get(2)?.as_str().trim().parse().ok()?;

            if !title.is_empty() && score <= 100 {
                out.push((title, score));
            }
        }
    }

    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn normalize_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
