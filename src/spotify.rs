use anyhow::{Context, Result};
use rspotify::{
    model::{PlaylistId, TrackId},
    prelude::*,
    scopes, AuthCodeSpotify, Credentials, OAuth, Token,
};
use std::path::PathBuf;

const TOKEN_CACHE_PATH: &str = ".spotify_token.json";

/// Informações de um álbum do Spotify
#[derive(Debug, Clone)]
pub struct AlbumInfo {
    pub id: String,
    pub name: String,
    pub artist: String,
    pub year: i32,
    pub tracks: Vec<TrackInfo>,
}

/// Informações de uma track do Spotify
#[derive(Debug, Clone)]
pub struct TrackInfo {
    pub name: String,
    pub uri: String,
    pub duration_ms: u32,
}

/// Cliente Spotify com autenticação persistente
pub struct SpotifyClient {
    client: AuthCodeSpotify,
    token_path: PathBuf,
}

impl SpotifyClient {
    /// Cria novo cliente a partir do .env
    pub fn from_env() -> Result<Self> {
        let creds = Credentials {
            id: std::env::var("SPOTIFY_CLIENT_ID")
                .context("SPOTIFY_CLIENT_ID não encontrado")?,
            secret: Some(
                std::env::var("SPOTIFY_CLIENT_SECRET")
                    .context("SPOTIFY_CLIENT_SECRET não encontrado")?,
            ),
        };

        let oauth = OAuth {
            redirect_uri: std::env::var("SPOTIFY_REDIRECT_URI")
                .context("SPOTIFY_REDIRECT_URI não encontrado")?,
            scopes: scopes!(
                "playlist-read-private",
                "playlist-modify-public",
                "playlist-modify-private"
            ),
            ..Default::default()
        };

        let client = AuthCodeSpotify::new(creds, oauth);
        let token_path = PathBuf::from(TOKEN_CACHE_PATH);

        Ok(Self { client, token_path })
    }

    /// Autentica com Spotify OAuth - fluxo interativo
    pub async fn authenticate(&self) -> Result<()> {
        log::info!("Iniciando autenticação Spotify...");

        // Gerar URL de autorização
        let url = self.client.get_authorize_url(false)?;

        println!("\n🌐 Abra este link no navegador para autorizar:\n");
        println!("{}\n", url);
        println!("Após autorizar, cole a URL completa de redirect aqui:");

        // Ler URL de callback do stdin
        let mut redirect_url = String::new();
        std::io::stdin().read_line(&mut redirect_url)?;

        // Extrair código da URL
        let code = redirect_url
            .trim()
            .split("code=")
            .nth(1)
            .and_then(|s| s.split('&').next())
            .context("Código de autorização não encontrado na URL")?;

        log::debug!("Código de autorização extraído");

        // Trocar código por token
        self.client.request_token(code).await?;

        log::info!("Token obtido com sucesso");

        // Salvar token
        self.save_token().await?;

        println!("✅ Autenticação bem-sucedida! Token salvo em {}", TOKEN_CACHE_PATH);

        Ok(())
    }

    /// Tenta carregar token salvo do arquivo
    pub async fn load_token(&self) -> Result<()> {
        if !self.token_path.exists() {
            anyhow::bail!("Token não encontrado. Execute 'cargo run -- auth' primeiro.");
        }

        log::debug!("Carregando token de {}", self.token_path.display());

        let json = std::fs::read_to_string(&self.token_path)
            .context("Erro ao ler arquivo de token")?;

        let token: Token = serde_json::from_str(&json)
            .context("Erro ao deserializar token")?;

        *self.client.token.lock().await.unwrap() = Some(token);

        log::info!("Token carregado com sucesso");

        Ok(())
    }

    /// Salva token atual no arquivo
    async fn save_token(&self) -> Result<()> {
        let token = self
            .client
            .token
            .lock()
            .await
            .unwrap()
            .clone()
            .context("Token não disponível para salvar")?;

        let json = serde_json::to_string_pretty(&token)
            .context("Erro ao serializar token")?;

        std::fs::write(&self.token_path, json)
            .context("Erro ao salvar token")?;

        log::debug!("Token salvo em {}", self.token_path.display());

        Ok(())
    }

    /// Garante que o token está válido (renova se necessário)
    async fn ensure_token(&self) -> Result<()> {
        // Se token não está carregado, tentar carregar do arquivo
        if self.client.token.lock().await.unwrap().is_none() {
            self.load_token().await?;
        }

        // Verificar se token expirou e renovar se necessário
        if let Some(token) = self.client.token.lock().await.unwrap().as_ref() {
            if token.is_expired() {
                log::info!("Token expirado, renovando...");
                self.client.refetch_token().await?;
                self.save_token().await?;
                log::info!("Token renovado");
            }
        }

        Ok(())
    }

    /// Extrai ID do álbum de uma URL Spotify
    pub fn extract_album_id(url: &str) -> Result<String> {
        // URL formato: https://open.spotify.com/album/ALBUM_ID ou spotify:album:ALBUM_ID
        let id = url
            .trim()
            .split('/')
            .last()
            .or_else(|| url.split(':').last())
            .and_then(|s| s.split('?').next())
            .context("URL de álbum inválida")?
            .to_string();

        if id.is_empty() {
            anyhow::bail!("ID do álbum vazio");
        }

        Ok(id)
    }

    /// Busca informações de um álbum
    pub async fn get_album_info(&self, album_id: &str) -> Result<AlbumInfo> {
        self.ensure_token().await?;

        log::debug!("Buscando álbum: {}", album_id);

        let album_id_obj = rspotify::model::AlbumId::from_id(album_id)?;
        let album = self.client.album(album_id_obj.clone(), None).await?;

        let artist = album
            .artists
            .first()
            .map(|a| a.name.clone())
            .unwrap_or_else(|| "Unknown".to_string());

        let year = album
            .release_date
            .split('-')
            .next()
            .and_then(|y| y.parse().ok())
            .unwrap_or(0);

        let mut tracks = Vec::new();
        for track in album.tracks.items {
            tracks.push(TrackInfo {
                name: track.name.clone(),
                uri: track.id.map(|id| id.uri()).unwrap_or_default(),
                duration_ms: track.duration.num_milliseconds() as u32,
            });
        }

        log::info!("Álbum encontrado: {} - {} ({} tracks)", artist, album.name, tracks.len());

        Ok(AlbumInfo {
            id: album_id_obj.to_string(),
            name: album.name,
            artist,
            year,
            tracks,
        })
    }

    /// Busca ou cria playlist por nome
    pub async fn get_or_create_playlist(&self, name: &str) -> Result<String> {
        self.ensure_token().await?;

        log::debug!("Buscando playlist: {}", name);

        // Buscar playlists do usuário
        let mut offset = 0;
        let limit = 50;

        loop {
            let playlists = self.client.current_user_playlists_manual(Some(limit), Some(offset)).await?;

            // Buscar playlist com nome correspondente
            for playlist in &playlists.items {
                if playlist.name == name {
                    log::info!("Playlist '{}' encontrada: {}", name, playlist.id);
                    return Ok(playlist.id.to_string());
                }
            }

            // Se não há mais páginas, sair do loop
            if playlists.next.is_none() {
                break;
            }

            offset += limit;
        }

        // Playlist não encontrada, criar nova
        log::info!("Playlist '{}' não encontrada, criando...", name);

        let user = self.client.me().await?;
        let playlist = self
            .client
            .user_playlist_create(
                user.id,
                name,
                Some(true), // pública
                None,
                Some("Músicas com score > 90 do AOTY - gerado por SpotAlbum"),
            )
            .await?;

        log::info!("Playlist criada: {}", playlist.id);

        Ok(playlist.id.to_string())
    }

    /// Retorna URIs de todas as tracks em uma playlist
    pub async fn get_playlist_track_uris(&self, playlist_id: &str) -> Result<Vec<String>> {
        self.ensure_token().await?;

        log::debug!("Buscando tracks da playlist: {}", playlist_id);

        let playlist_id = PlaylistId::from_id(playlist_id)?;
        let mut uris = Vec::new();
        let mut offset = 0;
        let limit = 100;

        loop {
            let items = self
                .client
                .playlist_items_manual(playlist_id.clone(), None, None, Some(limit), Some(offset))
                .await?;

            for item in items.items {
                if let Some(track) = item.track {
                    if let rspotify::model::PlayableItem::Track(track) = track {
                        uris.push(track.id.unwrap().uri());
                    }
                }
            }

            if items.next.is_none() {
                break;
            }

            offset += limit;
        }

        log::debug!("Encontradas {} tracks na playlist", uris.len());

        Ok(uris)
    }

    /// Adiciona tracks a uma playlist (sem duplicar)
    pub async fn add_tracks_to_playlist(
        &self,
        playlist_id: &str,
        track_uris: &[String],
    ) -> Result<usize> {
        self.ensure_token().await?;

        if track_uris.is_empty() {
            return Ok(0);
        }

        log::info!("Adicionando {} tracks à playlist {}", track_uris.len(), playlist_id);

        // Obter tracks existentes
        let existing_uris: std::collections::HashSet<_> =
            self.get_playlist_track_uris(playlist_id).await?.into_iter().collect();

        // Filtrar apenas tracks novas
        let new_uris: Vec<_> = track_uris
            .iter()
            .filter(|uri| !existing_uris.contains(*uri))
            .collect();

        if new_uris.is_empty() {
            log::info!("Todas as tracks já existem na playlist");
            return Ok(0);
        }

        log::info!("{} tracks novas serão adicionadas", new_uris.len());

        let playlist_id = PlaylistId::from_id(playlist_id)?;

        // Adicionar em batches de 100 (limite da API)
        for chunk in new_uris.chunks(100) {
            // Criar Vec de PlayableId::Track
            let playable_items: Result<Vec<_>> = chunk
                .iter()
                .map(|uri| {
                    TrackId::from_uri(uri)
                        .map(|id| rspotify::model::PlayableId::Track(id))
                        .map_err(Into::into)
                })
                .collect();

            let playable_items = playable_items?;

            self.client
                .playlist_add_items(
                    playlist_id.clone(),
                    playable_items,
                    None,
                )
                .await?;

            log::debug!("Batch de {} tracks adicionado", chunk.len());
        }

        log::info!("{} tracks adicionadas com sucesso", new_uris.len());

        Ok(new_uris.len())
    }
}
