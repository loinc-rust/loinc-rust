# Debian packages and the apt repository

`apt install loinc` installs the `loinc` command from the project's own apt
repository. Debian's and Ubuntu's archives do not carry it.

1. The package is named `loinc`, built for `amd64` and `arm64` by `bin/make-deb`. Its version is the workspace version with Debian revision `-1`.
2. The binary is statically linked (musl), so the package has no dependencies and installs on any current Debian or Ubuntu. Inspect the staged binary for the target CPU and static linkage before building each package.
3. It installs `/usr/bin/loinc` and `/usr/share/doc/loinc/copyright`, and no LOINC content.
4. `bin/make-apt-repo` writes suite `stable`, component `main`, and keeps earlier versions in the pool. Reusing a package filename is allowed only for identical bytes. Stage indexes, signatures and the public keyring together. Before signing, check that each package appears once in the correct index and that its name, version and architecture match its filename. Reject concurrent updates and preserve the previous files on failure.
5. The repository is signed with the maintainer's OpenPGP key (`APT_SIGNING_KEY`, default `82BF111F447042D14B08AF68D2724C1A0E3153FD`). The secret key is never committed or copied into the repository; the public key is published as `loinc-archive-keyring.gpg`.
6. `bin/test-deb` (`make test-deb`) builds the packages in a private directory and leaves existing packages untouched. On Debian and Ubuntu, check that `apt install loinc` installs the workspace version and revision from a signed repository and that removal leaves no binary.
7. `.github/workflows/apt.yml`, run by hand for a published version, verifies the published keyring fingerprint (`82BF111F447042D14B08AF68D2724C1A0E3153FD`), installs `loinc` from `https://loinc-rust.github.io/apt` on Ubuntu `amd64` and `arm64`, runs it, and removes it.

## Publishing

Run one update at a time per checkout. The temporary `.loinc-apt-update`
directory reserves the checkout until the update finishes. If the process
is killed during the final file moves, inspect the checkout and any backups
in that directory before retrying. To replace a published package, assign
a new version or Debian revision.

The repository is served by GitHub Pages from `loinc-rust/apt`, at
<https://loinc-rust.github.io/apt/>. It needs `gpg`. Publish
from a release tag, with that repository cloned at `../apt`. On macOS the
scripts run the Linux-only steps in a rootless podman container and sign on
the Mac:

```sh
bin/make-deb target/debian/VERSION
APT_SIGNING_KEY=82BF111F447042D14B08AF68D2724C1A0E3153FD bin/make-apt-repo target/debian/VERSION ../apt
git -C ../apt add -A && git -C ../apt commit -m "loinc VERSION" && git -C ../apt push
gh workflow run apt.yml -f version=VERSION
```

## Installing

```sh
sudo install -d -m 755 /etc/apt/keyrings
sudo curl -fsSL https://loinc-rust.github.io/apt/loinc-archive-keyring.gpg -o /etc/apt/keyrings/loinc.gpg
echo "deb [signed-by=/etc/apt/keyrings/loinc.gpg] https://loinc-rust.github.io/apt stable main" | sudo tee /etc/apt/sources.list.d/loinc.list
sudo apt update
sudo apt install loinc
```

`gpg --show-keys /etc/apt/keyrings/loinc.gpg` prints the signing key fingerprint,
`82BF111F447042D14B08AF68D2724C1A0E3153FD`. To upgrade:
`sudo apt update && sudo apt install --only-upgrade loinc`. To remove:
`sudo apt remove loinc`.
