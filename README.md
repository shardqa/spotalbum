# SpotAlbum

Adiciona automaticamente músicas bem avaliadas (score > 90) do AOTY para uma playlist Spotify.

## Instalação

```bash
# Clonar
git clone <repo>
cd spotalbum

# Build
cargo build --release

# Configurar credenciais
cp .env.example .env
# Editar .env com Client ID/Secret do Spotify Developer Dashboard
```

## Uso

```bash
# Autenticar
cargo run -- auth

# Adicionar álbum
cargo run -- add \
  --spotify-url "https://open.spotify.com/album/ID" \
  --aoty-url "https://www.albumoftheyear.org/album/ID"

# Ver estatísticas
cargo run -- status
```

## Como funciona

1. Busca álbum no Spotify
2. Extrai track scores do AOTY (scraping)
3. Match tracks (normalização de strings)
4. Filtra score > 90
5. Remove duplicatas
6. Adiciona à playlist "Discover90"

## Arquitetura

Ver [`ARCHITECTURE.md`](ARCHITECTURE.md) para detalhes técnicos.

## Limitações

- AOTY não tem API (usa scraping)
- Requer URLs manuais (MVP)
- Álbuns sem track ratings são descartados
