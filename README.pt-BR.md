<div align="center">
  <img src="images/icon.webp" alt="Tailscale" width="120" />
  <h1>Tailscale Tunnel Manager</h1>
  <p>Um gerenciador de túneis TCP para containers Tailscale, projetado para rodar na <a href="https://discloud.com">Discloud</a>.</p>
  <img src="images/banner.png" alt="Banner" />
</div>

---

## Sobre

Tailscale Tunnel Manager é uma aplicação leve que permite criar, gerenciar e monitorar túneis TCP dentro de um container conectado ao Tailscale. Ele expõe portas locais em um nó Tailscale e encaminha tráfego para hosts e portas arbitrárias usando, tudo gerenciado através de uma interface web e uma API REST.

O principal caso de uso é rodar o gerenciador em um container na Discloud para que serviços implantados junto a ele (bancos de dados, ferramentas internas) se tornem acessíveis pela sua rede Tailscale sem expor nada na internet pública.

## Funcionalidades

- **Painel web** -- Crie, edite, ative/desative e exclua túneis pelo navegador. Inclui temas claro e escuro.
- **Criação guiada** -- Escolha um app ou banco da sua conta Discloud, comece por um modelo ou preencha os campos. A porta no app e a porta no seu computador são separadas, e o túnel pronto vem com comandos e URLs de conexão.
- **Modelos prontos** -- PostgreSQL, MySQL, MariaDB, Redis, Valkey, MongoDB, ClickHouse, app web e TCP genérico, listados em [`web/static/templates.json`](./web/static/templates.json).
- **Modelos personalizados** -- Salve seus próprios modelos de conexão no painel, compartilhados por todos os dispositivos que o abrem. O túnel registra qual modelo usa (`service`). **Sugerir modelo** abre uma issue preenchida no GitHub pedindo que ele vire um modelo pronto.
- **Teste de conexão** -- Teste a alcançabilidade do alvo diretamente pela interface antes ou depois de criar um túnel.
- **Persistência de túneis** -- A configuração dos túneis é salva em disco e restaurada automaticamente ao reiniciar o container. Túneis que falham ao restaurar são desativados em vez de tentar indefinidamente.
- **Internacionalização** -- A interface está disponível em Inglês, Português (BR), Espanhol, Francês, Alemão e Japonês.
- **Binário estaticamente linkado** -- O servidor da API é compilado para `x86_64-unknown-linux-musl`, produzindo um binário totalmente estático. As requisições HTTPS para a Discloud usam os certificados de CA do sistema.

## API REST

O servidor da API escuta na porta `3000` e serve tanto o frontend estático quanto os seguintes endpoints:

| Método | Endpoint | Descrição |
| ------ | ---------------- | ---------------------------------------- |
| GET | `/api/config` | Retorna os nomes MagicDNS do nó, os endereços IPv4 e IPv6, a versão do painel e se o acesso está restrito. |
| GET | `/api/node` | Retorna endereços, estado do backend, expiração da chave, alertas de saúde e status de exit node. |
| PUT | `/api/node/exit-node` | Começa ou para de anunciar este nó como exit node (`{"advertise": true}`). |
| GET | `/api/tunnels` | Lista todos os túneis. |
| POST | `/api/tunnels` | Cria um novo túnel. |
| PUT | `/api/tunnels/:id`| Atualiza um túnel existente. |
| DELETE | `/api/tunnels/:id`| Para e exclui um túnel. |
| GET | `/api/templates` | Lista os templates de conexão criados pelos usuários. |
| POST | `/api/templates` | Cria um template (`name`, `default_port`, `icon` e, opcionalmente, `command` e `url`). |
| PUT | `/api/templates/:id` | Substitui um template. |
| DELETE | `/api/templates/:id` | Exclui um template. |
| POST | `/api/test` | Testa conectividade TCP com um host:porta. |
| GET | `/api/report` | Diagnósticos e logs recentes, com dados sensíveis removidos, para relatar um problema. |
| GET | `/api/build` | Commit, hashes e alvo do build em execução. |
| GET | `/api/discloud/status` | Conexão com a Discloud, conta e cluster do painel. |
| PUT / DELETE | `/api/discloud/token` | Salva ou remove o token da API da Discloud. |
| PUT | `/api/discloud/panel` | Define qual aplicação da Discloud é este painel. |
| PUT | `/api/discloud/apps/:id/hostname` | Define o hostname de VLAN de uma aplicação. |
| GET | `/api/discloud/services` | Lista os bancos de dados e aplicações da Discloud. |

> **Atenção:** o painel não tem autenticação. Qualquer pessoa na tailnet (ou na VLAN, com `BIND_ADDRESS=0.0.0.0`) pode usar o token da API da Discloud salvo através destes endpoints, substituí-lo ou removê-lo. Veja `PANEL_ALLOWED_IDENTITIES` para restringir o painel.

## Relatando um Problema

`GET /api/report` retorna a versão da aplicação, diagnósticos do nó e logs recentes, removendo chaves, tokens, links de login, e-mails, endereços e nomes. Nada é enviado automaticamente: revise o texto e cole em uma [nova issue](https://github.com/jackskelt/tailscale-discloud/issues/new?template=bug_report.yml) (em inglês). A remoção é por melhor esforço, e as issues são públicas. O relatório também leva o commit, o SHA-256 do executável e dos arquivos do painel e o alvo, para identificar de qual build ele veio.

## Variáveis de Ambiente

| Variável | Padrão | Descrição |
| -------------------- | ----------------------- | -------------------------------------------------------- |
| `TAILSCALE_AUTHKEY` | *(opcional)* | Chave de autenticação do Tailscale usada para entrar na tailnet. Sem ela, um link de login aparece nos logs. |
| `TAILSCALE_HOSTNAME` | `tailscale-discloud` | Hostname que o nó usará na tailnet. |
| `TAILSCALE_ADVERTISE_EXIT_NODE` | *(opcional)* | `true` ou `false` para anunciar (ou deixar de anunciar) o nó como exit node a cada inicialização. Ainda é preciso aprovar no console de administração. As ACLs/grants da tailnet também precisam dar ao dispositivo cliente acesso a `autogroup:internet`, senão o cliente informa que o nó "is not advertising an exit node". Sem definir, mantém a configuração salva. |
| `TAILSCALE_ADVERTISE_TAGS` | *(opcional)* | Tags separadas por vírgula a anunciar a cada inicialização, ex.: `tag:server,tag:prod`. A política da tailnet precisa permiti-las. Sem definir, mantém a configuração salva. |
| `BIND_ADDRESS` | `127.0.0.1` | Endereço em que o painel e os túneis escutam. O padrão é acessível apenas pela tailnet; use `0.0.0.0` para liberar também para apps da mesma VLAN. |
| `ALLOWED_HOSTS` | *(opcional)* | Nomes de host separados por vírgula, sem porta, que também podem ser usados para abrir o painel. Endereços IP, `localhost` e os nomes MagicDNS do nó são sempre aceitos; outros nomes são rejeitados para evitar DNS rebinding. |
| `PANEL_ALLOWED_IDENTITIES` | *(opcional)* | Logins e tags do Tailscale, separados por vírgula, que podem usar o painel e sua API, ex.: `alice@example.com,tag:admin`. Um dispositivo com tag não tem login pessoal, então liste uma das tags dele. Quando definida, quem não estiver na lista ou não puder ser identificado é recusado, inclusive conexões pela VLAN. Os túneis não são afetados. Sem a variável, o painel fica aberto. |
| `TAILSCALE_STATE` | `/home/discloud/tailscale.state` | Caminho para o arquivo de estado do Tailscale. |
| `TUNNELS_PATH` | `/home/discloud/tunnels.json` | Caminho para o arquivo de persistência dos túneis. |
| `TEMPLATES_PATH` | `templates.json` ao lado de `TUNNELS_PATH` | Arquivo com os templates de conexão criados pelos usuários. |
| `DISCLOUD_TOKEN` | *(opcional)* | Token da API da Discloud usado para listar seus bancos de dados e aplicações. Um token salvo pelo painel tem prioridade. |
| `DISCLOUD_SETTINGS_PATH` | `discloud.json` ao lado de `TUNNELS_PATH` | Arquivo com o token da Discloud, a aplicação do painel e os hostnames das aplicações (modo `0600`). |
| `DISCLOUD_API_URL` | `https://api.discloud.app/v2` | URL base da API da Discloud. |
| `RUST_LOG` | `info` | Nível de log (`trace`, `debug`, `info`, `warn`, `error` ou `off`) do gerenciador, ou uma diretiva de filtro completa do `tracing`. |

## Produção

### GitHub Releases

Cada push com tag (`v*`) aciona o workflow de release. Ele compila o binário da API para `x86_64-unknown-linux-musl` e envia três arquivos e seus checksums para o GitHub Releases:

| Arquivo | Conteúdo | Caso de uso |
| ------- | -------- | ----------- |
| `release.zip` | `api`, `start.sh`, `public/` | Artefatos brutos de build sem arquivos Docker ou Discloud. |
| `deploy-remote.zip` | `Dockerfile`, `discloud.config` | Pacote de deploy leve. O container baixa o binário do GitHub Releases durante o build. |
| `deploy-static.zip` | `Dockerfile` (modificado para modo local), `discloud.config`, `api`, `start.sh`, `public/` | Pacote de deploy completo. Nenhum acesso ao GitHub é necessário durante o build do Docker. |
| `SHA256SUMS`, `public.sha256sums` | Checksums do binário, dos pacotes e de cada arquivo do painel | Para comparar os hashes de um relatório com um release. |

### Dockerfile

O `Dockerfile` suporta dois modos de build controlados pelo argumento `BUILD_SOURCE`:

| `BUILD_SOURCE` | Comportamento |
| -------------- | ------------- |
| `remote` (padrao) | Baixa o `release.zip` do GitHub Releases. Nenhum arquivo local além do próprio Dockerfile é necessário. |
| `local` | Usa `api`, `start.sh` e `public/` do contexto de build via `COPY`. |

**Modo remoto** (padrão):

```bash
docker build -t tailscale-discloud .
```

Fixar uma versão específica ou apontar para outro repositório:

```bash
docker build --build-arg TUNNEL_MANAGER_VERSION=v0.1.0 -t tailscale-discloud .
docker build --build-arg GITHUB_REPO=seu-usuario/seu-fork -t tailscale-discloud .
```

**Modo local** (requer `api`, `start.sh` e `public/` no contexto de build):

```bash
docker build --build-arg BUILD_SOURCE=local -t tailscale-discloud .
```

A task `mise run package` produz automaticamente um diretório `dist/` com um Dockerfile modificado que usa o modo local por padrão.

### Deploy na Discloud

A forma mais fácil de fazer deploy é usar o **template oficial da Discloud**. Acesse a [página do template Tailscale](https://discloud.com/templates/tailscale-discloud), clique em **Hospedar Agora**, configure as opções e faça o deploy em poucos cliques.

Alternativamente, você pode baixar um dos zips prontos na página de [GitHub Releases](https://github.com/jackskelt/tailscale-discloud/releases) e enviar manualmente pelo painel ou CLI da Discloud:

- **`deploy-remote.zip`** -- Contém apenas o `Dockerfile` e o `discloud.config`. O container baixa o binário do GitHub Releases durante o build.
- **`deploy-static.zip`** -- Contém o binário compilado, entrypoint, arquivos estáticos, `Dockerfile` e `discloud.config`.

Para builds de desenvolvimento local, use `mise run zip` para produzir um zip completo equivalente a partir do seu próprio código-fonte.

```
TYPE=bot
NAME=Tailscale
AVATAR=https://tailscale.com/favicon.png
MAIN=Dockerfile
RAM=100
VLAN=true
```

Leia [DISCLOUD.pt-BR.md](./DISCLOUD.pt-BR.md) para instruções detalhadas de deploy.

## Desenvolvimento

O desenvolvimento local usa o [mise](https://mise.jdx.dev) para gerenciar as toolchains do Rust e do Node.js e rodar as tasks do projeto.

### Pre-requisitos

- [mise](https://mise.jdx.dev) instalado e ativado no seu shell.
- Um linker C capaz de compilar para musl (`musl-tools` no Debian/Ubuntu).

Instalar dependências:

```bash
mise install
```

### Tasks Disponíveis

| Comando | Descrição |
| ---------------- | ----------------------------------------------------------- |
| `mise run build` | Compila o binário da API para `x86_64-unknown-linux-musl`. |
| `mise run web` | Verifica os tipos do frontend e o compila de `web/` para `public/`. |
| `mise run web-dev` | Serve o frontend com hot reload, enviando `/api` para um painel na porta `3000`. |
| `mise run package` | Roda `build` e `web`, depois monta um diretório `dist/` com o Dockerfile, binário, entrypoint, arquivos estáticos e config da Discloud. |
| `mise run zip` | Roda `package`, depois cria `dist/release.zip` pronto para deploy. |
| `mise run clean` | Remove o diretório `dist/` e todos os artefatos de build do Cargo. |

O diretório `dist/` espelha a estrutura esperada pela Discloud:
```
dist/
  Dockerfile
  discloud.config
  api
  start.sh
  public/
```

### Adicionando um Modelo Pronto

Adicione um objeto em [`web/static/templates.json`](./web/static/templates.json) e rode `mise run web`:

```json
{ "id": "nats", "name": "NATS", "default_port": 4222, "icon": "tcp", "command": "nats -s nats://{host}:{port} server check", "url": "nats://{host}:{port}" }
```

`command` e `url` podem ficar vazios e aceitam `{host}`, `{port}`, `{user}` e `{database}`. `icon` é uma chave de `web/src/components/EngineIcon.svelte`, e `default_port` igual a `0` significa qualquer porta.

### Fluxo de Trabalho

1. Faça alterações no codigo Rust em `src/` ou no frontend (Svelte, TypeScript) em `web/`.
2. Rode `mise run package` para compilar e montar tudo em `dist/`.
3. Rode `mise run zip` para produzir um zip pronto para deploy.
4. Envie `dist/release.zip` para a Discloud para testar.

`public/` guarda o frontend compilado que o servidor entrega. Ela não fica no repositório: `mise run web` a cria, e o workflow de release compila a dele.

## Licença

Este projeto é licenciado sob a [GNU General Public License v2.0](LICENSE). Você é livre para usar, modificar e redistribuir este software, desde que todos os trabalhos derivados permaneçam open-source sob a mesma licença e deem os devidos créditos ao autor original.

## Aviso Legal
Este projeto não é afiliado, endossado ou associado a Tailscale Inc. ou a marca Tailscale de nenhuma forma. "Tailscale" é uma marca registrada da Tailscale Inc.
