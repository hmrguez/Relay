APP := dist/Relay.app
CONTENTS := $(APP)/Contents
PROFILE ?= debug
.PHONY: build run check check-lines version
build: node_modules/.package-lock.json target/Relay.icns
	cargo build --locked $(if $(filter release,$(PROFILE)),--release,)
	mkdir -p $(CONTENTS)/MacOS $(CONTENTS)/Resources/node_modules
	cp target/$(PROFILE)/relay-ide $(CONTENTS)/MacOS/Relay
	cp target/Relay.icns $(CONTENTS)/Resources/
	cp assets/fonts/jetbrains-mono/OFL.txt $(CONTENTS)/Resources/JetBrainsMono-OFL.txt
	cp -R assets/marks/credits/ $(CONTENTS)/Resources/MarkCredits/
	cp Info.plist $(CONTENTS)/
	version="$$($(MAKE) -s version)" && \
		plutil -replace CFBundleShortVersionString -string "$${version%%[-+]*}" $(CONTENTS)/Info.plist && \
		plutil -replace CFBundleVersion -string "$${version%%[-+]*}" $(CONTENTS)/Info.plist
	cp -R node_modules/typescript node_modules/typescript-language-server $(CONTENTS)/Resources/node_modules/
	codesign --force --sign - $(APP)
	codesign --verify --strict $(APP)
version:
	@cargo metadata --locked --format-version 1 --no-deps | plutil -extract packages.0.version raw -o - -
node_modules/.package-lock.json: package-lock.json
	npm ci --ignore-scripts --no-audit --no-fund
run: build
	open $(APP)
check: check-lines node_modules/.package-lock.json
	cargo fmt --check
	cargo test --locked
check-lines:
	@find . -type d \( -name .git -o -name target -o -name dist -o -name node_modules \) -prune -o \
		-type f -name '*.rs' -exec awk 'FNR == 251 { print FILENAME " exceeds 250 lines"; failed = 1 } END { exit failed }' {} +
target/Relay.icns: Relay.svg examples/icon.rs
	cargo run --locked --example icon
	iconutil -c icns target/Relay.iconset -o $@
