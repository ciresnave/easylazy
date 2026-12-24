# Changelog

## 0.3.0 - 2026-12-24 (allocated by pm-assist; Breaking)

### Breaking

- `Lazy::new` requires a `Send + Sync` calculation; `Lazy` is `Send` or `Sync` only when its calculation and value are.
