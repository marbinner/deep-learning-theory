---
type: assumption
summary: "The label is the average of a few units with fixed weight vectors and the same activation as the trained network, plus independent noise of mean zero."
axis: target
source: "[[veiga2022phase]]"
locator: "Eqs. (2) and (3), Section 2"
models: ["[[Teacher-student setup]]"]
review: draft
---

The labels come from a teacher network with $M$ units and the activation $\varphi$ of the network that is trained,

$$y = \frac1M \sum_{i=1}^{M} \varphi(x^\top w_i^\star) + \sigma \xi,$$

with fixed weight vectors $w_1^\star, \dots, w_M^\star \in \mathbb{R}^d$ and noise $\xi$ that is independent of the input, with mean zero and variance one. The teacher has at most as many units as the network, $M \le m$.

```quote
the respective label $y^{\nu}\in\R$ is defined as the output of a network with $k$ hidden units, fixed weights $\bm{W}^{*}\in\R^{k\times d}$ and an activation function $\sigma:\R\rightarrow\R$
```

> [!notation]
> - $M$ — the number of units of the teacher.
> - $w_i^\star$ — the weight vector of teacher unit $i$.
> - $\xi$ — the label noise, scaled to variance one.

## Remarks

- [[Two-layer teacher with a bounded activation and Gaussian label noise]] allows the teacher an activation of its own, and asks that it is bounded.
- The source writes the inputs with variance one and divides the projections by $\sqrt d$. Inputs of variance $1/d$ give the same labels.
