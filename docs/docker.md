# Dockerfile and container image

[Português](./docker.pt-BR.md) | [README](../README.md)

To update an installation, see [Updating](../DISCLOUD.md#5-updating).

## Container image

Every release is published to `ghcr.io/jackskelt/tailscale-discloud` with the contents of `deploy-static.zip`. The image tag is the release tag, and `latest` is the newest stable release. A `Dockerfile` can be a single line:

```dockerfile
FROM ghcr.io/jackskelt/tailscale-discloud:v0.3.0
```

The image keeps tunnels, templates, the Discloud token and the Tailscale login in `/home/discloud`. Outside Discloud, mount a volume there.

## Build arguments

Discloud passes no build arguments to your `Dockerfile`, so change the `ARG` lines at its top:

| Argument | Default | Description |
| -------- | ------- | ----------- |
| `BUILD_SOURCE` | `remote` | `remote` downloads `release.zip` from GitHub Releases. `local` copies `api`, `start.sh` and `public/` from the build context. |
| `TUNNEL_MANAGER_VERSION` | `latest` | `latest` (newest stable release) or a tag such as `v0.3.0` or `v0.4.0-rc.1`. |
| `GITHUB_REPO` | `jackskelt/tailscale-discloud` | Repository to download from, as `owner/name`. See [forks](./releases.md#forks). |
| `ALLOW_UNVERIFIED` | `false` | `true` installs a release that has no `SHA256SUMS` (v0.2.1 and older). |

In remote mode the download is checked against the release's `SHA256SUMS`, which catches corrupted or incomplete downloads. With Docker you can pass the same values as `--build-arg`:

```bash
docker build -t tailscale-discloud .
docker build --build-arg TUNNEL_MANAGER_VERSION=v0.3.0 -t tailscale-discloud .
```

## Discloud configuration

The deploy packages ship this `discloud.config`:

```
TYPE=bot
NAME=Tailscale
AVATAR=https://tailscale.com/favicon.png
MAIN=Dockerfile
RAM=100
VLAN=true
```
