# Readme claims and tests

Audit of 2026-12-24: each runtime sentence in `README.md` needs a test that fails if it is false.

- Claims audited: 5; 0 had no test.
- Sentences removed or folded away as unpinnable: 0.
- Claims now: 5; tested 5; untested 0.
- Audit of 2026-12-26: 6 claims; tested 6; untested 0 (new: a default value is never produced).
  That `Lazy<T>` has no other function or trait is not counted: no test can pin it.

## Known-bad check of the new tests

One hand break at a time (not cargo-mutants): did the named test fail?

| Test                                     | Failed | Break                                         |
| ---------------------------------------- | ------ | --------------------------------------------- |
| `calculation_runs_once_and_not_in_new`   | yes    | recalculates every time                       |
| `a_panicking_calculation_is_run_again`   | yes    | keeps a default before calculating            |
| `lazy_of_a_send_sync_value_is_send_sync` | yes    | Lazy is never Send or Sync (does not compile) |
| `a_default_value_is_never_produced`      | yes    | calls `T::default()` on access                |
