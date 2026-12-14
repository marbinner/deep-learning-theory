---
type: assumption
summary: "A search samples a partial solution once and draws fresh continuations from it. Conditional on the prefix, all continuations have the same success probability and are independent."
axis: algorithm
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Test-time compute scaling]]", "[[Dependence between sampled solutions]]"]
review: draft
---

Fix a problem and a sampling rule. Draw a random partial solution, then draw each continuation independently from the same conditional distribution given this prefix. Write $U$ for the probability of a correct completion conditional on the sampled prefix.

> [!notation]
> - $U$ — random conditional success probability of one continuation.

## Remarks

A restart draws a new prefix and uses fresh randomness for all its continuations. The number of continuations assigned to each prefix is fixed before seeing any prefix or answer. A search that expands its most promising branch more often can violate this condition.
