#!/bin/sh
# Writes the Dockerfile of a deploy package from the one in the repository:
#   deploy-dockerfile.sh local OUTPUT
#   deploy-dockerfile.sh remote OUTPUT OWNER/NAME VERSION
set -eu

fail() {
    echo "deploy-dockerfile: $*" >&2
    exit 1
}

mode=${1-}
output=${2-}
[ -n "$output" ] || fail "usage: local OUTPUT | remote OUTPUT OWNER/NAME VERSION"

cp Dockerfile "$output"

# Replaces the only line that starts with $1, failing when there is not exactly one
replace() {
    PREFIX=$1 LINE=$2 awk '
        index($0, ENVIRON["PREFIX"]) == 1 { found++; if (ENVIRON["LINE"] != "") print ENVIRON["LINE"]; next }
        { print }
        END { exit found != 1 }
    ' "$output" > "$output.tmp" || fail "expected exactly one Dockerfile line starting with: $1"
    mv "$output.tmp" "$output"
}

case "$mode" in
    local)
        replace 'ARG BUILD_SOURCE=' 'ARG BUILD_SOURCE=local'
        replace '# APP_FILES' 'COPY api /home/tailscale/api
COPY start.sh /home/tailscale/start.sh
COPY public/ /home/tailscale/public/'
        # A local build needs nothing from GitHub
        replace 'ADD https://github.com/' ''
        ;;
    remote)
        repository=${3-}
        version=${4-}
        case "$repository" in
            *[!A-Za-z0-9._/-]* | */*/* | /* | */ | *..*) fail "invalid repository: $repository" ;;
            */*) ;;
            *) fail "invalid repository: $repository" ;;
        esac
        case "$version" in
            *[!A-Za-z0-9.-]*) fail "invalid version: $version" ;;
            latest | v[0-9]*) ;;
            *) fail "invalid version: $version" ;;
        esac
        replace 'ARG GITHUB_REPO=' "ARG GITHUB_REPO=$repository"
        replace 'ARG TUNNEL_MANAGER_VERSION=' "ARG TUNNEL_MANAGER_VERSION=$version"
        ;;
    *) fail "unknown mode: $mode" ;;
esac
