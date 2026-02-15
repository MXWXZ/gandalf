SHELL = /bin/bash
OUTPUT_DIR = $$(pwd)/bin
BUILD_TYPE = debug
TARGET_DIR = $$(pwd)/target/$(BUILD_TYPE)

.PHONY: check build build_release output clean static run update help

all: help

## check: Check code and style.
check:
	@cargo clippy --all-features -- -D clippy::all
	@cargo fmt --all -- --check

## build: Build gandalf(debug).
build:
	@cargo build

## build_release: Build gandalf(release).
build_release:
	@cargo build --locked --release

## output: Output build files from TARGET_DIR to OUTPUT_DIR (bin), not delete OUTPUT_DIR.
output:
	@echo OUTPUT_DIR=$(OUTPUT_DIR)
	@echo TARGET_DIR=$(TARGET_DIR)
	@mkdir -p $(OUTPUT_DIR) && mkdir -p $(OUTPUT_DIR)/assets
	@cp conf.yml $(OUTPUT_DIR)
	@cp conf.schema.json $(OUTPUT_DIR)
	@cp $(TARGET_DIR)/gandalf$(EXE_SUFFIX) $(OUTPUT_DIR)

## run: Run gandalf (debug).
run: build output
	@cp conf.yml $(OUTPUT_DIR)/conf.yml
	@cd $(OUTPUT_DIR) && RUST_BACKTRACE=1 ./gandalf run -v

## static: Build static files, delete assets folders.
static:
	@echo OUTPUT_DIR=$(OUTPUT_DIR)
	@cd frontend && yarn install --frozen-lockfile && yarn build
	@mkdir -p $(OUTPUT_DIR)
	@rm -rf $(OUTPUT_DIR)/assets
	@cp -r ./frontend/dist/. $(OUTPUT_DIR)/assets

## clean: Clean all build files.
clean:
	@rm -rf $(OUTPUT_DIR)
	@cargo clean
	@rm -rf frontend/dist && rm -rf frontend/node_modules 

## update: Update cargo lock.
update:
	@cargo update

## help: Show this help.
help: Makefile
	@echo Usage: make [command]
	@sed -n 's/^##//p' $< | column -t -s ':' |  sed -e 's/^/ /'
