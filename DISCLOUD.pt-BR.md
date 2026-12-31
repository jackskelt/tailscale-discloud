<div align="center">
  <img src="https://github.com/jackskelt/tailscale-discloud/blob/main/images/icon.webp?raw=true" alt="Tailscale" width="120" />
  <h1>Tailscale Tunnel Manager</h1>
  <p>Túneis TCP do seu computador para apps e bancos na <a href="https://discloud.com">Discloud</a>, pelo Tailscale.</p>
  <p><a href="https://github.com/jackskelt/tailscale-discloud">Ver no GitHub</a></p>
  <p><a href="https://github.com/jackskelt/tailscale-discloud/blob/main/DISCLOUD.md">English version</a></p>
</div>

<table>
  <tr>
    <td width="50%">
      <img src="https://github.com/jackskelt/tailscale-discloud/blob/main/images/banner.png?raw=true" alt="Painel web do Tailscale Tunnel Manager" width="100%" />
    </td>
    <td width="50%">
      <img src="https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tailscale-diagram.png?raw=true" alt="Como o seu computador se conecta aos serviços na Discloud através da rede Tailscale" width="100%" />
    </td>
  </tr>
</table>

---

## Sobre

Tailscale Tunnel Manager é um painel web que roda em um container com Tailscale na Discloud. Cada túnel encaminha uma porta TCP do painel para um app ou banco na rede privada da Discloud, então você o acessa do seu computador sem expô-lo na internet. A interface está em inglês, português (BR), espanhol, francês, alemão e japonês.

## O que você precisa

- Plano Diamond ou superior na Discloud, exigido pela [rede privada (VLAN)](https://docs.discloud.com/platform-features/vlan), pelos [bancos de dados gerenciados](https://docs.discloud.com/platform-features/databases) e pelos [Projetos](https://docs.discloud.com/platform-features/projects). Na VLAN, o que conta é o plano do dono do app ou do banco.
- Os apps e bancos que você quer acessar no mesmo cluster do painel. Estar na mesma conta não basta. Veja [o app está em outro cluster](#o-app-está-em-outro-cluster).
- Um computador em que você possa instalar o Tailscale.

## Deploy

### Sumário

1. [Configurando o Tailscale](#1-configurando-o-tailscale)
   1. [Criar uma conta no Tailscale](#11-criar-uma-conta-no-tailscale)
   2. [Instalar o cliente Tailscale](#12-instalar-o-cliente-tailscale)
   3. [Conectar e verificar](#13-conectar-e-verificar)
2. [Deploy na Discloud](#2-deploy-na-discloud)
   1. [Hospedando na Discloud](#21-hospedando-na-discloud)
      - [Opção A: Usando o template da Discloud (Recomendado)](#opção-a-usando-o-template-da-discloud-recomendado)
      - [Opção B: Usando o zip do repositório](#opção-b-usando-o-zip-do-repositório)
   2. [Encontrar o link de login do Tailscale](#22-encontrar-o-link-de-login-do-tailscale)
   3. [Autorizar o nó](#23-autorizar-o-nó)
   4. [Verificar a máquina no Tailscale](#24-verificar-a-máquina-no-tailscale)
   5. [Acessar o painel web](#25-acessar-o-painel-web)
   6. [Restringir quem pode abrir o painel](#26-restringir-quem-pode-abrir-o-painel-opcional)
   7. [Conectar sua conta Discloud](#27-conectar-sua-conta-discloud-opcional)
3. [Utilização - Criando seu primeiro túnel](#3-utilização---criando-seu-primeiro-túnel)
   1. [Criar um banco MySQL](#31-criar-um-banco-mysql)
   2. [Encontrar a conexão privada](#32-encontrar-a-conexão-privada)
   3. [Criar um novo túnel](#33-criar-um-novo-túnel)
   4. [Conferir se o túnel está funcionando](#34-conferir-se-o-túnel-está-funcionando)
   5. [Pegar o endereço](#35-pegar-o-endereço)
   6. [Conectar do seu computador](#36-conectar-do-seu-computador)
   7. [Túneis para apps: definir o hostname na VLAN](#37-túneis-para-apps-definir-o-hostname-na-vlan)
4. [Solução de problemas](#4-solução-de-problemas)
5. [Atualização](#5-atualização)
6. [Usando um fork](#6-usando-um-fork)

---

### 1. Configurando o Tailscale

#### 1.1 Criar uma conta no Tailscale

Crie uma conta gratuita em [tailscale.com](https://tailscale.com). Dá para se cadastrar com Google, Microsoft, GitHub ou outro provedor de identidade.

![Página de cadastro do Tailscale mostrando os provedores de identidade disponíveis](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tailscale-signup.png?raw=true)

#### 1.2 Instalar o cliente Tailscale

Instale o [cliente Tailscale](https://tailscale.com/download) no computador que vai acessar os túneis. Há versões para Windows, macOS, Linux, iOS e Android.

![Página de download do Tailscale mostrando clientes para diferentes plataformas](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tailscale-download.png?raw=true)

#### 1.3 Conectar e verificar

Abra o cliente e entre com a conta do passo 1.1. Seu computador deve aparecer no console de administração do Tailscale em [https://login.tailscale.com/admin/machines](https://login.tailscale.com/admin/machines).

![Console de administração do Tailscale mostrando a máquina local listada em Machines](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tailscale-machines-local.png?raw=true)

---

### 2. Deploy na Discloud

#### 2.1 Hospedando na Discloud

Use o template da Discloud (Opção A) ou envie um zip do GitHub Releases (Opção B).

---

##### Opção A: Usando o template da Discloud (Recomendado)

Acesse a [página do template do Tailscale](https://discloud.com/templates/tailscale-discloud) na Discloud e clique em **Hospedar agora**.

![Página do template Tailscale + Painel com o botão Hospedar agora destacado](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-template.png?raw=true)

Na janela que abre, defina o **Nome do App** e a RAM e faça o deploy. Dois campos importam para este guia:

- `TAILSCALE_HOSTNAME` é o nome do painel na sua tailnet. Este guia considera o padrão, `tailscale-discloud`. Se você mudar, use o seu onde aparecer `tailscale-discloud`.
- **Projeto** (opcional) decide em qual cluster o app fica. O painel e os bancos que você quer acessar precisam estar no mesmo cluster. Escolha agora: um app em Dockerfile, como o painel, não pode ser movido para um Projeto depois.

![Janela de configuração do template com os campos TAILSCALE_HOSTNAME e Projeto destacados](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-template-config.png?raw=true)

Após o deploy, prossiga para o [passo 2.2](#22-encontrar-o-link-de-login-do-tailscale).

---

##### Opção B: Usando o zip do repositório

<details>
<summary>Ver os passos do deploy por zip</summary>

##### B.1 Baixar o zip de deploy

Baixe um destes no [GitHub Releases](https://github.com/jackskelt/tailscale-discloud/releases). Os passos seguintes são iguais para os dois.

- `deploy-remote.zip` tem só o `Dockerfile` e o `discloud.config`. O build da imagem baixa o app do GitHub.
- `deploy-static.zip` já inclui o app, então o build não baixa nada deste repositório.

> Para atualizar depois, veja [Atualização](#5-atualização).

##### B.2 Acessar a dashboard da Discloud

Faça login na dashboard da Discloud em [https://discloud.com/dashboard](https://discloud.com/dashboard) e clique em **Nova aplicação**.

![Topo da dashboard da Discloud com o botão Nova aplicação destacado](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-dashboard.png?raw=true)

##### B.3 Fazer upload do zip

Em **Tipo de deploy**, deixe **Upload ZIP** selecionado e envie o zip que você baixou no passo B.1. Em **Projeto** (opcional), escolha o projeto se quiser o painel no cluster dele. O painel e os bancos que você quer acessar precisam estar no mesmo cluster. Escolha agora: um app em Dockerfile, como o painel, não pode ser movido para um Projeto depois.

![Tela de nova aplicação com Upload ZIP selecionado e o seletor de Projeto](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-upload.png?raw=true)

##### B.4 Verificar se a VLAN está ativa na Discloud

O `discloud.config` do zip já liga a VLAN, que permite ao painel alcançar seus apps e bancos. Para conferir, abra `https://discloud.com/dashboard/app/<id>/settings` e veja o card **Rede Privada (VLAN)**.

![Card Rede Privada (VLAN) com a chave ligada](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-vlan-enable.png?raw=true)

Após concluir esses passos, prossiga para o [passo 2.2](#22-encontrar-o-link-de-login-do-tailscale).

</details>

---

#### 2.2 Encontrar o link de login do Tailscale

Abra o app na dashboard da Discloud, entre em **Logs** e espere aparecer um quadro como este. Isso só é feito na primeira inicialização.

```
┌─────────────────────────────────────────────────┐
│ To authenticate, visit:                         │
│   https://login.tailscale.com/a/XXXXXXXXXX      │
└─────────────────────────────────────────────────┘
```

![Logs da Discloud mostrando o quadro com o link de login do Tailscale](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-logs-tailscale-url.png?raw=true)

#### 2.3 Autorizar o nó

Abra o link no navegador, entre com sua conta do Tailscale e aprove a conexão.

![Página de autorização do Tailscale pedindo para aprovar o novo nó](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tailscale-authorize-node.png?raw=true)

#### 2.4 Verificar a máquina no Tailscale

Em [Machines](https://login.tailscale.com/admin/machines), confira se há uma nova máquina chamada `tailscale-discloud`. Depois escolha "Disable Key Expiry" no menu dessa máquina, ou o painel para de funcionar quando a chave do Tailscale expirar (por padrão, após 180 dias).

![Console de administração do Tailscale mostrando a máquina tailscale-discloud na lista de Machines](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tailscale-machines-discloud.png?raw=true)

#### 2.5 Acessar o painel web

No seu computador, com o Tailscale conectado, abra:

```
http://tailscale-discloud:3000
```

Você deve ver o painel, ainda sem túneis. Se ele não abrir, veja a [solução de problemas](#o-painel-não-abre-no-navegador).

#### 2.6 Restringir quem pode abrir o painel (opcional)

Por padrão, o painel não tem autenticação: qualquer pessoa na sua tailnet pode abri-lo. Para limitar o acesso a alguns usuários ou tags do Tailscale, abra `https://discloud.com/dashboard/app/<id>/env`, clique em **Adicionar**, crie a [variável de ambiente](https://docs.discloud.com/platform-features/environment-variables) `PANEL_ALLOWED_IDENTITIES` e faça rebuild. Por exemplo:

```
PANEL_ALLOWED_IDENTITIES=alice@example.com,tag:admin
```

![Página de variáveis do app na Discloud com o botão Adicionar destacado](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-app-variables.png?raw=true)

No deploy por zip, você também pode defini-la no `Dockerfile`, junto das outras linhas `ENV`, como `ENV PANEL_ALLOWED_IDENTITIES=...`. Depois envie o zip, ou rode `discloud app commit` para atualizar um app que já está rodando.

Use o login do Tailscale de cada pessoa, ou uma tag. Um dispositivo com tag não tem login pessoal, então liste uma das tags dele: uma lista só com logins deixa esse dispositivo de fora. Todos os demais recebem `403`.

Se você ficar sem acesso, corrija ou remova o valor e faça o deploy novamente. Enquanto isso seus túneis continuam funcionando.

#### 2.7 Conectar sua conta Discloud (opcional)

Com um token da API, o painel lista seus apps e bancos para você escolher em vez de digitar. Abra Ajustes no painel:

1. Cole seu [token da API da Discloud](https://docs.discloud.com/faq/general-questions/how-can-i-get-my-discloud-api-token) e clique em Conectar Discloud.
2. Em "Qual app é este painel?", escolha o painel, para ele saber qual cluster alcança.
3. Em "Nomes dos apps na VLAN", clique em Gerenciar e informe o hostname interno de cada app ([onde encontrar](#37-túneis-para-apps-definir-o-hostname-na-vlan)). Os bancos já vêm com o deles.

![Card Discloud em Ajustes: o campo do token, depois a escolha do app do painel e o botão Gerenciar dos nomes na VLAN](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tunnel-manager-discloud.png?raw=true)

Bancos de um Projeto compartilhado com você só aparecem se o app do painel estiver nesse Projeto.

> Quem consegue abrir o painel consegue usar o token salvo. Considere [restringir o painel](#26-restringir-quem-pode-abrir-o-painel-opcional).

---

### 3. Utilização - Criando seu primeiro túnel

Este exemplo cria um túnel para um [banco de dados gerenciado](https://docs.discloud.com/platform-features/databases) MySQL na Discloud. As capturas do painel usam dados de exemplo.

#### 3.1 Criar um banco MySQL

Na Discloud, abra **Banco de dados** e escolha **Criar banco de dados**:

1. Escolha **MySQL** e a versão.
2. Defina o **Nome do serviço**, o **Nome da base de dados**, o **Usuário** e a **Senha**.
3. Em **Projeto** (opcional), escolha um projeto se precisar, para o banco ficar no mesmo cluster do painel.
4. Defina a RAM e clique em **Criar base de dados**.

Os bancos já vêm com a VLAN ligada.

![Formulário da Discloud para criar um banco MySQL](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-database-create.png?raw=true)

#### 3.2 Encontrar a conexão privada

Abra o banco. O cabeçalho mostra o cluster (`GARA` na captura), que precisa ser o do painel. O card **Conexão privada** traz host, porta, database, usuário, senha e URL.

O **Host** é gerado pela Discloud. Ele é o destino do túnel.

![Visão geral do banco com o card Conexão privada](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-database-overview.png?raw=true)

#### 3.3 Criar um novo túnel

Abra `http://tailscale-discloud:3000` e clique em Novo túnel. Se você conectou sua conta Discloud no passo 2.7, escolha o banco na lista: o destino, a porta e o tipo já vêm preenchidos. Sem conta conectada, use o modelo MySQL ou "Preencher à mão" e copie o host da Conexão privada.

![Janela de novo túnel com o banco MySQL destacado na lista da Discloud](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tunnel-manager-new-tunnel.png?raw=true)

Confira os campos ou preencha:

| Campo | Descrição | Exemplo |
| ----- | --------- | ------- |
| Nome | Um nome para identificar o túnel. | `MySQL` |
| Destino (nome na VLAN ou IP) | O Host da Conexão privada. | `jackskelt829` |
| Porta no app | A porta da Conexão privada. | `3306` |
| Porta para conectar | A porta que você usa no seu computador. O painel sugere uma livre. | `3306` |

Clique em "Testar conexão" para conferir o destino e depois em "Criar túnel".

![Formulário do túnel preenchido para o MySQL: 1 destino e porta, 2 testar a conexão, 3 criar o túnel](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tunnel-manager-tunnel-form.png?raw=true)

#### 3.4 Conferir se o túnel está funcionando

O túnel aparece na lista, em Funcionando. Se estiver em Sem resposta, veja [o túnel não responde](#o-túnel-não-responde).

![Lista de túneis agrupada em Sem resposta, Funcionando e Desligados, com o túnel do MySQL funcionando](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tunnel-manager-active-tunnels.png?raw=true)

#### 3.5 Pegar o endereço

A lista mostra o endereço de cada túnel, com um botão para copiar e outros formatos (DNSName, IP) na seta. Abra o túnel para ver o comando e a URL.

![Detalhes do túnel do MySQL com o caminho, os endereços e o comando mysql](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tunnel-manager-connect.png?raw=true)

#### 3.6 Conectar do seu computador

No seu cliente de banco de dados (este exemplo usa o Tabularis), crie uma conexão com:

- Host: `tailscale-discloud`
- Porta: `3306`
- Usuário, senha e nome da base: os do próprio banco, no card Conexão privada.

![Cliente de banco de dados Tabularis conectado ao banco MySQL através do túnel Tailscale](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tabularis-mysql-connection.png?raw=true)

#### 3.7 Túneis para apps: definir o hostname na VLAN

Os bancos recebem um hostname da Discloud. Os apps não: você escolhe. Abra `https://discloud.com/dashboard/app/<id>/settings`, encontre o card **Rede Privada (VLAN)**, ligue e preencha **Hostname interno**: até 25 letras, números, `-` ou `_`. Cada app precisa de um diferente. Mudar a VLAN ou o hostname faz rebuild do app.

Use esse nome como destino do túnel. Se você conectou sua conta Discloud, informe-o também em Ajustes, em "Nomes dos apps na VLAN" (passo [2.7](#27-conectar-sua-conta-discloud-opcional)).

---

### 4. Solução de problemas

O botão ? do painel responde às dúvidas comuns.

#### O painel não abre no navegador

- O Tailscale precisa estar ligado no seu computador, na mesma tailnet do painel.
- Use `http://`, não `https://`, e a porta `3000`.
- Confira em [Machines](https://login.tailscale.com/admin/machines) se o painel está online e com qual nome. Se outro dispositivo já tinha o nome, ele ganha um sufixo, como `tailscale-discloud-1`.
- Se o nome não resolver, use o IP mostrado em Machines: `http://<ip>:3000`.
- Leia os logs do app na Discloud. Um link de login indica que o nó ainda precisa ser [autorizado](#23-autorizar-o-nó).
- O painel não tem subdomínio na Discloud. Ele só abre pelo Tailscale.
- Se a sua tailnet tem regras de acesso próprias, elas precisam liberar a porta `3000` e as portas dos túneis.

#### "Host not allowed" ou "Access denied"

| Mensagem | Causa | Solução |
| -------- | ----- | ------- |
| `Host not allowed. Use the node's IP address or add this name to ALLOWED_HOSTS.` | Você abriu o painel por um nome que ele não conhece. | Use o IP ou o nome MagicDNS, ou defina `ALLOWED_HOSTS=nome1,nome2`, sem porta. |
| `Access denied. Your Tailscale user or device tag is not in PANEL_ALLOWED_IDENTITIES.` | A restrição está ligada e você não está na lista. | Adicione seu login, ou uma tag do dispositivo com tag, a `PANEL_ALLOWED_IDENTITIES`, ou remova a variável. |

Defina-as como no [passo 2.6](#26-restringir-quem-pode-abrir-o-painel-opcional). Todas as variáveis estão em [configuração](https://github.com/jackskelt/tailscale-discloud/blob/main/docs/pt-BR/configuration.md).

#### O app está em outro cluster

A VLAN não cruza clusters, então o destino precisa estar no cluster do painel. Um [Projeto](https://docs.discloud.com/platform-features/projects) é o meio de mover um app:

1. Na Discloud, abra Projetos e abra um Projeto no cluster do painel. A coluna **Cluster** da lista mostra o de cada um, e a Discloud escolhe o de um Projeto novo.
2. Clique em Adicionar app. O app fica fora do ar enquanto migra.

Um app hospedado com Dockerfile não migra: remova e hospede de novo, escolhendo o Projeto. O painel é um deles, então prefira mover o outro app.

![Janela Adicionar aplicação do Projeto, com os apps em Dockerfile marcados como não migráveis](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-project-add-app.png?raw=true)

#### O túnel não responde

No destino, confira se:

- ele está em execução e no mesmo cluster do painel;
- a Rede Privada (VLAN) está ligada;
- o túnel usa exatamente o Hostname interno dele (num banco, o Host da Conexão privada);
- a porta é a que ele escuta por dentro, não a do site.

Mudar a VLAN ou um hostname faz rebuild do app ou do banco.

#### Qual usuário e senha conectam no banco?

Host e porta são os do túnel. Usuário e senha são os do próprio banco: na Discloud, abra a Visão geral do banco e veja o card Conexão privada. No Redis e no Valkey o usuário é `default`.

#### O painel parou depois de meses ou pede login de novo

A chave do Tailscale do painel expirou (veja o [passo 2.4](#24-verificar-a-máquina-no-tailscale)). Em [Machines](https://login.tailscale.com/admin/machines), "Temporarily extend key", no menu do dispositivo do painel, dá 30 minutos para escolher "Disable Key Expiry" no mesmo menu. Veja [expiração de chaves](https://tailscale.com/kb/1028/key-expiry).

---

### 5. Atualização

A versão instalada aparece em Ajustes, onde "Procurar atualização" busca um release estável mais novo e, numa pré-release, também pré-releases mais novas.

Túneis, modelos, o token da Discloud e o login do Tailscale ficam em `/home/discloud`, que a Discloud [mantém entre reinícios e rebuilds](https://docs.discloud.com/configurations/dockerfile). Remover o app não é atualizar: mantenha o app e atualize nele mesmo.

`<ID>` abaixo é o ID do app, como em `https://discloud.com/dashboard/app/<ID>/settings`. Os comandos usam a [CLI da Discloud](https://docs.discloud.com/deployment-methods/cli).

#### Instalado com `deploy-remote.zip` ou pelo template

Fixe a versão no `Dockerfile`:

```dockerfile
ARG TUNNEL_MANAGER_VERSION=v0.3.0
```

Depois, na pasta em que ele está:

```bash
discloud app commit <ID> Dockerfile
```

Uma variável de ambiente não muda a versão. Se você usou o template, pegue o `Dockerfile` no `deploy-remote.zip` desse release.

#### Instalado com `deploy-static.zip`

Baixe o novo `deploy-static.zip`, extraia em uma pasta vazia, refaça suas alterações no `Dockerfile` e rode `discloud app commit <ID>` nessa pasta.

#### Vindo da v0.2.1 ou anterior

- Com `deploy-remote.zip`, troque seu `Dockerfile` pelo do novo release e faça o commit.
- O painel e os túneis agora escutam apenas para a tailnet. Se apps da VLAN os usavam, defina `BIND_ADDRESS=0.0.0.0`.
- Abrir o painel por um nome que não seja um dos nomes MagicDNS agora exige `ALLOWED_HOSTS`.

Para instalar a v0.2.1 ou anterior de novo, defina `ARG ALLOW_UNVERIFIED=true` no `Dockerfile`, pois esses releases não têm `SHA256SUMS`, e volte para `false` depois.

#### Pré-releases

Para testar uma, defina a tag dela, como `ARG TUNNEL_MANAGER_VERSION=v0.4.0-rc.1`, ou use o `deploy-remote.zip` dessa pré-release, que já faz isso. `latest` nunca escolhe uma pré-release.

---

### 6. Usando um fork

Um fork roda com acesso ao seu token da Discloud e à sua tailnet, então use apenas forks em que você confia.

Para instalar um, defina-o no `Dockerfile`, ou use o `deploy-remote.zip` do release do fork, que já faz isso:

```dockerfile
ARG GITHUB_REPO=dono/nome
```

Para publicar o seu, veja [releases e forks](https://github.com/jackskelt/tailscale-discloud/blob/main/docs/pt-BR/releases.md#forks).
