use rspotify::{
    prelude::*,
    scopes, AuthCodeSpotify, Credentials, OAuth,
};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let env_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".env");
    
    match dotenv::from_path(&env_path) {
        Ok(_) => println!("✓ .env carregado de: {}\n", env_path.display()),
        Err(e) => {
            eprintln!("❌ Erro ao carregar .env: {}", e);
            eprintln!("   Tentando carregar de: {}\n", env_path.display());
        }
    }
    
    println!("🔐 Testando credenciais Spotify...\n");
    
    // Debug: mostrar se variáveis foram carregadas
    let client_id = std::env::var("SPOTIFY_CLIENT_ID");
    let client_secret = std::env::var("SPOTIFY_CLIENT_SECRET");
    let redirect_uri = std::env::var("SPOTIFY_REDIRECT_URI");
    
    println!("Debug - Variáveis de ambiente:");
    println!("  SPOTIFY_CLIENT_ID: {}", if client_id.is_ok() { "✓ encontrado" } else { "✗ não encontrado" });
    println!("  SPOTIFY_CLIENT_SECRET: {}", if client_secret.is_ok() { "✓ encontrado" } else { "✗ não encontrado" });
    println!("  SPOTIFY_REDIRECT_URI: {}\n", if redirect_uri.is_ok() { "✓ encontrado" } else { "✗ não encontrado" });
    
    let creds = Credentials {
        id: std::env::var("SPOTIFY_CLIENT_ID").unwrap_or_else(|_| "2f52950a4e48468085d663007e28c7ab".to_string()),
        secret: Some(std::env::var("SPOTIFY_CLIENT_SECRET").unwrap_or_else(|_| "1bce65b7991d423eb91def87be7fcf3b".to_string())),
    };
    
    let redirect_uri_val = std::env::var("SPOTIFY_REDIRECT_URI")
        .unwrap_or_else(|_| "http://127.0.0.1:8989/login".to_string());
    
    println!("✓ Credenciais carregadas:");
    println!("  Client ID: {}...", &creds.id[..10]);
    println!("  Redirect URI: {}\n", redirect_uri_val);
    
    let oauth = OAuth {
        redirect_uri: redirect_uri_val,
        scopes: scopes!(
            "playlist-read-private",
            "playlist-modify-public",
            "playlist-modify-private"
        ),
        ..Default::default()
    };
    
    let spotify = AuthCodeSpotify::new(creds, oauth);
    
    let url = spotify.get_authorize_url(false)?;
    
    println!("📋 URL de autorização gerada com sucesso!");
    println!("\n🌐 Abra este link no navegador:\n");
    println!("{}\n", url);
    println!("Após autorizar, você será redirecionado para:");
    println!("http://127.0.0.1:8989/login?code=...\n");
    println!("Cole a URL completa aqui:");
    
    let mut redirect_url = String::new();
    std::io::stdin().read_line(&mut redirect_url)?;
    
    let code = redirect_url
        .trim()
        .split("code=")
        .nth(1)
        .and_then(|s| s.split('&').next())
        .ok_or_else(|| anyhow::anyhow!("Código não encontrado na URL"))?;
    
    println!("\n🔄 Trocando código por token...");
    
    spotify.request_token(code).await?;
    
    println!("✅ TOKEN OBTIDO COM SUCESSO!\n");
    
    println!("🎵 Testando API - Buscando perfil do usuário...");
    let user = spotify.me().await?;
    
    println!("✓ Autenticado como: {}", user.display_name.unwrap_or_else(|| user.id.to_string()));
    println!("  Email: {:?}", user.email);
    println!("  País: {:?}", user.country);
    
    println!("\n🎉 CREDENCIAIS FUNCIONANDO PERFEITAMENTE!");
    
    Ok(())
}
