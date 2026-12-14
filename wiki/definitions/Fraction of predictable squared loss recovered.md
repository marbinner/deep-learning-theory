---
type: definition
summary: The fraction of the best possible population loss improvement over the zero predictor achieved by a fitted function.
kind: quantity
assumes: ["[[Real-valued labels]]", "[[Squared loss]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Sparse parity]]"]
review: draft
---

For half the [[Squared loss|squared loss]], take [[Population risk|population risk]] $R$ on an independent test pair from the same task. Assume a square-integrable real label and a regression function $f^\star(x)=\mathbb E[y\mid x]$ with positive squared norm. For any square-integrable predictor $g$ define

$$G(g)=\frac{R(0)-R(g)}{R(0)-R(f^\star)}
=1-\frac{\mathbb E[(g(x)-f^\star(x))^2]}{\mathbb E[f^\star(x)^2]}.$$

Here the task and fitted predictor are fixed when taking test expectations. Zero corresponds to the loss of predicting zero. One is optimal. Negative values measure harm relative to zero.

> [!notation]
> - $g$ — fitted predictor.
> - $G$ — fraction of predictable loss recovered.

## Derivation

Write the residual as the sum of the difference between the label and its conditional mean and the difference between that mean and the predictor. In the squared loss the cross term has expectation zero by conditioning on the input. The irreducible term cancels from both differences in the ratio, as does the factor one half.
