# Fresh-eyes trial of the readme

Each reader is a new agent given only `README.md`, 2026-12-24.

| Reader | Model  | Guesses              |
| ------ | ------ | -------------------- |
| 1      | Sonnet | 8; fixed where a gap |
| 2      | Haiku  | 3; fixed             |
| 3      | Sonnet | 0 at `8474d7d`       |

2026-12-26, a longer brief (list every guess and unclear point), so the counts are not comparable
with those above. Stopped at 2 rounds, not converged; the readme was not re-read after the second.

| Reader | Model  | Points                                                                          |
| ------ | ------ | ------------------------------------------------------------------------------- |
| 1      | Sonnet | 12; the factual ones answered                                                   |
| 2      | Sonnet | 7; left: whether the crate is maintained, bounds and signatures not spelled out |

2026-12-27, one Sonnet reader at `0a4103a`, asked for a program that builds a list lazily: it guessed
nothing, and the program compiled and ran, computing once.
