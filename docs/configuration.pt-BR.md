# Configuração

[English](./configuration.md) | [README](../README.pt-BR.md)

O app lê estas variáveis de ambiente ao iniciar. Na Discloud, defina-as nas [variáveis de ambiente](https://docs.discloud.com/platform-features/environment-variables) do app e faça rebuild, ou adicione linhas `ENV` ao `Dockerfile` e faça o deploy de novo.

As variáveis `TAILSCALE_*`, exceto `TAILSCALE_SOCKET` e `TAILSCALE_STATE`, só têm efeito quando o próprio app inicia o `tailscaled`, como na imagem Docker.

## Tailscale

| Variável | Padrão | Descrição |
| -------- | ------ | --------- |
| `TAILSCALE_AUTHKEY` | sem valor | Chave de autenticação usada para entrar na tailnet. Sem ela, um link de login aparece nos logs. |
| `TAILSCALE_HOSTNAME` | `tailscale-discloud` | Nome do nó na tailnet. |
| `TAILSCALE_ADVERTISE_EXIT_NODE` | sem valor | `true` ou `false` liga ou desliga o anúncio de exit node a cada início. Sem valor, mantém a configuração salva. |
| `TAILSCALE_ADVERTISE_TAGS` | sem valor | Tags separadas por vírgula anunciadas a cada início, como `tag:server,tag:prod`. A política da tailnet precisa permiti-las. Sem valor, mantém a configuração salva. |
| `TAILSCALE_SOCKET` | `/var/run/tailscale/tailscaled.sock` | Socket da LocalAPI do `tailscaled`. |
| `TAILSCALE_STATE` | `/home/discloud/tailscale.state` | Arquivo de estado do Tailscale. |

Um exit node também precisa ser aprovado no console de administração do Tailscale. A ACL ou os grants da tailnet precisam dar ao dispositivo cliente acesso a `autogroup:internet`, senão o cliente informa que o nó "is not advertising an exit node". Você também pode ligar o exit node no painel, em Ajustes.

## Painel e acesso

| Variável | Padrão | Descrição |
| -------- | ------ | --------- |
| `BIND_ADDRESS` | `127.0.0.1` | Endereço em que o painel e os túneis escutam. O padrão só é acessível pela tailnet. `0.0.0.0` libera também para apps da mesma VLAN. |
| `ALLOWED_HOSTS` | sem valor | Nomes de host separados por vírgula, sem porta, que também podem abrir o painel. Endereços IP, `localhost` e os nomes MagicDNS do nó são sempre aceitos. Outros nomes são recusados para evitar DNS rebinding. |
| `PANEL_ALLOWED_IDENTITIES` | sem valor | Logins e tags do Tailscale, separados por vírgula, que podem usar o painel e a API, como `alice@example.com,tag:admin`. |

Sem `PANEL_ALLOWED_IDENTITIES`, o painel não tem autenticação. Com ela, quem não estiver na lista ou não puder ser identificado é recusado, inclusive conexões vindas da VLAN. Os túneis não são afetados. Um dispositivo com tag não tem login pessoal, então liste uma das tags dele. Veja [como restringir o painel](../DISCLOUD.pt-BR.md#26-restringir-quem-pode-abrir-o-painel-opcional).

## Arquivos e Discloud

| Variável | Padrão | Descrição |
| -------- | ------ | --------- |
| `TUNNELS_PATH` | `./tunnels.json` | Túneis salvos. A imagem Docker define `/home/discloud/tunnels.json`. |
| `TEMPLATES_PATH` | `templates.json` ao lado de `TUNNELS_PATH` | Seus próprios modelos de conexão. |
| `DISCLOUD_SETTINGS_PATH` | `discloud.json` ao lado de `TUNNELS_PATH` | Token da Discloud, app do painel e hostnames dos apps (modo `0600`). |
| `DISCLOUD_TOKEN` | sem valor | Token da API da Discloud usado para listar seus bancos e apps. Um token salvo no painel tem prioridade. |
| `DISCLOUD_API_URL` | `https://api.discloud.app/v2` | URL base da API da Discloud. |

## Logs

| Variável | Padrão | Descrição |
| -------- | ------ | --------- |
| `RUST_LOG` | `info` | `trace`, `debug`, `info`, `warn`, `error` ou `off`, ou uma diretiva de filtro completa do `tracing`. |
