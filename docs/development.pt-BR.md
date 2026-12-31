# Desenvolvimento

[English](./development.md) | [README](../README.pt-BR.md)

O servidor é escrito em Rust (`src/`) e o painel em Svelte e TypeScript (`web/`).

## Preparação

Você precisa do [mise](https://mise.jdx.dev), instalado e ativado no seu shell, e de um linker C que compile para musl (`musl-tools` no Debian e no Ubuntu). Depois instale as toolchains:

```bash
mise install
```

Para trabalhar no servidor, `cargo build` basta. Sem `--prod` ele não inicia o `tailscaled` e usa o que estiver em `TAILSCALE_SOCKET`. Rode a partir da raiz do repositório, depois que `mise run web` tiver criado a `public/` com o painel. A `public/` não fica no repositório.

## Tasks

| Comando | Descrição |
| ------- | --------- |
| `mise run build` | Compila o servidor para `x86_64-unknown-linux-musl`, como binário estático. |
| `mise run web` | Verifica os tipos do painel e o compila de `web/` para `public/`. |
| `mise run web-dev` | Serve o painel com hot reload, enviando `/api` para um servidor na porta `3000`. |
| `mise run package` | Roda `build` e `web`, depois monta `dist/` com o `Dockerfile`, `discloud.config`, `api`, `start.sh` e `public/`. |
| `mise run zip` | Roda `package` e cria `dist/release.zip`, que você pode enviar à Discloud para testar. |
| `mise run clean` | Remove `dist/` e a saída de build do Cargo. |

## Verificações

Pull requests rodam estas, além de uma revisão das dependências alteradas em busca de vulnerabilidades conhecidas de severidade alta:

```bash
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
mise run web   # verifica tipos e compila
(cd web && npm test)   # roda os testes do frontend
```

Textos da interface vão em todos os idiomas de `web/static/i18n`.

## Adicionar um modelo pronto

Adicione um objeto em [`web/static/templates.json`](../web/static/templates.json) e rode `mise run web`:

```json
{ "id": "nats", "name": "NATS", "default_port": 4222, "icon": "tcp", "command": "nats -s nats://{host}:{port} server check", "url": "nats://{host}:{port}" }
```

`command` e `url` podem ficar vazios e aceitam `{host}`, `{port}`, `{user}` e `{database}`. `icon` é uma chave de `web/src/components/EngineIcon.svelte`, e `default_port` igual a `0` significa qualquer porta.
