.PHONY: build run release clean check fmt lint test doc publish github-release homebrew-update

VERSION := $(shell grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)"/\1/')
BINARY := target/release/qtop
TARBALL := qtop-v$(VERSION)-aarch64-apple-darwin.tar.gz
GITHUB_REPO := nadeesha/qtop
HOMEBREW_TAP := nadeesha/homebrew-tap

build:
	cargo build

run:
	cargo run

release:
	cargo build --release

clean:
	cargo clean

check:
	cargo check

fmt:
	cargo fmt

lint:
	cargo clippy -- -D warnings

test:
	cargo test

doc:
	cargo doc --open

# --- Publishing ---

publish: github-release homebrew-update
	@echo "Published qtop v$(VERSION)"

github-release: release
	@echo "Creating GitHub release v$(VERSION)..."
	@# Ensure the GitHub repo exists
	@gh repo view $(GITHUB_REPO) >/dev/null 2>&1 || \
		gh repo create $(GITHUB_REPO) --public --source=. --push
	@# Ensure remote is set
	@git remote get-url origin >/dev/null 2>&1 || \
		git remote add origin https://github.com/$(GITHUB_REPO).git
	@# Push latest code
	git push origin main
	@# Create tarball
	tar -czf $(TARBALL) -C target/release qtop
	@# Create release (delete existing if re-publishing same version)
	-gh release delete v$(VERSION) --repo $(GITHUB_REPO) --yes 2>/dev/null
	gh release create v$(VERSION) $(TARBALL) \
		--repo $(GITHUB_REPO) \
		--title "v$(VERSION)" \
		--notes "qtop v$(VERSION)"
	@rm -f $(TARBALL)

homebrew-update:
	@echo "Updating Homebrew tap..."
	@# Ensure tap repo exists
	@gh repo view $(HOMEBREW_TAP) >/dev/null 2>&1 || \
		gh repo create $(HOMEBREW_TAP) --public
	@# Clone or update tap repo
	@rm -rf /tmp/homebrew-tap
	@if gh repo clone $(HOMEBREW_TAP) /tmp/homebrew-tap 2>/dev/null; then \
		true; \
	else \
		mkdir -p /tmp/homebrew-tap && cd /tmp/homebrew-tap && git init && \
		git remote add origin https://github.com/$(HOMEBREW_TAP).git; \
	fi
	@mkdir -p /tmp/homebrew-tap/Formula
	@# Download the release tarball and compute sha256
	$(eval DOWNLOAD_URL := https://github.com/$(GITHUB_REPO)/releases/download/v$(VERSION)/$(TARBALL))
	@curl -sL $(DOWNLOAD_URL) -o /tmp/qtop-release.tar.gz
	$(eval SHA := $(shell shasum -a 256 /tmp/qtop-release.tar.gz | cut -d' ' -f1))
	@rm -f /tmp/qtop-release.tar.gz
	@# Generate formula from template
	@sed -e 's/__VERSION__/$(VERSION)/g' -e 's/__SHA256__/$(SHA)/g' \
		Formula/qtop.rb > /tmp/homebrew-tap/Formula/qtop.rb
	@# Commit and push
	@cd /tmp/homebrew-tap && \
		git add Formula/qtop.rb && \
		git commit -m "Update qtop to v$(VERSION)" --allow-empty && \
		git push origin main 2>/dev/null || git push --set-upstream origin main
	@rm -rf /tmp/homebrew-tap
	@echo "Homebrew tap updated. Install with: brew install nadeesha/tap/qtop"
