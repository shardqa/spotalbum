# Arquitetura - SpotAlbum

## Stack

- **Rust 2021 Edition**
- **rspotify**: Spotify API client
- **reqwest + scraper**: HTTP + HTML parsing (AOTY)
- **rusqlite**: Database (cache + histórico)
- **clap**: CLI

## Estrutura

```
src/
├── main.rs         # CLI entry point
├── spotify.rs      # Spotify OAuth + API
├── aoty.rs         # AOTY scraper
├── matcher.rs      # Track matching
├── db.rs           # SQLite operations
└── pipeline.rs     # Orquestração
```

## Fluxo

```
Spotify URL → get_album_tracks() → AOTY URL → scrape_scores()
→ match_tracks() → filter(>90) → dedup() → add_to_playlist()
```

## Database (SQLite)

```sql
CREATE TABLE albums_queue (
  id INTEGER PRIMARY KEY,
  spotify_id TEXT,
  status TEXT,  -- pending|completed|failed|discarded
  created_at TIMESTAMP
);

CREATE TABLE aoty_cache (
  url TEXT PRIMARY KEY,
  scores TEXT,  -- JSON: {"track": score}
  fetched_at TIMESTAMP
);

CREATE TABLE playlist_tracks (
  uri TEXT PRIMARY KEY,
  score INTEGER,
  added_at TIMESTAMP
);
```

## Decisões

- **Rust**: Performance + type safety + async
- **SQLite**: Simplicidade, zero config
- **Scraping**: AOTY não tem API
- **Sync**: Manual (não automático no MVP)

## Normalização de tracks

1. Lowercase
2. Remove acentos (unidecode)
3. Remove `(feat. X)`, `(ft. X)`
4. Remove `- Remastered`, `- Radio Edit`
5. Remove pontuação
6. Trim

## Rate Limiting

- Mínimo 2s entre requests AOTY
- Cache permanente (evita re-scraping)
