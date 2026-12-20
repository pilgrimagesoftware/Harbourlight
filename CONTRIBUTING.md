# Contributing to Harbourlight

Thanks for your interest in contributing to Harbourlight.

Harbourlight is intended to be useful, approachable, and genuinely open. Contributions of code, documentation, testing, design feedback, and bug reports are all valuable.

## Before you start

1. Check the existing issues and discussions to see whether the work is already underway.
2. For substantial changes, open an issue first so the approach can be discussed.
3. Keep changes focused. Smaller pull requests are easier to review.

## Branching

Harbourlight uses git-flow.

| Branch | Purpose | Branches from | Merges into |
|---|---|---|---|
| `master` | Released code, tagged `vX.Y.Z` | | |
| `develop` | Integration branch | `master` | |
| `feature/<name>` | New work | `develop` | `develop` |
| `release/<version>` | Release stabilization | `develop` | `master` and `develop` |
| `hotfix/<version>` | Urgent fix to a release | `master` | `master` and `develop` |

Open pull requests against `develop`. The `git flow` CLI is optional; plain `git` works. The repo's `gitflow.*` settings (branch names, prefixes, `v` tag prefix) are listed in the Development setup section so the CLI uses the same names.

## Pull requests

Please include:

- A clear description of the problem and the proposed change.
- Steps to test the change, where applicable.
- Screenshots or recordings for user-interface changes, when useful.
- Any documentation updates needed to explain changed behavior.

Be respectful in review discussions and assume good intent.

## Reporting bugs

When filing a bug report, include the operating system, Harbourlight version or commit, steps to reproduce, expected behavior, and what happened instead. Remove passwords, tokens, personal information, and other secrets from logs or screenshots.

## Development setup

Requires `rustup` (the pinned toolchain in `rust-toolchain.toml` installs on first use) and a nightly toolchain for formatting (`rustup toolchain install nightly --component rustfmt`).

```sh
make fmt    # format with nightly rustfmt
make ci     # fmt-check, clippy, tests
```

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

## Code of conduct

By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
