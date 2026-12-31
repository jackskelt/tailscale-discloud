# API REST

[English](./api.md) | [README](../README.pt-BR.md)

O servidor escuta na porta `3000` e entrega o painel e os endpoints abaixo.

Por padrão não há autenticação. Qualquer pessoa na tailnet (ou na VLAN, com `BIND_ADDRESS=0.0.0.0`) pode usar o token da API da Discloud salvo por estes endpoints, trocá-lo ou removê-lo. Para restringir o acesso, defina [`PANEL_ALLOWED_IDENTITIES`](./configuration.pt-BR.md#painel-e-acesso).

| Método | Endpoint | Descrição |
| ------ | -------- | --------- |
| GET | `/api/config` | Nomes MagicDNS, endereços IPv4 e IPv6, versão do painel e se o acesso está restrito. |
| GET | `/api/node` | Endereços, estado do backend, expiração da chave, alertas de saúde e situação do exit node. |
| PUT | `/api/node/exit-node` | Liga ou desliga o anúncio do nó como exit node (`{"advertise": true}`). |
| GET | `/api/tunnels` | Lista os túneis. |
| POST | `/api/tunnels` | Cria um túnel. |
| PUT | `/api/tunnels/:id` | Atualiza um túnel. |
| DELETE | `/api/tunnels/:id` | Para e exclui um túnel. |
| GET | `/api/templates` | Lista os modelos de conexão criados por usuários. |
| POST | `/api/templates` | Cria um modelo (`name`, `default_port`, `icon` e, se quiser, `command` e `url`). |
| PUT | `/api/templates/:id` | Substitui um modelo. |
| DELETE | `/api/templates/:id` | Exclui um modelo. |
| POST | `/api/test` | Testa uma conexão TCP com um host e porta. |
| GET | `/api/report` | Diagnósticos e logs recentes para relatar um problema. |
| GET | `/api/build` | Commit, hashes e alvo do build em execução. |
| GET | `/api/discloud/status` | Conexão com a Discloud, conta e cluster do painel. |
| PUT, DELETE | `/api/discloud/token` | Salva ou remove o token da API da Discloud. |
| PUT | `/api/discloud/panel` | Define qual app da Discloud é este painel. |
| PUT | `/api/discloud/apps/:id/hostname` | Define o hostname de VLAN de um app. |
| GET | `/api/discloud/services` | Lista bancos e apps da Discloud. Cache de 60 s; `?refresh=true` ignora o cache. |

## Relatório de problema

`GET /api/report` retorna a versão do app, diagnósticos do nó e logs recentes, sem chaves, tokens, links de login, e-mails, endereços e nomes. A remoção é por melhor esforço. O relatório também leva o commit, o SHA-256 do executável e dos arquivos do painel e o alvo do build, para identificar de qual build ele veio.
