# Visão - SpotAlbum

## Problema

- Descoberta musical é limitada por algoritmos (bolha)
- AOTY tem track ratings granulares, mas sem integração Spotify
- Processo manual é trabalhoso (5-10min por álbum)

## Solução

Automação: AOTY (scores > 90) → SpotAlbum → Spotify (playlist curada)

## Filosofia

**Curadoria humana + Automação = Descoberta de qualidade**

- Filtro agressivo (>90) = apenas o melhor
- Transparente: você vê o que entra e por quê
- Local: roda na sua máquina, dados são seus
- Simples: CLI direto, sem interfaces complicadas

## Escopo MVP

✅ Entrada manual (URLs)  
✅ Matching exato (normalização)  
✅ Um álbum por vez  
✅ Deduplicação via DB  

⏳ Busca automática AOTY  
⏳ Fuzzy matching  
⏳ Batch processing  
⏳ Interface web  

## Métricas de sucesso

- Taxa de matching > 85%
- Zero duplicações
- < 10s por álbum (com cache)
- Playlist com 500+ faixas descobertas
