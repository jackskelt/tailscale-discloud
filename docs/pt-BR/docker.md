# Dockerfile e imagem de container

[English](../en/docker.md) | [README](../../README.pt-BR.md)

Para atualizar uma instalação, veja [Atualização](../../DISCLOUD.pt-BR.md#5-atualização).

## Imagem de container

Os releases a partir da v0.3.0 são publicados em `ghcr.io/jackskelt/tailscale-discloud`. A tag da imagem é a do release, e `latest` é o release estável mais recente. O `Dockerfile` pode ter uma linha só:

```dockerfile
FROM ghcr.io/jackskelt/tailscale-discloud:v0.3.0
```

A imagem guarda os túneis, os modelos, o token da Discloud e o login do Tailscale em `/home/discloud`. Fora da Discloud, monte um volume nesse caminho.

## Argumentos de build

A Discloud não passa argumentos de build ao seu `Dockerfile`, então altere as linhas `ARG` no começo dele:

| Argumento | Padrão | Descrição |
| --------- | ------ | --------- |
| `BUILD_SOURCE` | `remote` | `remote` baixa o app do GitHub Releases. `local` é usado pelo `deploy-static.zip` e pelo `mise run package`. Mudar só este valor não funciona. |
| `TUNNEL_MANAGER_VERSION` | `latest` | `latest` (release estável mais recente) ou uma tag como `v0.3.0` ou `v0.4.0-rc.1`. |
| `GITHUB_REPO` | `jackskelt/tailscale-discloud` | Repositório de onde baixar, no formato `dono/nome`. Veja [forks](./releases.md#forks). |
| `ALLOW_UNVERIFIED` | `false` | `true` instala um release sem `SHA256SUMS` (v0.2.1 e anteriores), sem verificar o download. |

Com Docker, eles também podem ir em `--build-arg`:

```bash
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
