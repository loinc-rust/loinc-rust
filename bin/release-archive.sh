# Shared by release packaging and installer tests (spec/homebrew, spec/winget
# and spec/cargo-dist). The version is used in paths and download URLs.
# shellcheck shell=sh

check_release_version() {
    case "$1" in
        ''|*[!0-9.]*|.*|*.|*..*|*.*.*.*) ;;
        *.*.*) return 0 ;;
    esac
    echo "error: version must be X.Y.Z" >&2
    exit 2
}

# Read SHA256SUMS or sha256.sum from stdin. Accept text and binary markers.
release_checksum() {
    LC_ALL=C awk -v file="$1" '
        { sub(/\r$/, "") }
        $2 == file || $2 == "*" file {
            count++
            if (NF == 2 && length($1) == 64 && $1 ~ /^[[:xdigit:]]+$/)
                hash = tolower($1)
        }
        END {
            if (count != 1 || length(hash) != 64) exit 1
            print hash
        }
    ' || { echo "error: expected one valid SHA-256 for $1 in ${2:-SHA256SUMS}" >&2; return 1; }
}

# Keep the hash command out of a pipeline so its exit status is checked.
archive_sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        output=$(sha256sum -- "$1") || return 1
    else
        output=$(shasum -a 256 -- "$1") || return 1
    fi
    hash=${output%% *}
    if [ "${#hash}" -ne 64 ] || ! printf '%s\n' "$hash" | LC_ALL=C grep -Eq '^[[:xdigit:]]{64}$'; then
        echo "error: invalid SHA-256 output for $1" >&2
        return 1
    fi
    printf '%s\n' "$hash" | tr 'A-F' 'a-f'
}
