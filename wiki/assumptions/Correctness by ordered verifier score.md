---
type: assumption
summary: "The verifier gives each candidate one of finitely many ordered scores. Correctness may vary arbitrarily with score. A tie is settled uniformly among candidates with the highest score."
axis: [target, algorithm]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Test-time compute scaling]]", "[[Selection with a fallible verifier]]"]
review: draft
---

For a fixed problem, each candidate has a binary correctness label and a verifier score taking one of $J\geq2$ values in increasing order. Each level has positive probability. Write $F_j$ for the probability of a score at or below level $j$ and $q_j$ for the probability of correctness conditional on score level $j$. Put $F_0=0$ and $F_J=1$.

Choose uniformly among candidates tied for the highest score using randomness independent of their labels.

> [!notation]
> - $J$ — number of distinct verifier scores.
> - $F_j$ — cumulative probability through score level $j$.
> - $q_j$ — probability of correctness at score level $j$.

## Remarks

The score order need not agree with the order of conditional correctness. For a verifier with continuous scores this setup describes a rule that first rounds scores to levels and uses those levels to decide ties.
