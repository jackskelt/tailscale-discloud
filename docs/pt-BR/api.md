# API REST

[English](../en/api.md) | [README](../../README.pt-BR.md)

A API fica na porta `3000`, a mesma do painel.

Por padrão não há autenticação. Qualquer pessoa na tailnet (ou na VLAN, com `BIND_ADDRESS=0.0.0.0`) pode usar, trocar ou remover o token da API da Discloud salvo. Para restringir o acesso, defina [`PANEL_ALLOWED_IDENTITIES`](./configuration.md#painel-e-acesso).

| Método | Endpoint | Descrição |
| ------ | -------- | --------- |
| GET | `/api/config` | Nomes MagicDNS, endereços IPv4 e IPv6, versão do painel e se o acesso está restrito. |
| GET | `/api/node` | Endereços, estado do backend, expiração da chave, alertas de saúde e situação do exit node. |
| PUT | `/api/node/exit-node` | Liga ou desliga o anúncio do nó como exit node (`{"advertise": true}`). |
| GET | `/api/tunnels` | Lista os túneis. |
| POST | `/api/tunnels` | Cria um túnel (`name`, `local_port`, `target_host`, `target_port` e, se quiser, `enabled`, ligado por padrão, e `service`, o id de um modelo). |
| PUT | `/api/tunnels/:id` | Atualiza um túnel. Só os campos enviados mudam. |
| DELETE | `/api/tunnels/:id` | Para e exclui um túnel. |
| GET | `/api/templates` | Lista os modelos de conexão criados por usuários. |
| POST | `/api/templates` | Cria um modelo (`name`, `default_port`, `icon` e, se quiser, `command` e `url`). |
| PUT | `/api/templates/:id` | Substitui um modelo. |
| DELETE | `/api/templates/:id` | Exclui um modelo. |
| POST | `/api/test` | Testa uma conexão TCP (`{"target_host": "...", "target_port": 5432}`). |
| GET | `/api/report` | Diagnósticos e logs recentes para relatar um problema. Segredos, endereços e nomes são removidos, mas algo pode passar: confira antes de compartilhar. |
| GET | `/api/build` | Commit, hashes e alvo do build em execução. |
| GET | `/api/discloud/status` | Conexão com a Discloud, conta e cluster do painel. |
| PUT, DELETE | `/api/discloud/token` | Salva (`{"token": "..."}`) ou remove o token da API da Discloud. |
| PUT | `/api/discloud/panel` | Define qual app da Discloud é este painel (`{"app_id": "..."}`). |
| PUT | `/api/discloud/apps/:id/hostname` | Define o hostname de VLAN de um app (`{"hostname": "..."}`, vazio para apagar). |
| GET | `/api/discloud/services` | Lista bancos e apps da Discloud. Cache de 60 s; `?refresh=true` ignora o cache, no máximo uma vez a cada 10 s. |
