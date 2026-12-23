# Changelog

## Unreleased

### Breaking

- `Lazy::new` requires a `Send + Sync` calculation; `Lazy` is `Send` or `Sync` only when its calculation and value are.
