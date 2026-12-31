# Releases e forks

[English](../en/releases.md) | [README](../../README.pt-BR.md)

## Releases

Cada release publica uma [imagem de container](./docker.md#imagem-de-container) e estes arquivos no [GitHub Releases](https://github.com/jackskelt/tailscale-discloud/releases):

| Arquivo | Conteúdo | Uso |
| ------- | -------- | --- |
| `release.zip` | `api`, `start.sh`, `public/` | O app em si, que o modo remoto baixa. |
| `deploy-remote.zip` | `Dockerfile`, `discloud.config` | Pacote de deploy pequeno. O build da imagem baixa o binário do GitHub Releases. |
| `deploy-static.zip` | `Dockerfile` (modo local), `discloud.config`, `api`, `start.sh`, `public/` | Pacote de deploy com o app incluído. Nada é baixado deste repositório. |

## Pré-releases

Uma tag com sufixo, como `v0.4.0-rc.1`, é publicada como pré-release. `latest` nunca a escolhe, por isso o `deploy-remote.zip` dela fixa essa tag. Para instalar uma, veja [atualização](../../DISCLOUD.pt-BR.md#pré-releases).

## Forks

Um fork roda com acesso ao seu token da Discloud e à sua tailnet, então use apenas forks em que você confia. Para instalar um, veja [como usar um fork](../../DISCLOUD.pt-BR.md#6-usando-um-fork).

Para publicar o seu:

1. Mantenha o fork público e habilite o Actions.
2. Ajuste a versão no `Cargo.toml` e envie uma tag igual a ela, como `v0.3.0`.
3. Publique ao menos um release estável, necessário para `latest`. Só com pré-releases, fixe a tag.

A imagem de container do fork é `ghcr.io/dono/nome`, em minúsculas, e começa privada: torne o pacote público uma vez, nas configurações dele no GitHub.
