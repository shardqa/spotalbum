use spotalbum::spotify::SpotifyClient;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    
    let env_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".env");
    dotenv::from_path(&env_path).ok();
    
    println!("🎵 Testando busca de álbum no Spotify\n");
    
    let client = SpotifyClient::from_env()?;
    
    // Carregar token salvo
    client.load_token().await?;
    println!("✓ Token carregado\n");
    
    // URL de teste: Random Access Memories - Daft Punk
    let album_url = "https://open.spotify.com/album/4m2880jivSbbyEGAKfITCa";
    
    println!("Buscando álbum: {}\n", album_url);
    
    let album_id = SpotifyClient::extract_album_id(album_url)?;
    println!("✓ ID extraído: {}\n", album_id);
    
    let album_info = client.get_album_info(&album_id).await?;
    
    println!("📀 Álbum: {}", album_info.name);
    println!("🎤 Artista: {}", album_info.artist);
    println!("📅 Ano: {}", album_info.year);
    println!("🎵 Total de tracks: {}\n", album_info.tracks.len());
    
    println!("Primeiras 5 tracks:");
    for (i, track) in album_info.tracks.iter().take(5).enumerate() {
        println!("  {}. {} ({}s)", 
            i + 1, 
            track.name, 
            track.duration_ms / 1000
        );
    }
    
    println!("\n✅ Teste completo! API Spotify funcionando perfeitamente!");
    
    Ok(())
}
