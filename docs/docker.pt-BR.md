# Dockerfile e imagem de container

[English](./docker.md) | [README](../README.pt-BR.md)

Para atualizar uma instalação, veja [Atualização](../DISCLOUD.pt-BR.md#5-atualização).

## Imagem de container

Todo release é publicado em `ghcr.io/jackskelt/tailscale-discloud` com o conteúdo do `deploy-static.zip`. A tag da imagem é a do release, e `latest` é o release estável mais recente. O `Dockerfile` pode ter uma linha só:

```dockerfile
FROM ghcr.io/jackskelt/tailscale-discloud:v0.3.0
```

A imagem guarda os túneis, os modelos, o token da Discloud e o login do Tailscale em `/home/discloud`. Fora da Discloud, monte um volume nesse caminho.

## Argumentos de build

A Discloud não passa argumentos de build ao seu `Dockerfile`, então altere as linhas `ARG` no começo dele:

| Argumento | Padrão | Descrição |
| --------- | ------ | --------- |
| `BUILD_SOURCE` | `remote` | `remote` baixa o `release.zip` do GitHub Releases. `local` copia `api`, `start.sh` e `public/` do contexto de build. |
| `TUNNEL_MANAGER_VERSION` | `latest` | `latest` (release estável mais recente) ou uma tag como `v0.3.0` ou `v0.4.0-rc.1`. |
| `GITHUB_REPO` | `jackskelt/tailscale-discloud` | Repositório de onde baixar, no formato `dono/nome`. Veja [forks](./releases.pt-BR.md#forks). |
| `ALLOW_UNVERIFIED` | `false` | `true` instala um release sem `SHA256SUMS` (v0.2.1 e anteriores). |

No modo remoto, o download é conferido com o `SHA256SUMS` do release, o que detecta downloads corrompidos ou incompletos. Com Docker, os mesmos valores podem ir em `--build-arg`:

```bash
docker build -t tailscale-discloud .
docker build --build-arg TUNNEL_MANAGER_VERSION=v0.3.0 -t tailscale-discloud .
```

## Configuração da Discloud

Os pacotes de deploy trazem este `discloud.config`:

```
TYPE=bot
NAME=Tailscale
AVATAR=https://tailscale.com/favicon.png
MAIN=Dockerfile
RAM=100
VLAN=true
```
