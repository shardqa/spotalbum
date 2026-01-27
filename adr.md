# Architecture Decision Records

## ADR-001: Rust como linguagem

**Decisão:** Usar Rust  
**Razão:** Performance + type safety + async/await nativo + ecossistema HTTP/scraping maduro  
**Alternativas:** Python (prototipagem rápida, mas performance inferior)

---

## ADR-002: SQLite

**Decisão:** SQLite para cache + histórico  
**Razão:** Zero config, file-based, ACID, suficiente para uso local  
**Alternativas:** PostgreSQL (over-engineering para MVP)

---

## ADR-003: Scraping AOTY

**Decisão:** Web scraping com reqwest + scraper  
**Razão:** AOTY não tem API oficial  
**Mitigações:** Rate limiting (2s), cache permanente, adapter isolado

---

## ADR-004: CLI (não web)

**Decisão:** CLI no MVP, web depois  
**Razão:** Foco no problema core, desenvolvimento mais rápido

---

## ADR-005: URLs manuais (MVP)

**Decisão:** Usuário fornece URL AOTY manualmente  
**Razão:** Elimina ambiguidade, evita scraping de busca  
**Futuro:** Busca automática fase 2

---

## ADR-006: Matching exato (MVP)

**Decisão:** Normalização + matching exato (sem fuzzy)  
**Razão:** Suficiente para 85%+ casos, simples  
**Futuro:** Fuzzy matching como fallback

---

## ADR-007: Cache permanente

**Decisão:** Scores não expiram  
**Razão:** Scores raramente mudam, reduz requests

---

## ADR-008: Threshold fixo 90

**Decisão:** Hard-coded `> 90`  
**Razão:** Simplicidade MVP  
**Futuro:** Flag `--min-score` se houver demanda

---

## ADR-009: Usar credenciais antigas existentes

**Data:** 2026-01-27  
**Decisão:** Usar app Spotify existente do usuário ao invés de criar novo  
**Contexto:** Spotify desabilitou criação de novos apps ("New integrations on hold")  
**Razão:** App antigo (Client ID: 2f52950a4e...) foi testado e está 100% funcional  
**Validação:** `cargo run --example test_auth` obteve token e acessou API com sucesso  
**Consequências:**  
- ✅ Não precisa esperar Spotify liberar novos apps  
- ✅ Pode desenvolver normalmente  
- ⚠️ Redirect URI fixo: `http://127.0.0.1:8989/login`  
- ⚠️ Se credentials vazarem, precisaria criar novo app (atualmente impossível)
