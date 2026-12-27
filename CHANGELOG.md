# Changelog

## [Unreleased]

- Recorded the mutation run at `a05b56a`.

## 0.3.2 - 2026-12-27 (allocated by pm-assist; docs and mutation record)

- Docs refreshed; mutation record added.

## 0.3.1 - 2026-12-25 (allocated by pm-assist; docs, mutation record and workflow action versions, not breaking)

- Readme claims checked, mutation record added, and the workflow actions moved to their newest major versions.

## 0.3.0 - 2026-12-24 (allocated by pm-assist; Breaking)

### Breaking

- `Lazy::new` requires a `Send + Sync` calculation; `Lazy` is `Send` or `Sync` only when its calculation and value are.
