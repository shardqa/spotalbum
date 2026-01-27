# Teste de Autenticação Spotify

## Como testar

Execute o comando:

```bash
cargo run --example test_auth
```

## O que vai acontecer:

1. O programa vai mostrar uma URL do Spotify
2. Copie e abra essa URL no navegador
3. Autorize o acesso
4. Você será redirecionado para `http://127.0.0.1:8989/callback?code=...`
5. **Copie a URL completa** da barra de endereço (mesmo que dê erro no navegador)
6. Cole no terminal
7. O programa vai testar se consegue obter token e acessar sua conta

## Resultado esperado:

Se funcionar, você verá:
```
✅ TOKEN OBTIDO COM SUCESSO!
🎵 Testando API - Buscando perfil do usuário...
✓ Autenticado como: Seu Nome
🎉 CREDENCIAIS FUNCIONANDO PERFEITAMENTE!
```

## Se der erro:

Possíveis problemas:
- Redirect URI não está configurado no app Spotify (precisa ser exatamente `http://127.0.0.1:8989/callback`)
- Credenciais inválidas
- App Spotify foi desativado

---

**Rode agora para validar suas credenciais!**
