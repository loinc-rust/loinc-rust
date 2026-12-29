# shellcheck shell=sh
# Both publishing and scheduled checks append their own tag or digest.
check_container_repository() (
    export LC_ALL=C
    invalid_repository() {
        echo "error: expected a fully qualified REGISTRY/REPO without a tag or digest" >&2
        exit 2
    }
    case "$1" in *[[:space:]]*) invalid_repository ;; esac
    label='[a-zA-Z0-9]([a-zA-Z0-9-]*[a-zA-Z0-9])?'
    host="($label(\.$label)*|\[[0-9a-fA-F:]+\])"
    part='[a-z0-9]+((\.|__?|-+)[a-z0-9]+)*'
    printf '%s\n' "$1" | grep -Eq "^$host(:[0-9]+)?(/$part)+$" || invalid_repository
    authority=$(printf '%s' "${1%%/*}" | tr '[:upper:]' '[:lower:]')
    case "$authority" in localhost|*.*|*:*) ;; *) invalid_repository ;; esac
    case "${authority%%:*}" in
        docker.io|*.docker.io|gcr.io|*.gcr.io|pkg.dev|*.pkg.dev|googleapis.com|*.googleapis.com) # supply-chain-blocklist
            echo "error: refusing forbidden Docker or Google registry host" >&2
            exit 2 ;;
    esac
)

# Rules 7 and 8. Print one digest per platform, always amd64 then arm64.
# Validate the whole index before emitting either digest.
container_platform_digests() {
    jq -ers '
        select(length == 1) | .[0].manifests |
        select(type == "array") | sort_by(.platform.architecture) |
        select(map([.platform.os, .platform.architecture]) ==
            [["linux","amd64"], ["linux","arm64"]]) |
        map(.digest) |
        select(.[0] != .[1] and all(.[]; type == "string" and length == 71 and test("^sha256:[a-f0-9]{64}$"))) |
        .[]
    ' "$1"
}

# Load only after bin/verify-container has checked the archive (rule 7).
# Podman identifies an image by the SHA-256 of its configuration.
load_verified_image() (
    set -eu
    engine=$1
    archive=$2
    layout=$3
    mkdir "$layout"
    tar -xf "$archive" -C "$layout" index.json blobs
    digest=$(jq -er '.manifests[0].digest' "$layout/index.json")
    config=$(jq -er '.config.digest' "$layout/blobs/sha256/${digest#sha256:}")
    id=${config#sha256:}
    if [ "${REQUIRE_FRESH_STORE:-0}" = 1 ]; then
        if "$engine" image exists "$id"; then
            echo "error: test image already present before transfer" >&2
            exit 1
        else
            [ "$?" = 1 ] || { echo "error: cannot inspect image store" >&2; exit 1; }
        fi
    fi
    "$engine" load -i "$archive" >/dev/null
    loaded=$("$engine" image inspect --format '{{.Id}}' "$id")
    [ "${loaded#sha256:}" = "$id" ] || {
        echo "error: loaded image ID differs from verified configuration for ${archive##*/}" >&2
        exit 1
    }
    printf '%s\n' "$id"
)
