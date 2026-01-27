pub mod spotify;
pub mod aoty;
pub mod matcher;
pub mod db;
pub mod pipeline;

use clap::{Parser, Subcommand};
use anyhow::Result;

#[derive(Parser)]
#[command(name = "spotalbum")]
#[command(about = "Adiciona músicas bem avaliadas do AOTY ao Spotify", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Autenticar com Spotify
    Auth,
    
    /// Adicionar álbum à playlist
    Add {
        /// URL do álbum no Spotify
        #[arg(long)]
        spotify_url: String,
        
        /// URL do álbum no AOTY
        #[arg(long)]
        aoty_url: String,
        
        /// Nome da playlist (default: Discover90)
        #[arg(long, default_value = "Discover90")]
        playlist: String,
    },
    
    /// Ver histórico e estatísticas
    Status,
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    dotenv::dotenv().ok();
    
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Auth => {
            println!("🔐 Autenticando com Spotify...");
            let client = spotify::SpotifyClient::from_env()?;
            client.authenticate().await?;
        }
        Commands::Add { spotify_url, aoty_url, playlist } => {
            println!("🎵 Processando álbum...");
            pipeline::process_album(&spotify_url, &aoty_url, &playlist).await?;
        }
        Commands::Status => {
            db::show_stats()?;
        }
    }
    
    Ok(())
}
