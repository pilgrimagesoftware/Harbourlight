# Contributing to Harbourlight

Thanks for your interest in contributing to Harbourlight.

Harbourlight is intended to be useful, approachable, and genuinely open. Contributions of code, documentation, testing, design feedback, and bug reports are all valuable.

## Before you start

1. Check existing issues and discussions to see whether the work is already underway.
2. For substantial changes, open an issue first so the approach can be discussed.
3. Keep changes focused. Smaller pull requests are easier to review.

## Branching and commits

Harbourlight uses git-flow.

| Branch | Purpose | Branches from | Merges into |
|---|---|---|---|
| `master` | Released code, tagged `vX.Y.Z` | | |
| `develop` | Integration branch | `master` | |
| `feature/<name>` | New work | `develop` | `develop` |
| `release/<version>` | Release stabilization | `develop` | `master` and `develop` |
| `hotfix/<version>` | Urgent fix to a release | `master` | `master` and `develop` |

Open pull requests against `develop`. Use [Conventional Commits](https://www.conventionalcommits.org/) (`type(scope): description`). Commits are signed; never skip hooks or signing.

## Pull requests

Please include:

- A clear description of the problem and the proposed change.
- Steps to test the change, where applicable.
- Screenshots or recordings for user-interface changes, when useful.
- Any documentation updates (`docs/site/`, `docs/adr/`, or `openspec/`) needed to explain changed behaviour.

Follow `docs/brand.md` for user-facing copy (British spelling, calm tone, no claims about unshipped features).

## Reporting bugs

Use the [bug report template](.github/ISSUE_TEMPLATE/bug_report.md) and include the operating system, Harbourlight version or commit, steps to reproduce, expected behaviour, and what happened instead. Remove passwords, tokens, personal information, and other secrets from logs or screenshots.

## Development setup

Requires `rustup` (the pinned toolchain in `rust-toolchain.toml` installs on first use) and the pinned nightly rustfmt named in `Makefile`:

```sh
rustup toolchain install "$(make -s print-rustfmt-nightly)" --profile minimal --component rustfmt
make fmt    # format with pinned nightly rustfmt and rustfmt.toml
make ci     # fmt-check, size-check, declared-check, pins-check, lint, test, build
```

Individual checks:

- `make size-check` — enforces the 500-line limit per `.rs` file under `crates/`
- `make declared-check` — ensures every `.rs` file under `crates/*/src/` is declared via `mod`
- `make pins-check` — ensures every third-party workflow `uses:` is pinned to a 40-hex commit SHA

Optional git-flow CLI settings:

```sh
git config gitflow.branch.master master
git config gitflow.branch.develop develop
git config gitflow.prefix.feature feature/
git config gitflow.prefix.release release/
git config gitflow.prefix.hotfix hotfix/
git config gitflow.prefix.support support/
git config gitflow.prefix.versiontag v
```

## Releases

`prepare-release.yml`, `tag-release.yml`, `release.yml`, and `package.yml` automate the release cycle (version bump and `CHANGELOG.md`, tagging `master`, publishing the GitHub Release with per-platform archives and `SHA256SUMS`, publishing `docs/site/`, and merging `master` back into `develop`).

## Code of conduct

By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
