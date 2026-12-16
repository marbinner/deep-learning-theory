---
type: result
summary: In arc-dsl program synthesis, depth-2 compositional generalization requires structurally and observationally irreducible examples, while reducible examples give near-noise performance and contaminate irreducible data.
rigor: empirical
provenance: published
source: "[[ma2026irreducible]]"
locator: "Sections 3.1–3.2, Table 1, Figure 3 and Table 7"
assumes: ["[[Arc-dsl program synthesis task (definition)]]"]
unreported: [objective, algorithm]
shows: ["[[Compositional generalization (definition)]]"]
uses: []
models: []
architectures: ["[[Transformers]]"]
about: ["[[Compositional generalization]]"]
review: draft
---

Fine-tuning Qwen3-8B on 450 depth-1 arc-dsl primitives and 100 depth-2 examples, the four-way comparison of program structure and input-output pair selection shows that only the conjunction of structurally irreducible programs and adversarially selected input-output pairs reaches meaningful depth-2 generalization. That conjunction reaches 18.3% pass@64 across the seeds passing a validation-loss criterion, whereas structurally irreducible programs with naive input-output pairs reach 6.9%, and structurally reducible programs reach at most 1% regardless of input-output selection. Progressively replacing irreducible examples with reducible ones reduces depth-2 pass@64 smoothly from 18.3% to about the 1% noise floor at full contamination, with low seed-to-seed variance. Scaling irreducible depth-2 examples from 0 to 250 raises the mean depth-2 pass@64 monotonically from 0% to 33.6%.

```quote
Structurally irreducible programs with naive I/O reach 6.9 $\pm$ 2.7% (partial signal, well below the conjunction); structurally reducible programs produce $\leq$1% pass@64 regardless of I/O selection (0.6% adversarial, 0.1% naive). Adversarial I/O selection adds 9.5pp to structurally irreducible programs but only 0.5pp to reducible programs; it does not produce compositional signal where none exists.
```

## Method

The task is program synthesis over arc-dsl (119 typed primitives on integer grids) with programs sampled at controlled compositional depth, three visible input-output grid pairs per prompt, and 22 held-out pairs for correctness evaluation; evaluation uses 500 tasks per depth and models are Qwen3-8B with replications on Qwen3-4B, Qwen3-32B and Llama-3.1-8B. Structural irreducibility filters out programs that a shallower program computes on a fixed pool of 29 diagnostic grids, and observational irreducibility selects the three prompt pairs by a greedy set-cover protocol that aims to eliminate as many depth-1 shortcuts as possible across the three pairs. Fine-tuning uses full-weight updates with learning rate $5 \times 10^{-5}$, batch size 8 and 3 epochs; the source does not name the training loss or optimizer algorithm. Depth-2 pass@64 is evaluated on identical task sets with paired bootstrap confidence intervals over 500 tasks.

## Remarks

- The source's two levels of irreducibility are distinct controls on the training distribution: structural irreducibility removes shallower programs that compute the same function, while observational irreducibility removes prompts whose visible input-output pairs are also consistent with a shallower program even when the underlying program requires depth.
- The paper reports partial but genuine generalization across 139 of 427 distinct primitive pairs rather than pair memorization, and finds that outcome-reward RL (GRPO and PPO) maintains but does not extend supervised compositional performance (Section 3.3).
- The result is in a synthetic typed DSL with a base model reported to have zero capability before fine-tuning; natural-language transfer on HotpotQA is presented as directional evidence with approximate lexical reducibility labels.
