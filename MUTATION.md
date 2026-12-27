# Mutation record

2026-12-24, commit `9879e1a4e3ec50e23924df43406b84369ed39950`, cargo-mutants.

- 10 tests (`cargo test -- --list`); 2 mutants listed by cargo-mutants (`get`, `get_mut`).
- Baseline passed. 2 caught, 0 missed, 0 unviable, 0 timeout.
- cargo-mutants does not mutate functions named `new`.

## At `a05b56a`

2026-12-27, cargo-mutants. 11 tests (6 unit, 5 documentation).

- 2 mutants (`get`, `get_mut`): 2 caught, 0 missed, 0 unviable, 0 timeout. Baseline passed.
