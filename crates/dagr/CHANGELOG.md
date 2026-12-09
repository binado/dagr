# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1](https://github.com/binado/dagr/compare/v0.1.0...v0.1.1) - 2026-12-09

### Added

- *(dagr)* add Dag::layers for topological wave traversal ([#16](https://github.com/binado/dagr/pull/16))
- *(dagr)* add Dag::path for deterministic shortest-path queries ([#14](https://github.com/binado/dagr/pull/14))
- *(dagr)* add parent_count, child_count, roots, and leaves ([#15](https://github.com/binado/dagr/pull/15))
- *(dagr)* add O(1) Dag::edge_count ([#13](https://github.com/binado/dagr/pull/13))

### Other

- lower MSRV from 1.88 to 1.85 ([#12](https://github.com/binado/dagr/pull/12))

## [0.1.0](https://github.com/binado/dagr/releases/tag/v0.1.0) - 2026-12-09

### Added

- *(dagr)* [**breaking**] expose nodes, edges, contains, and walk_descendants ([#5](https://github.com/binado/dagr/pull/5))
- first version of the Dag ([#1](https://github.com/binado/dagr/pull/1))

### Other

- scaffold from rsquick
