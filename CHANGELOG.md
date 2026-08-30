# Changelog

All notable changes to this repository. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

**How this file was built.** Reconstructed from `git log` on 2026-08-30. Every entry names the
commit that introduced it. This repository carries **no tags**, so all work sits under
`[Unreleased]`; it is released as part of the E-OS image, versioned by the orchestrator.

## [Unreleased]

### Added

- feat: eos-ui — shared Slint-on-Orbital backend for E-OS apps ([`c53180d40`](https://gitlab.com/e-os/eos-ui/-/commit/c53180d40), 2026-07-18)

### Changed

- ci: don't pass --locked (a library ships no Cargo.lock) ([`1ea62121b`](https://gitlab.com/e-os/eos-ui/-/commit/1ea62121b), 2026-07-18)
- docs: enforce documented public API — #![warn(missing_docs)] + doc OrbitalPlatform ([`9fb3f3e4a`](https://gitlab.com/e-os/eos-ui/-/commit/9fb3f3e4a), 2026-07-19)
