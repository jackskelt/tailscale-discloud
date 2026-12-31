<div align="center">
  <img src="https://github.com/jackskelt/tailscale-discloud/blob/main/images/icon.webp?raw=true" alt="Tailscale" width="120" />
  <h1>Tailscale Tunnel Manager</h1>
  <p>TCP tunnels from your computer to apps and databases on <a href="https://discloud.com">Discloud</a>, over Tailscale.</p>
  <p><a href="https://github.com/jackskelt/tailscale-discloud">View on GitHub</a></p>
  <p><a href="https://github.com/jackskelt/tailscale-discloud/blob/main/DISCLOUD.pt-BR.md">Versão em Português</a></p>
</div>

<table>
  <tr>
    <td width="50%">
      <img src="https://github.com/jackskelt/tailscale-discloud/blob/main/images/banner.png?raw=true" alt="Tailscale Tunnel Manager web dashboard" width="100%" />
    </td>
    <td width="50%">
      <img src="https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tailscale-diagram.png?raw=true" alt="How your computer connects to Discloud services through the Tailscale network" width="100%" />
    </td>
  </tr>
</table>

---

## About

Tailscale Tunnel Manager is a web panel that runs in a Tailscale container on Discloud. Each tunnel forwards a TCP port of the panel to an app or database on Discloud's private network, so you can reach it from your computer without exposing it to the internet. The interface is available in English, Portuguese (BR), Spanish, French, German and Japanese.

## What you need

- A Discloud plan of Diamond or higher, which the [private network (VLAN)](https://docs.discloud.com/platform-features/vlan), [managed databases](https://docs.discloud.com/platform-features/databases) and [Projects](https://docs.discloud.com/platform-features/projects) require. For the VLAN, what counts is the plan of the app's or database's owner.
- The apps and databases you want to reach in the same cluster as the panel. Being in the same account is not enough. See [the app is in another cluster](#the-app-is-in-another-cluster).
- A computer where you can install Tailscale.

## Deploy

### Summary

1. [Setting up Tailscale](#1-setting-up-tailscale)
   1. [Create a Tailscale account](#11-create-a-tailscale-account)
   2. [Install the Tailscale client](#12-install-the-tailscale-client)
   3. [Connect and verify](#13-connect-and-verify)
2. [Deploying to Discloud](#2-deploying-to-discloud)
   1. [Hosting on Discloud](#21-hosting-on-discloud)
      - [Option A: Using the Discloud template (Recommended)](#option-a-using-the-discloud-template-recommended)
      - [Option B: Using the repository zip](#option-b-using-the-repository-zip)
   2. [Find the Tailscale login link](#22-find-the-tailscale-login-link)
   3. [Authorize the node](#23-authorize-the-node)
   4. [Verify the machine on Tailscale](#24-verify-the-machine-on-tailscale)
   5. [Access the web dashboard](#25-access-the-web-dashboard)
   6. [Restrict who can open the panel](#26-restrict-who-can-open-the-panel-optional)
   7. [Connect your Discloud account](#27-connect-your-discloud-account-optional)
3. [Usage - Creating your first tunnel](#3-usage---creating-your-first-tunnel)
   1. [Create a MySQL database](#31-create-a-mysql-database)
   2. [Find the private connection](#32-find-the-private-connection)
   3. [Create a new tunnel](#33-create-a-new-tunnel)
   4. [Check that the tunnel is working](#34-check-that-the-tunnel-is-working)
   5. [Get the address](#35-get-the-address)
   6. [Connect from your computer](#36-connect-from-your-computer)
   7. [Tunnels to apps: set the VLAN hostname](#37-tunnels-to-apps-set-the-vlan-hostname)
4. [Troubleshooting](#4-troubleshooting)
5. [Updating](#5-updating)
6. [Using a fork](#6-using-a-fork)

---

### 1. Setting up Tailscale

#### 1.1 Create a Tailscale account

Create a free account at [tailscale.com](https://tailscale.com). You can sign up with Google, Microsoft, GitHub or another identity provider.

![Tailscale sign-up page showing the available identity providers](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tailscale-signup.png?raw=true)

#### 1.2 Install the Tailscale client

Install the [Tailscale client](https://tailscale.com/download) on the computer you will use to reach your tunnels. It is available for Windows, macOS, Linux, iOS and Android.

![Tailscale download page showing clients for different platforms](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tailscale-download.png?raw=true)

#### 1.3 Connect and verify

Open the client and log in with the account from step 1.1. Your computer should appear in the Tailscale admin console at [https://login.tailscale.com/admin/machines](https://login.tailscale.com/admin/machines).

![Tailscale admin console showing the local machine listed under Machines](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tailscale-machines-local.png?raw=true)

---

### 2. Deploying to Discloud

#### 2.1 Hosting on Discloud

Use the Discloud template (Option A) or upload a zip from GitHub Releases (Option B).

---

##### Option A: Using the Discloud template (Recommended)

Go to the [Tailscale template page](https://discloud.com/templates/tailscale-discloud) on Discloud and click **Hospedar agora** (host now).

![Tailscale + Painel template page with the Hospedar agora button highlighted](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-template.png?raw=true)

In the window that opens, set the app name (**Nome do App**) and the RAM, then deploy. Two fields matter for this guide:

- `TAILSCALE_HOSTNAME` is the name of the panel on your tailnet. This guide assumes the default, `tailscale-discloud`. If you change it, use your name wherever `tailscale-discloud` appears.
- **Projeto** (project, optional) decides which cluster the app goes to. The panel and the databases you want to reach must be in the same cluster. Choose it now: a Dockerfile app like the panel cannot be moved to a Project later.

![Template configuration window with the TAILSCALE_HOSTNAME and Projeto fields highlighted](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-template-config.png?raw=true)

After deploying, proceed to [step 2.2](#22-find-the-tailscale-login-link).

---

##### Option B: Using the repository zip

<details>
<summary>Show the zip deploy steps</summary>

##### B.1 Download the deploy zip

Download one of these from [GitHub Releases](https://github.com/jackskelt/tailscale-discloud/releases). The remaining steps are the same for both.

- `deploy-remote.zip` has only the `Dockerfile` and `discloud.config`. The image build downloads the app from GitHub.
- `deploy-static.zip` also includes the app, so the build downloads nothing from this repository.

> To update later, see [Updating](#5-updating).

##### B.2 Access the Discloud dashboard

Log in to the Discloud dashboard at [https://discloud.com/dashboard](https://discloud.com/dashboard) and click **Nova aplicação** (new application).

![Top of the Discloud dashboard with the Nova aplicação button highlighted](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-dashboard.png?raw=true)

##### B.3 Upload the zip

Under **Tipo de deploy** (deploy type), keep **Upload ZIP** selected and send the zip you downloaded in step B.1. In **Projeto** (project, optional), choose the project if you want the panel in its cluster. The panel and the databases you want to reach must be in the same cluster. Choose it now: a Dockerfile app like the panel cannot be moved to a Project later.

![New application screen with Upload ZIP selected and the Projeto selector](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-upload.png?raw=true)

##### B.4 Verify if VLAN is enabled on Discloud

The `discloud.config` in the zip already turns the VLAN on, which lets the panel reach your apps and databases. To check, open `https://discloud.com/dashboard/app/<id>/settings` and look at the card named **Rede Privada (VLAN)** (private network).

![Rede Privada (VLAN) card with the toggle on](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-vlan-enable.png?raw=true)

After completing these steps, proceed to [step 2.2](#22-find-the-tailscale-login-link).

</details>

---

#### 2.2 Find the Tailscale login link

Open the app on the Discloud dashboard, go to **Logs** and wait for a box like this one. You only do this on the first start.

```
┌─────────────────────────────────────────────────┐
│ To authenticate, visit:                         │
│   https://login.tailscale.com/a/XXXXXXXXXX      │
└─────────────────────────────────────────────────┘
```

![Discloud logs showing the box with the Tailscale login link](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-logs-tailscale-url.png?raw=true)

#### 2.3 Authorize the node

Open the link in your browser, log in with your Tailscale account and approve the connection.

![Tailscale authorization page asking to approve the new node](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tailscale-authorize-node.png?raw=true)

#### 2.4 Verify the machine on Tailscale

In [Machines](https://login.tailscale.com/admin/machines), check that a new machine called `tailscale-discloud` is listed. Then choose "Disable Key Expiry" in the menu of that machine, or the panel stops working when its Tailscale key expires (after 180 days by default).

![Tailscale admin console showing the tailscale-discloud machine in the Machines list](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tailscale-machines-discloud.png?raw=true)

#### 2.5 Access the web dashboard

On your computer, with Tailscale connected, open:

```
http://tailscale-discloud:3000
```

You should see the panel, still without tunnels. If it does not open, see [troubleshooting](#the-panel-does-not-open-in-the-browser).

#### 2.6 Restrict who can open the panel (optional)

The panel has no authentication by default: anyone on your tailnet can open it. To limit it to some Tailscale users or tags, open `https://discloud.com/dashboard/app/<id>/env`, click **Adicionar** (Add), create the `PANEL_ALLOWED_IDENTITIES` [environment variable](https://docs.discloud.com/platform-features/environment-variables) and rebuild. For example:

```
PANEL_ALLOWED_IDENTITIES=alice@example.com,tag:admin
```

![The app's variables page on Discloud with the Adicionar button highlighted](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-app-variables.png?raw=true)

If you deploy by zip, you can set it in the `Dockerfile` instead, next to the other `ENV` lines, as `ENV PANEL_ALLOWED_IDENTITIES=...`. Then upload the zip, or run `discloud app commit` to update an app that is already running.

Use each person's Tailscale login, or a tag. A tagged device has no personal login, so list one of its tags: a list with only logins locks that device out. Everyone else gets `403`.

If you get locked out, fix or remove the value and deploy again. Your tunnels keep working in the meantime.

#### 2.7 Connect your Discloud account (optional)

With an API token the panel lists your apps and databases, so you can pick them instead of typing. Open Settings in the panel:

1. Paste your [Discloud API token](https://docs.discloud.com/faq/general-questions/how-can-i-get-my-discloud-api-token) and click Connect Discloud.
2. Under "Which app is this panel?", choose the panel, so it knows which cluster it can reach.
3. Under "VLAN names of your apps", click Manage and enter each app's internal hostname ([where to find it](#37-tunnels-to-apps-set-the-vlan-hostname)). Databases already come with theirs.

![Discloud card in Settings: the token field, then the choice of the panel app and the Manage button for VLAN names](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tunnel-manager-discloud.png?raw=true)

Databases of a Project shared with you only appear if the panel app is in that Project.

> Whoever can open the panel can use the saved token. Consider [restricting the panel](#26-restrict-who-can-open-the-panel-optional).

---

### 3. Usage - Creating your first tunnel

This example creates a tunnel to a MySQL [managed database](https://docs.discloud.com/platform-features/databases) on Discloud. The panel screenshots use example data.

#### 3.1 Create a MySQL database

On Discloud, open **Banco de dados** (databases) and choose **Criar banco de dados** (create database):

1. Pick **MySQL** and the version.
2. Set the service name (**Nome do serviço**), the database name (**Nome da base de dados**), the user (**Usuário**) and the password (**Senha**).
3. In **Projeto** (project, optional), choose a project if needed, so that the database is in the same cluster as the panel.
4. Set the RAM and click **Criar base de dados**.

Databases already have the VLAN on.

![Discloud form to create a MySQL database](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-database-create.png?raw=true)

#### 3.2 Find the private connection

Open the database. Its header shows the cluster (`GARA` in the screenshot), which must be the panel's. The **Conexão privada** (private connection) card has the host, port, database, user, password and URL.

**Host** is generated by Discloud. It is the destination of the tunnel.

![Database overview with the Conexão privada card](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-database-overview.png?raw=true)

#### 3.3 Create a new tunnel

Open `http://tailscale-discloud:3000` and click New tunnel. If you connected your Discloud account in step 2.7, pick the database from the list: the destination, the port and the type come filled in. Without an account connected, choose the MySQL template or "Fill in by hand" and copy the host from Conexão privada.

![New tunnel dialog with the MySQL database highlighted in the list from Discloud](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tunnel-manager-new-tunnel.png?raw=true)

Check the fields, or fill them in:

| Field | Description | Example |
| ----- | ----------- | ------- |
| Name | A name for the tunnel. | `MySQL` |
| Destination (VLAN name or IP) | The Host from Conexão privada. | `jackskelt829` |
| Port in the app | The port from Conexão privada. | `3306` |
| Port to connect to | The port you use from your computer. The panel suggests a free one. | `3306` |

Click "Test connection" to check the destination, then "Create tunnel".

![Tunnel form filled in for MySQL: 1 destination and port, 2 test the connection, 3 create the tunnel](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tunnel-manager-tunnel-form.png?raw=true)

#### 3.4 Check that the tunnel is working

The tunnel appears in the list, under Working. If it is under Not answering, see [the tunnel is not answering](#the-tunnel-is-not-answering).

![Tunnel list grouped into Not answering, Working and Off, with the MySQL tunnel working](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tunnel-manager-active-tunnels.png?raw=true)

#### 3.5 Get the address

The list shows each tunnel's address, with a button to copy it and other formats (DNSName, IP) under the arrow. Open the tunnel to see the command and the URL.

![MySQL tunnel details with the path, the addresses and the mysql command](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tunnel-manager-connect.png?raw=true)

#### 3.6 Connect from your computer

In your database client (this example uses Tabularis), create a connection with:

- Host: `tailscale-discloud`
- Port: `3306`
- User, password and database name: the database's own, from the Conexão privada card.

![Tabularis database client connected to the MySQL database through the Tailscale tunnel](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/tabularis-mysql-connection.png?raw=true)

#### 3.7 Tunnels to apps: set the VLAN hostname

Databases get a hostname from Discloud. Apps do not: you choose it. Open `https://discloud.com/dashboard/app/<id>/settings`, find the **Rede Privada (VLAN)** (private network) card, turn it on and fill in **Hostname interno** (internal hostname): up to 25 letters, numbers, `-` or `_`. Each app needs a different one. Changing the VLAN or the hostname rebuilds the app.

Use this name as the destination of the tunnel. If you connected your Discloud account, also enter it in Settings, under "VLAN names of your apps" (step [2.7](#27-connect-your-discloud-account-optional)).

---

### 4. Troubleshooting

The ? button in the panel answers common questions.

#### The panel does not open in the browser

- Tailscale must be on, on your computer, with the same tailnet as the panel.
- Use `http://`, not `https://`, and port `3000`.
- Check in [Machines](https://login.tailscale.com/admin/machines) that the panel is online, and under which name. If another device already had the name, it gets a suffix such as `tailscale-discloud-1`.
- If the name does not resolve, use the IP shown in Machines: `http://<ip>:3000`.
- Read the app's logs on Discloud. A login link means the node still has to be [authorized](#23-authorize-the-node).
- The panel has no Discloud subdomain. It only opens through Tailscale.
- If your tailnet has custom access rules, they must allow port `3000` and the tunnel ports.

#### "Host not allowed" or "Access denied"

| Message | Cause | Fix |
| ------- | ----- | --- |
| `Host not allowed. Use the node's IP address or add this name to ALLOWED_HOSTS.` | You opened the panel by a name it does not know. | Use the IP or the MagicDNS name, or set `ALLOWED_HOSTS=name1,name2`, without port. |
| `Access denied. Your Tailscale user or device tag is not in PANEL_ALLOWED_IDENTITIES.` | The restriction is on and you are not listed. | Add your login, or a tag of a tagged device, to `PANEL_ALLOWED_IDENTITIES`, or remove the variable. |

Set these the same way as in [step 2.6](#26-restrict-who-can-open-the-panel-optional). All variables are listed in [configuration](https://github.com/jackskelt/tailscale-discloud/blob/main/docs/en/configuration.md).

#### The app is in another cluster

The VLAN does not cross clusters, so the destination has to be in the panel's cluster. A [Project](https://docs.discloud.com/platform-features/projects) is how you move an app:

1. On Discloud, open Projetos and open a Project in the panel's cluster. The **Cluster** column of the list shows each one's, and Discloud picks the cluster of a new Project.
2. Click Adicionar app. The app is offline while it migrates.

An app hosted with a Dockerfile does not migrate: remove it and host it again, choosing the Project. The panel is one of them, so prefer moving the other app.

![The Project's Adicionar aplicação window, with Dockerfile apps marked as not migratable](https://github.com/jackskelt/tailscale-discloud/blob/main/images/deploy/discloud-project-add-app.png?raw=true)

#### The tunnel is not answering

On the destination, check that:

- it is running and in the same cluster as the panel;
- Rede Privada (VLAN) is on;
- the tunnel uses its exact Hostname interno (for a database, the Host in Conexão privada);
- the port is the one it listens on inside, not the website's.

Changing the VLAN or a hostname rebuilds the app or database.

#### Which user and password connect to the database?

Host and port are the tunnel's. User and password are the database's own: on Discloud, open the database's Visão geral and look at the Conexão privada card. On Redis and Valkey the user is `default`.

#### The panel stopped after months or asks to log in again

The panel's Tailscale key expired (see [step 2.4](#24-verify-the-machine-on-tailscale)). In [Machines](https://login.tailscale.com/admin/machines), "Temporarily extend key" in the menu of the panel's device gives you 30 minutes to choose "Disable Key Expiry" in the same menu. See [key expiry](https://tailscale.com/kb/1028/key-expiry).

---

### 5. Updating

The installed version is shown in Settings, where "Check for updates" looks for a newer stable release, and on a pre-release also for newer pre-releases.

Tunnels, templates, the Discloud token and the Tailscale login are stored in `/home/discloud`, which Discloud [keeps across restarts and rebuilds](https://docs.discloud.com/configurations/dockerfile). Removing the app is not an update: keep the app and update it in place.

`<ID>` below is the app ID, as in `https://discloud.com/dashboard/app/<ID>/settings`. The commands use the [Discloud CLI](https://docs.discloud.com/deployment-methods/cli).

#### Installed with `deploy-remote.zip` or the template

Pin the version in the `Dockerfile`:

```dockerfile
ARG TUNNEL_MANAGER_VERSION=v0.3.0
```

Then, in the folder that has it:

```bash
discloud app commit <ID> Dockerfile
```

An environment variable does not change the version. If you used the template, take the `Dockerfile` from the `deploy-remote.zip` of that release.

#### Installed with `deploy-static.zip`

Download the new `deploy-static.zip`, extract it into an empty folder, add your own changes to the `Dockerfile` again, and run `discloud app commit <ID>` in that folder.

#### From v0.2.1 or older

- With `deploy-remote.zip`, replace your `Dockerfile` with the one from the new release, then commit it.
- The panel and tunnels now listen for the tailnet only. If apps on the VLAN used them, set `BIND_ADDRESS=0.0.0.0`.
- Opening the panel by a name other than its MagicDNS names now requires `ALLOWED_HOSTS`.

To install v0.2.1 or older again, set `ARG ALLOW_UNVERIFIED=true` in the `Dockerfile`, because those releases have no `SHA256SUMS`, and set it back to `false` afterwards.

#### Pre-releases

To try one, set its tag, such as `ARG TUNNEL_MANAGER_VERSION=v0.4.0-rc.1`, or use the `deploy-remote.zip` of that pre-release, which already does. `latest` never picks a pre-release.

---

### 6. Using a fork

A fork runs with access to your Discloud token and your tailnet, so only use forks you trust.

To install one, set it in the `Dockerfile`, or use the `deploy-remote.zip` of the fork's release, which already does:

```dockerfile
ARG GITHUB_REPO=owner/name
```

To publish your own, see [releases and forks](https://github.com/jackskelt/tailscale-discloud/blob/main/docs/en/releases.md#forks).
