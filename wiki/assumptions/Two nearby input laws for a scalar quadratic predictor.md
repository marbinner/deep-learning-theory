---
type: assumption
summary: "The input is a random sign with one of two possible biases of order the inverse square root of sample size, and the label is constant."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]", "[[Quadratic models of training]]"]
review: draft
---

For each $n\ge2$ draw $n$ independent pairs. In each pair $y=2$ and $x\in\{-1,1\}$ with

$$\mathbb P_\delta(x=1)=\frac{1+\delta/\sqrt n}{2},\qquad \delta\in\{-1,1\}.$$

Keep the sign $\delta$ common to the whole sample. For population risk use a fresh pair from the same law at that $n$.

> [!notation]
> - $\delta$ — index of the input law.

## Remarks

The two alternatives approach the same balanced law. A forecast may know both alternatives while having to infer which generated the sample.
