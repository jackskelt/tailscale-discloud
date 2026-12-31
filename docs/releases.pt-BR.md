# Releases e forks

[English](./releases.md) | [README](../README.pt-BR.md)

## Releases

O push de uma tag `v*` igual à versão do `Cargo.toml` aciona o workflow de release. Ele publica uma [imagem de container](./docker.pt-BR.md#imagem-de-container) e estes arquivos no [GitHub Releases](https://github.com/jackskelt/tailscale-discloud/releases):

| Arquivo | Conteúdo | Uso |
| ------- | -------- | --- |
| `release.zip` | `api`, `start.sh`, `public/` | O resultado do build, sem arquivos do Docker ou da Discloud. |
| `deploy-remote.zip` | `Dockerfile`, `discloud.config` | Pacote de deploy pequeno. O build da imagem baixa o binário do GitHub Releases. |
| `deploy-static.zip` | `Dockerfile` (modo local), `discloud.config`, `api`, `start.sh`, `public/` | Pacote de deploy com o app incluído. Nada é baixado deste repositório. |
| `SHA256SUMS`, `public.sha256sums` | Checksums do binário, dos pacotes e de cada arquivo do painel | Para comparar os hashes de um relatório com um release. |

## Pré-releases

Uma tag com sufixo, como `v0.4.0-rc.1`, é publicada como pré-release. Ela nunca é a "latest", por isso o `deploy-remote.zip` dela fixa essa tag. Um painel com uma pré-release mostra o selo "beta" e é avisado quando a versão final sai. Para instalar uma, veja [atualização](../DISCLOUD.pt-BR.md#pré-releases).

## Forks

Um fork roda com acesso ao seu token da Discloud e à sua tailnet, então use apenas forks em que você confia. Para instalar um, veja [como usar um fork](../DISCLOUD.pt-BR.md#6-usando-um-fork).

Para publicar o seu:

1. Mantenha o fork público e habilite o Actions.
2. Ajuste a versão no `Cargo.toml` e envie uma tag igual a ela, como `v0.3.0`.
3. Publique ao menos um release estável, necessário para `latest`. Só com pré-releases, fixe a tag.

Os pacotes e o aviso de atualização do release de um fork apontam para o fork. A imagem de container dele é `ghcr.io/dono/nome`, em minúsculas, e começa privada: torne o pacote público uma vez, nas configurações dele no GitHub.
