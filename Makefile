# Publishing the website.
#
# loinc-rust.github.io/ is a git subtree. `git subtree split` replays that
# directory's history as a standalone commit whose root is the site, which is
# what the pages repo needs; pushing it there fires that repo's deploy workflow.
#
# Requires a `pages` remote:
#   git remote add pages git@github.com:loinc-rust/loinc-rust.github.io.git

PAGES_REMOTE := pages
PAGES_PREFIX := loinc-rust.github.io

.PHONY: publish publish-tap publish-scoop deb test-deb container scan-container test-container github-pages publish-crate ci-minimum-supported-rust-version test-benchmarks test-coverage smoke test-changed ci-fast test-ci-local install-hooks

# Local CI smoke checks (cheap-first fail-fast). See bin/ci-local.
smoke:
	bin/ci-local --smoke

# Local CI checks scoped to changed files. See bin/ci-local and bin/ci-changes.
test-changed:
	bin/ci-local --changed

# Local CI fast full suite (workspace tests, doctests, rustdoc, site checks).
ci-fast:
	bin/ci-local --fast

# Self-tests for local CI scripts and git hooks.
test-ci-local:
	bin/test-ci-local

# Install repository git hooks (.githooks/).
install-hooks:
	bin/install-hooks

# Check on Rust N-2 (the MSRV) and N-1. See bin/make-ci-minimum-supported-rust-version.
ci-minimum-supported-rust-version:
	bin/make-ci-minimum-supported-rust-version

# Release-mode search benchmark. See bin/test-benchmarks and BENCHMARKS.md.
test-benchmarks:
	bin/test-benchmarks

# Test coverage via cargo-llvm-cov. See bin/test-coverage.
test-coverage:
	bin/test-coverage

publish:
	@git diff --quiet --ignore-submodules HEAD -- $(PAGES_PREFIX) \
		|| { echo "error: uncommitted changes in $(PAGES_PREFIX); commit them first"; exit 1; }
	git fetch $(PAGES_REMOTE)
	git push $(PAGES_REMOTE) \
		"$$(git subtree split -q --prefix=$(PAGES_PREFIX))":refs/heads/main \
		--force-with-lease

# The Homebrew tap (spec/homebrew/index.md): a subtree export, like the site.
publish-tap:
	@git diff --quiet HEAD -- homebrew-tap \
		|| { echo "error: uncommitted changes in homebrew-tap; commit them first"; exit 1; }
	git push tap "$$(git subtree split -q --prefix=homebrew-tap)":refs/heads/main

# The Scoop bucket (spec/scoop/index.md): a subtree export, like the tap.
publish-scoop:
	@git diff --quiet HEAD -- scoop-bucket \
		|| { echo "error: uncommitted changes in scoop-bucket; commit them first"; exit 1; }
	git push scoop "$$(git subtree split -q --prefix=scoop-bucket)":refs/heads/main

# Debian packages (spec/apt/index.md). deb needs Debian or Ubuntu; test-deb
# needs only podman.
deb:
	bin/make-deb

test-deb:
	bin/test-deb

# OCI containers with rootless Podman (spec/containerization-with-podman/index.md).
container:
	bin/make-container --arch all

scan-container:
	@set -eu; \
	version=$$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"$$/\1/p' Cargo.toml); \
	[ -n "$$version" ] || { echo "error: no version in Cargo.toml" >&2; exit 1; }; \
	dir="target/container/$$version"; \
	set -- "$$dir"/*.oci.tar; \
	[ -f "$$1" ] || { echo "error: no OCI archives in $$dir. Run make container first." >&2; exit 1; }; \
	bin/scan-container "$$@"

test-container:
	bin/test-container

# The plain `git subtree push` porcelain: same subtree-split-and-push as
# `publish` above, but without its dirty-tree guard or `--force-with-lease`.
# Prefer `publish` day to day; this is the direct command per
# spec/monorepo-github-pages/index.md. See bin/make-github-pages.
github-pages:
	bin/make-github-pages

# In dependency order (spec/12 rule 4). Each crate depends on the ones before
# it, published minutes earlier, so the rest bypass a minimum-publish-age
# policy; --locked keeps every other dependency at the version in Cargo.lock.
PUBLISH_DEPENDENT := CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo publish --locked

publish-crate:
	cargo publish --locked -p loinc-core
	$(PUBLISH_DEPENDENT) -p loinc-fake
	$(PUBLISH_DEPENDENT) -p loinc-cli
	$(PUBLISH_DEPENDENT) -p loinc-rust
