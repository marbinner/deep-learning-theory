---
type: assumption
summary: "Each problem has an independent random number of attempts until its first correct answer. The allocator sees only pass or fail, pays one unit per attempt and can pause and resume a problem without changing its sequence."
axis: [data, algorithm]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Test-time compute scaling]]", "[[Allocation of inference compute across problems]]"]
review: draft
---

Fix $M$ [[Pass-fail problems|pass-fail problems]] and a total budget of $N$ attempts. For each problem $i$, a solver runs a fixed procedure until it first succeeds on attempt $T_i$, possibly infinite. The times are independent across problems and need not have the same law. A pause preserves all progress.

An allocator sees only the result of each attempted check, which is exact. It has no free probes. It can use the laws of the times and its own independent randomness. Each attempted check, including one used to learn about difficulty, costs one unit. A problem counts once if solved by the deadline.

> [!notation]
> - $M$ — number of problems.
> - $N$ — total budget across the problems.
> - $T_i$ — attempt number of the first correct answer for problem $i$.

## Remarks

This allows dependent attempts within a problem. For instance, a solver might inspect candidates in a random order without replacement until it finds the single correct one. Shared information across problems or an allocator that can change the solver's search order falls outside this model.
