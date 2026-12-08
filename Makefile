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

.PHONY: publish publish-crate

publish:
	@git diff --quiet --ignore-submodules HEAD -- $(PAGES_PREFIX) \
		|| { echo "error: uncommitted changes in $(PAGES_PREFIX); commit them first"; exit 1; }
	git fetch $(PAGES_REMOTE)
	git push $(PAGES_REMOTE) \
		"$$(git subtree split -q --prefix=$(PAGES_PREFIX))":refs/heads/main \
		--force-with-lease

publish-crate:
	cargo publish -p loinc-rust
