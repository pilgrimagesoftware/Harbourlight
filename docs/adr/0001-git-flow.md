---
id: ADR-0001
title: Git-flow branching model
status: proposed
date: 2026-12-20
tags: [workflow, git]
---

# ADR-0001: Git-flow branching model

## Context

Harbourlight is early in development with multiple parallel feature spikes
(shell prototype, macOS bundle generator, content blocker, documentation). We
need a predictable branching convention so contributors and agents open pull
requests against the same integration target without pushing work-in-progress
straight to the release branch.

## Decision

We use git-flow with `develop` as the integration branch and `master` reserved
for released code tagged `vX.Y.Z`. Feature branches (`feature/<name>`) and
documentation branches (`docs/<name>`) branch from `develop` and open pull
requests against `develop`. Release stabilization uses `release/<version>` and
urgent fixes use `hotfix/<version>`, merging back into both `master` and
`develop`.

## Options considered

- **Git-flow (`develop` + `master`)** — chosen. Already documented in
  `CONTRIBUTING.md`, separates ongoing work from released documentation/sites
  on `master`, and matches sibling repositories (such as Knot).
- **Trunk-based development on `master`** — rejected for now because GitHub
  Pages deploys from `master` and early prototypes should not trigger public
  site/release state prematurely.

## Consequences

- Contributors open pull requests against `develop` by default.
- Changes intended for the published documentation site reach GitHub Pages once
  merged to `master`.
- Occasional sync merges from `master` into `develop` are required after direct
  `master` PRs (as in PR #3).
