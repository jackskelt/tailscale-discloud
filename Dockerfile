FROM debian:trixie-slim

# Discloud passes no build arguments, so change these values here
ARG BUILD_SOURCE=remote
# latest (the newest stable release) or a tag such as v1.2.3 or v1.2.3-rc.1
ARG TUNNEL_MANAGER_VERSION=latest
ARG GITHUB_REPO=jackskelt/tailscale-discloud
# true installs a release that has no SHA256SUMS; a checksum that does not match always fails
ARG ALLOW_UNVERIFIED=false

ENV DEBIAN_FRONTEND=noninteractive
ENV TAILSCALE_STATE=/home/discloud/tailscale.state
ENV TUNNELS_PATH=/home/discloud/tunnels.json
ENV DISCLOUD_SETTINGS_PATH=/home/discloud/discloud.json

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    iptables \
    iproute2 \
    jq \
    unzip \
    && rm -rf /var/lib/apt/lists/*

# Install Tailscale
RUN curl -fsSL https://tailscale.com/install.sh | sh

# Create tailscale user and directories
RUN groupadd -g 1000 tailscale && \
    useradd -u 1000 -g tailscale -m -d /home/tailscale -s /bin/bash tailscale

RUN mkdir -p /home/tailscale/public \
    /home/discloud \
    /var/lib/tailscale \
    /var/run/tailscale

# APP_FILES
# This feed changes when a release is published, so a rebuild does not reuse an older download
ADD https://github.com/${GITHUB_REPO}/releases.atom /tmp/releases.atom
RUN set -eu; \
    rm -f /tmp/releases.atom; \
    fail() { echo "error: $*" >&2; exit 1; }; \
    case "$BUILD_SOURCE" in \
        local) exit 0 ;; \
        remote) ;; \
        *) fail "BUILD_SOURCE must be remote or local" ;; \
    esac; \
    case "$GITHUB_REPO" in \
        *[!A-Za-z0-9._/-]* | */*/* | /* | */ | *..*) fail "GITHUB_REPO must be owner/name" ;; \
        */*) ;; \
        *) fail "GITHUB_REPO must be owner/name" ;; \
    esac; \
    case "$ALLOW_UNVERIFIED" in \
        true | false) ;; \
        *) fail "ALLOW_UNVERIFIED must be true or false" ;; \
    esac; \
    releases="https://github.com/${GITHUB_REPO}/releases"; \
    version="$TUNNEL_MANAGER_VERSION"; \
    if [ "$version" = latest ]; then \
        page=$(curl -fsSL -o /dev/null -w '%{url_effective}' "$releases/latest"); \
        case "$page" in \
            */releases/tag/*) version="${page##*/releases/tag/}" ;; \
            *) fail "$GITHUB_REPO has no stable release" ;; \
        esac; \
    fi; \
    case "$version" in \
        *[!A-Za-z0-9.-]*) fail "TUNNEL_MANAGER_VERSION must be latest or a tag such as v1.2.3" ;; \
        v[0-9]*) ;; \
        *) fail "TUNNEL_MANAGER_VERSION must be latest or a tag such as v1.2.3" ;; \
    esac; \
    echo "Installing $version from $GITHUB_REPO"; \
    mkdir /tmp/release && cd /tmp/release; \
    curl -fsSL -o release.zip "$releases/download/$version/release.zip"; \
    status=$(curl -sSL -o SHA256SUMS -w '%{http_code}' "$releases/download/$version/SHA256SUMS"); \
    case "$status" in \
        200) \
            awk '$2 == "release.zip" || $2 == "*release.zip"' SHA256SUMS > expected; \
            [ -s expected ] || fail "SHA256SUMS of $version does not list release.zip"; \
            sha256sum -c expected ;; \
        404) \
            [ "$ALLOW_UNVERIFIED" = true ] || \
                fail "$version has no SHA256SUMS; set ALLOW_UNVERIFIED=true to install it without verification"; \
            echo "warning: installing $version without verification" >&2 ;; \
        *) fail "could not download SHA256SUMS (HTTP $status)" ;; \
    esac; \
    unzip -o release.zip -d /home/tailscale; \
    cd / && rm -rf /tmp/release

RUN chmod +x /home/tailscale/api /home/tailscale/start.sh

# Fix permissions
RUN chown -R 1000:1000 /home/discloud /home/tailscale /var/lib/tailscale /var/run/tailscale

ENTRYPOINT ["/home/tailscale/start.sh"]
