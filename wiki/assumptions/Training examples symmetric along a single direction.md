---
type: assumption
summary: "The input sample has a direction whose weighted average points back along that direction. Labels are proportional to the same power of the projection onto it."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Two-layer network]]", "[[Neuron alignment and condensation]]", "[[Randomness of learned features at finite width]]"]
review: draft
---

For integer $h\geq2$ choose a unit vector $u$ in the input span and a unit vector $v$ orthogonal to that span. For some $\gamma>0$ the training inputs satisfy

$$\frac1n\sum_{i=1}^n(u^\top x_i)^{2h-1}x_i=\gamma u.$$

Give each input label $y_i=h^{h/2}T(u^\top x_i)^h$ for a fixed $T>1$. Use $v$ to probe the learned function.

> [!notation]
> - $u$ — common unit direction in the span of the training inputs.
> - $v$ — unit probe direction orthogonal to that span.
> - $h$ — integer power of the activation.
> - $\gamma$ — proportionality constant for the weighted average of the inputs.
> - $T$ — target scale after removing the factor due to the power of the activation.

## Remarks

For example take the two inputs $(1,1,0)$ and $(1,-1,0)$ with $u=(1,0,0)$ and $v=(0,0,1)$. The transverse components cancel and $\gamma=1$. Adding the pair $(2,1,0)$ and $(2,-1,0)$ preserves the condition and gives two distinct labels.
