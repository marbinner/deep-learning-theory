---
type: assumption
summary: "Inputs are rotated uniform signs and the conditional mean of the label is proportional to a signed product of three hidden coordinates."
axis: [data, target]
models: ["[[Sparse parity]]"]
assumes: ["[[Uniform Boolean inputs]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

In dimension $d\ge3$, take $v$ with [[Uniform Boolean inputs|independent uniform sign coordinates]] and observe $x=A v$ for a fixed orthogonal matrix $A$. For three distinct indices $i_1,i_2,i_3$, sign $s\in\{-1,1\}$ and $0<\beta<1$, draw a sign label with

$$\mathbb E[y\mid x]=\beta s\,v_{i_1}v_{i_2}v_{i_3}.$$

Keep the rotation, indices, sign and signal strength fixed within the task. Draw $n$ independent pairs. The training procedure receives only the observed inputs and labels.

> [!notation]
> - $v$, $A$ — latent sign vector and orthogonal map to the observed coordinates.
> - $s$, $\beta$ — task sign and signal strength.

## Remarks

Equivalently, flip the signed product independently with probability $(1-\beta)/2$. Conditional on a fixed task this is [[Odd regression without a linear component]]. The input law is centrally symmetric, and multiplying the target by any one latent coordinate leaves a product of independent signs of mean zero. Orthogonal rotation preserves the zero vector of linear correlations.
