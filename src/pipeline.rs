use anyhow::{Context, Result};
use std::collections::HashMap;

use crate::{aoty, matcher::normalize_title, spotify::SpotifyClient};

pub async fn process_album(spotify_url: &str, aoty_url: &str, playlist: &str) -> Result<()> {
    log::info!("Iniciando pipeline");
    log::info!("Spotify URL: {}", spotify_url);
    log::info!("AOTY URL: {}", aoty_url);

    let client = SpotifyClient::from_env().context("Erro ao criar cliente Spotify")?;

    let album_id = SpotifyClient::extract_album_id(spotify_url)
        .context("Erro ao extrair ID do álbum do Spotify")?;

    let album = client
        .get_album_info(&album_id)
        .await
        .context("Erro ao obter informações do álbum do Spotify")?;

    let Some(aoty_scores) = aoty::get_track_scores(aoty_url)
        .await
        .context("Erro ao obter pontuações do AOTY")?
    else {
        println!("Sem ratings de tracks no AOTY para este album. Nada a adicionar.");
        return Ok(());
    };

    let mut score_by_title: HashMap<String, u8> = HashMap::new();
    for (title, score) in aoty_scores {
        score_by_title.insert(normalize_title(&title), score);
    }

    let mut selected_uris = Vec::new();
    for track in &album.tracks {
        if track.uri.is_empty() {
            continue;
        }

        let key = normalize_title(&track.name);
        if let Some(score) = score_by_title.get(&key) {
            if *score > 90 {
                selected_uris.push(track.uri.clone());
            }
        }
    }

    if selected_uris.is_empty() {
        println!(
            "Nenhuma faixa com score > 90 encontrada para '{}'.",
            album.name
        );
        return Ok(());
    }

    let playlist_id = client
        .get_or_create_playlist(playlist)
        .await
        .with_context(|| format!("Erro ao buscar/criar playlist '{}'", playlist))?;

    let added = client
        .add_tracks_to_playlist(&playlist_id, &selected_uris)
        .await
        .with_context(|| format!("Erro ao adicionar faixas à playlist '{}'", playlist))?;

    println!("Album: {} - {}", album.artist, album.name);
    println!("Faixas > 90 encontradas: {}", selected_uris.len());
    println!("Faixas efetivamente adicionadas: {}", added);

    Ok(())
}
