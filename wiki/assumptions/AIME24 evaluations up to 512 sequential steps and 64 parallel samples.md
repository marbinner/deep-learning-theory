---
type: assumption
summary: "The AIME24 scaling experiments compare budget forcing with up to six times the baseline thinking and majority voting over up to 64 samples, and later up to 512 sequential steps against 16 parallel trajectories."
axis: regime
source: "[[muennighoff2025s1]]"
locator: "Section 4.2, Figure 4; Section 6.2, Figure 7"
review: draft
---

The evaluations are on AIME24. Budget forcing scales the thinking budget by preventing the model from stopping its thinking 2, 4 or 6 times, each time appending “Wait”. Parallel scaling on the base model draws up to 64 samples per question at temperature 1 and takes majority voting over 2, 4, 8, 16, 32 or 64 of them. In the later comparison of methods beyond the context window, the sequential model is prompted to use up to 32, 64, 256 or 512 steps, and the parallel methods aggregate 16 trajectories.

```quote
For the three rightmost dots, we prevent the model from stopping its thinking 2/4/6 times, each time appending “Wait” to its current reasoning trace. [...] (b): For Qwen2.5-32B-Instruct we perform 64 evaluations for each sample with a temperature of 1 and visualize the performance when majority voting across 2, 4, 8, 16, 32, and 64 of these.
[...]
For sequential scaling, we prompt the model to use up to (from left to right) 32, 64, 256, and 512 steps. For REBASE and majority voting we generate 16 parallel trajectories to aggregate across.
```
