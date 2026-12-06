# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/deboa-client/deboa-smol/compare/v0.1.4...v0.2.0) - 2026-12-06

### Added

- added initial response decompression support

### Fixed

- added match arms behind proper feature flags
- make sure feature gated code doesn't break builds
- build responses based on feature flags
- make io module only available if any compression format is enabled

### Other

- fix default features in Cargo.toml
- use correct feature flags
- removed ring as crypto provider
- bump deboa to 0.1.7
- fix decompression under HTTP 2 and 3
- have all dependencies listed on workspace level Cargo.toml
- updated dependencies
- clippy fixes
- added releaze-plz workflow
