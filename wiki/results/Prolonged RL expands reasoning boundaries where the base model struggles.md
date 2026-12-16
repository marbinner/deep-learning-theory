---
type: result
summary: "In ProRL training of a 1.5B reasoning model evaluated to 256 samples, pass@k gains appear where the base model has low pass@128, while tasks the base model already solves well show little or negative gain."
rigor: empirical
provenance: published
source: "[[liu2025prolonged]]"
locator: "Section 4.1, Figure 3; Section 4.2"
assumes: ["[[Pass-fail problems]]", "[[Repeated sampling from a language model]]", "[[Prolonged reinforcement learning (ProRL)]]", "[[Reasoning benchmarks and a subset of Reasoning Gym tasks]]", "[[Reasoning checkpoint starting point for ProRL]]", "[[KL-regularized GRPO objective]]"]
unreported: []
architectures: ["[[Transformers]]"]
quantity: ["[[Coverage of repeated sampling]]"]
about: ["[[Discovery versus reweighting of solutions]]"]
review: draft
---

For a language model trained with [[Prolonged reinforcement learning (ProRL)|ProRL]] and evaluated by [[repeated sampling from a language model]] on problems scored as right or wrong ([[Pass-fail problems]]), the paper reports a negative relation between the base model's pass@128 and the change in reasoning breadth after RL: tasks where the base model already has high pass@128 tend to show minimal or negative gains in pass@128, while tasks where the base model has low pass@128 tend to show larger gains, with ProRL improving pass@1 and expanding pass@128 on them.

```quote
A key finding from our study is that the effectiveness of RL in expanding a model’s reasoning boundary (measured by pass@128) is strongly influenced by the base model’s initial capabilities. As shown in Figure 3, we observe a significant negative correlation between the base model’s reasoning boundary and the extent of reasoning improvement after RL training. Specifically, tasks where the base model already performs well (i.e., high pass@128) tend to exhibit minimal or even negative gains in reasoning breadth post-RL. This indicates a narrowing of the reasoning boundary, where the model becomes more confident in a subset of solutions it already understands, rather than exploring new reasoning patterns. In contrast, in domains where the base model struggles, particularly those with a low initial pass@128, RL training is most effective. Here, ProRL not only improves pass@1, but also expands the model’s ability to explore and succeed in a broader range of reasoning paths.
```

## Method

The starting checkpoint is DeepSeek-R1-Distill-Qwen-1.5B; ProRL trains Nemotron-Research-Reasoning-Qwen-1.5B on 136K verifiable problems across mathematics, code, STEM, logic puzzles and instruction following for more than 2k steps (Sections 2 and 3.1). The paper increases inference samples to 256, randomly selects 18 of 96 Reasoning Gym tasks, and re-evaluates the other math, code, STEM and instruction-following benchmarks from a base model, an intermediate checkpoint and the final model (Section 4). It also reports three patterns: diminished pass@128 on some math benchmarks, gains that plateau early, and sustained gains with prolonged training on tasks such as code (Section 4.2, Figure 4). On the out-of-distribution Reasoning Gym task boxnet it reports that the base model produces no verified solution while the ProRL model solves it, with gains growing from the intermediate to the final checkpoint (Section 4.3, Figure 5).

## Remarks

- The finding is a negative correlation across tasks, not an intervention that fixes the base model's pass@128; the paper also reports that some math benchmarks decline in pass@128 while pass@1 rises (Sections 4.1 and 4.2).
- The starting checkpoint is a well-initialized checkpoint already capable of generating coherent chains of thought (Section 2.3.1).
- The paper's evaluation to 256 samples covers the subset of tasks it selected because of compute limits (Section 4); the finding does not establish that the base model lacks support for those solutions at a larger sampling budget.
