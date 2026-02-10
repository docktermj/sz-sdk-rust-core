# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

sz-sdk-rust-core provides concrete FFI implementations of the Senzing SDK traits defined in the [sz-sdk-rust](https://github.com/docktermj/sz-sdk-rust) crate (`sz-sdk`). It links against the native Senzing C library (`libSz.so`) installed at `/opt/senzing/er/`. Licensed under Apache 2.0.

This is the Rust equivalent of [sz-sdk-go-core](https://github.com/senzing-garage/sz-sdk-go-core).

## Build Commands

- **Build:** `cargo build`
- **Test all:** `cargo test`
- **Test single:** `cargo test <test_name>`
- **Lint:** `cargo clippy`
- **Format:** `cargo fmt`
- **Format check:** `cargo fmt -- --check`
- **Mutation testing:** `cargo mutants`

## Architecture

The `sz-sdk` crate defines 6 traits and an error enum. This crate provides `*Core` structs implementing each trait via FFI to the Senzing C library:

| Module | Struct | Implements |
|--------|--------|------------|
| `sz_config.rs` | `SzConfigCore` | `SzConfig` (4 methods) |
| `sz_config_manager.rs` | `SzConfigManagerCore` | `SzConfigManager` (10 methods) |
| `sz_diagnostic.rs` | `SzDiagnosticCore` | `SzDiagnostic` (5 methods) |
| `sz_engine.rs` | `SzEngineCore` | `SzEngine` (33 methods) |
| `sz_product.rs` | `SzProductCore` | `SzProduct` (3 methods) |
| `sz_abstract_factory.rs` | `SzAbstractFactoryCore` | `SzAbstractFactory` (6 methods) |

## FFI Pattern (from Go core reference)

The C library uses helper wrapper functions from `szhelpers/SzLang_helpers.h` that return `{ char* response, int64_t returnCode }` structs. After any non-zero return code, query `Sz_getLastExceptionCode()` and `Sz_getLastException()` on the same thread, then call `Sz_clearLastException()`. Free response strings with `SzHelper_free()`.

## Naming Conventions

- Crate: `sz-sdk-core`
- Modules: `snake_case` (e.g., `sz_engine.rs`)
- Structs: `PascalCase` with `Core` suffix (e.g., `SzEngineCore`)
- Methods: `snake_case` matching trait definitions

## Branching

- Main branch: `main`
- Feature branches: `<issue>-<author>-<seq>`
