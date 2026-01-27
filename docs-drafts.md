Perfeito — agora sim ficou claro: o **score é por faixa (track)** no AOTY, e você só quer adicionar **as faixas com nota > 90**, descartando álbuns que **não tenham notas por faixa**.

A parte Spotify é “certinha” via Web API (OAuth + endpoints). ([Spotify para Desenvolvedores][1])
O ponto mais delicado é o AOTY, porque **não existe API oficial pública** e track ratings podem depender de feature do site (e do que está disponível em cada álbum). ([albumoftheyear.org][2])

Abaixo vai um **guia de arquitetura/conceito** pra você construir isso bem organizado, com poucas surpresas.

---

## Objetivo do sistema

Você mantém **uma playlist pública** (“Discover >90”) e, quando quiser, roda um script local:

1. você informa um álbum (por texto ou link do Spotify)
2. o script tenta encontrar o álbum no AOTY
3. se o álbum **não tiver track ratings**, descarta (não adiciona nada)
4. se tiver, pega **apenas faixas com score > 90**
5. procura essas faixas no Spotify e adiciona na playlist **sem duplicar**

---

## Componentes (módulos) do projeto

### 1) Interface (CLI local)

Um CLI simples resolve:

* `add-album "Artista - Album"`
* `add-album --spotify-url "https://open.spotify.com/album/..."`
* `sync` (processa a fila)
* `status` (o que foi processado, o que falhou, quantas faixas entraram)

### 2) Resolver de Álbum (Spotify side)

**Entrada**:

* Texto “Artista - Álbum” **OU** URL do Spotify.

**Saída**:

* `spotify_album_id`
* metadados normalizados: `artist_name`, `album_name`, `release_year`
* lista de tracks do álbum via **Get Album Tracks** ([Spotify para Desenvolvedores][3])
* (opcional) detalhes via **Get Album** ([Spotify para Desenvolvedores][4])

> Estratégia recomendada:

* Se veio URL → extrai ID direto (menos ambiguidade).
* Se veio texto → usa **Search** (type=album) e escolhe o melhor match pelo nome + artista + ano. ([Spotify para Desenvolvedores][5])
* Você quer “álbum principal”: então ignore resultados com “Deluxe”, “Remaster”, “Anniversary”, etc (regra por palavras-chave).

### 3) Coletor de Track Ratings (AOTY side)

Aqui você implementa (ou pluga) uma forma de obter:

* URL do álbum no AOTY
* para cada faixa: `track_title -> score`

**Ponto crítico:** nem todo álbum tem essa granularidade; e o AOTY tem histórico de “Track Ratings” como feature (há changelog falando disso). ([albumoftheyear.org][2])
E há relatos de que “Rate Tracks” pode depender de conta/tempo, o que sugere que nem tudo é acessível do mesmo jeito para todo mundo. ([Reddit][6])

**Como estruturar para não ficar refém:**

* **Camada AOTYAdapter** com estas funções:

  * `find_album_page(artist, album, year?) -> url | None`
  * `get_track_scores(url) -> dict[normalized_title] = score | None`
* Se `get_track_scores()` não encontrar scores → retorna `None` e o pipeline **descarta** (sua regra #6).

**Boas práticas**

* Cache local de resultados AOTY por álbum (evita bater no site toda hora).
* Rate-limit agressivo (ex: 1 req/segundo, e no máximo X páginas por execução).
* Logs bons (“não achei scores”, “álbum não encontrado”, “bloqueado/erro”).

### 4) Motor de Matching (Track AOTY ↔ Track Spotify)

Esse é o “coração” pra evitar erros.

**Problema real:** nomes podem divergir:

* “Track (feat. X)” vs “Track”
* pontuação, acentos, “- Remastered”, “Radio Edit”
* “Intro”/“Interlude” etc.

**Estratégia**

* Normalização:

  * lower, remover pontuação, remover “(feat…)”, remover “- remaster(ed)”
  * remover artigos, espaços duplicados
* Matching em 2 passes:

  1. match exato após normalizar
  2. match “fuzzy” leve (por exemplo, similaridade acima de um limite)
* Quando houver ambiguidade (duas faixas batendo), escolha:

  * a que tem **duração** mais próxima (se você buscar track details), ou
  * a que aparece na mesma ordem do álbum

### 5) Filtro e Inserção (Spotify playlist)

**Filtro**:

* pega dict de scores por faixa
* seleciona `score > 90`
* mapeia para Spotify track URIs

**Evitar duplicação**

* Antes de adicionar, busque os itens já existentes na playlist e mantenha um set de URIs.
* Só adiciona URIs ainda não presentes.

**Endpoints / autorização**

* Você vai precisar de OAuth e scopes.
* Para playlist pública: `playlist-modify-public` (e opcionalmente `playlist-modify-private` se quiser flexibilidade). ([Spotify para Desenvolvedores][7])
* Pra não pedir login toda hora: usar **Authorization Code** e persistir **refresh token** (token curto + refresh longo). ([Spotify para Desenvolvedores][8])

---

## Persistência (estado local)

Use SQLite (simples e robusto):

Tabelas sugeridas:

* `albums_queue` (input original, spotify_album_id, status)
* `aoty_album_cache` (chave normalizada, aoty_url, fetched_at, has_track_scores bool)
* `aoty_track_scores` (aoty_url, track_norm, score, track_display_name)
* `playlist_added_tracks` (spotify_track_uri, added_at, source_album_id)

Isso dá:

* reprocessamento barato
* histórico do que entrou
* “não duplicar” garantido mesmo se mudar playlist/rodar várias vezes

---

## Fluxo de execução (pipeline)

1. **Resolve álbum no Spotify** (ID + tracks)
2. **Resolve álbum no AOTY** (URL)
3. **Extrai track scores**

   * se não existir → **DESCARTA**
4. **Match score ↔ faixa Spotify**
5. **Filtra > 90**
6. **Remove duplicados**
7. **Add Items to Playlist** ([Spotify para Desenvolvedores][7])
8. Atualiza SQLite + log final

---

## MVP (mínimo viável)

Pra você já ver funcionando rápido:

1. Autenticar Spotify e criar/selecionar playlist
2. Receber **URL do álbum no Spotify** (pra evitar ambiguidades no início)
3. Implementar AOTYAdapter bem simples (1 álbum por vez + cache)
4. Matching por normalização + fallback manual (se não bater, loga)
5. Adicionar apenas URIs > 90

Depois você melhora:

* entrada por “artista - álbum”
* fuzzy matching
* fila de álbuns
* relatórios

---

## Riscos e como mitigar

* **AOTY sem API oficial**: pode mudar HTML, bloquear requisições, ou exigir comportamento de navegador. Estruture com adapter + cache + fallback “não adiciona”. ([albumoftheyear.org][2])
* **Rate limit / bloqueio**: mantenha baixa frequência; cache sempre.
* **Matching errado**: comece aceitando só casos “alta confiança”, e logue o resto.

---

Se você curtir, no próximo passo eu te passo:

* um **desenho de pastas** (`src/spotify.py`, `src/aoty.py`, `src/match.py`, `src/db.py`, `cli.py`)
* e a lista exata de **comandos/ações** que o MVP precisa (sem código ainda, só checklist), pra você ir implementando e testando em etapas.

[1]: https://developer.spotify.com/documentation/web-api?utm_source=chatgpt.com "Web API | Spotify for Developers"
[2]: https://www.albumoftheyear.org/changelog/?utm_source=chatgpt.com "Changelog"
[3]: https://developer.spotify.com/documentation/web-api/reference/get-an-albums-tracks?utm_source=chatgpt.com "Get Album Tracks - Web API Reference"
[4]: https://developer.spotify.com/documentation/web-api/reference/get-an-album?utm_source=chatgpt.com "Get Album"
[5]: https://developer.spotify.com/documentation/web-api/reference/search?utm_source=chatgpt.com "Web API Reference | Spotify for Developers"
[6]: https://www.reddit.com/r/Albumoftheyear/comments/1jr7p0y/how_do_i_rate_individual_tracks/?utm_source=chatgpt.com "How do i rate individual tracks? : r/Albumoftheyear"
[7]: https://developer.spotify.com/documentation/web-api/reference/add-tracks-to-playlist?utm_source=chatgpt.com "Add Items to Playlist"
[8]: https://developer.spotify.com/documentation/web-api/concepts/authorization?utm_source=chatgpt.com "Authorization | Spotify for Developers"
