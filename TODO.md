# TODO - SpotAlbum

**Fase atual:** 0 - Setup  
**Progresso:** 0/8 fases

---

## Fase 0: Setup (~30min) ✅

- [x] Estrutura de pastas
- [x] Cargo.toml com dependências
- [x] .env.example
- [x] .gitignore
- [x] Compilar projeto (`cargo build`)

---

## Fase 1: Spotify Auth (~1h) ✅

- [x] ~~Registrar app no Spotify Dashboard~~ (credenciais antigas funcionando!)
- [x] Testar credenciais (exemplo test_auth funcionou!)
- [x] Implementar OAuth em `src/spotify.rs`
- [x] Salvar token em `.spotify_token.json`
- [x] Testar `cargo run -- auth`

---

## Fase 2: Spotify API (~1h)

- [ ] `extract_album_id(url) -> String`
- [ ] `get_album_tracks(id) -> Vec<Track>`
- [ ] `get_or_create_playlist(name) -> String`
- [ ] `add_tracks(playlist_id, uris)`
- [ ] Testar com álbum real

---

## Fase 3: AOTY Scraper (~2h)

- [ ] `scrape_track_scores(html) -> Option<Vec<(title, score)>>`
- [ ] Rate limiting (2s delay)
- [ ] Testar com álbum com ratings
- [ ] Testar com álbum sem ratings (retorna None)

---

## Fase 4: Database (~45min)

- [ ] Schema SQLite (`db.rs`)
- [ ] `init_db()`
- [ ] `cache_scores(url, scores)`
- [ ] `get_cached_scores(url)`
- [ ] `get_playlist_uris() -> HashSet<String>`

---

## Fase 5: Matcher (~1h)

- [ ] `normalize_title(title) -> String`
- [ ] `match_tracks(aoty_scores, spotify_tracks) -> Vec<URI>`
- [ ] Filtro score > 90
- [ ] Testar normalização

---

## Fase 6: Pipeline (~1h)

- [ ] Integrar todos módulos em `pipeline.rs`
- [ ] Fluxo completo: URL → Spotify → AOTY → Match → Playlist
- [ ] Logging
- [ ] Error handling

---

## Fase 7: CLI (~30min)

- [ ] Comando `add` funcional
- [ ] Comando `status` (estatísticas)
- [ ] Output formatado
- [ ] Help messages

---

## Fase 8: Teste (~1h)

- [ ] Processar 5 álbuns reais
- [ ] Verificar playlist no Spotify
- [ ] Ajustar normalização se necessário
- [ ] Documentar issues conhecidos

---

**Estimativa:** ~8h total
