---
type: assumption
title: "Target is a vector-valued 1-Lipschitz map on a compact set"
summary: The target is a map from a compact subset of the input space to the output space that does not expand distances in the Euclidean norms of the two spaces.
axis: target
source: "[[murari2026universal]]"
locator: "Section 2, the definition of Lip_1(K; R^m) before Proposition 2.1"
implies: ["[[Continuous vector-valued target on a compact set]]"]
review: draft
---

The target $f^\star$ is a map from a compact set $Q \subset \mathbb{R}^{d}$ to $\mathbb{R}^{c}$ that does not expand distances in the Euclidean norms of the two spaces:

$$\lVert f^\star(x) - f^\star(y) \rVert_2 \le \lVert x - y \rVert_2 \qquad \text{for all } x, y \in Q.$$

By Kirszbraun's extension theorem this is the same as the set of restrictions to $Q$ of maps that are 1-Lipschitz on all of $\mathbb{R}^{d}$ ([[murari2026universal]], Section 2). The output may have more than one coordinate; the constraint couples the coordinates, so approximating them one at a time by 1-Lipschitz maps does not in general give a 1-Lipschitz map (Section 1).

```quote
We use the notation $\mathrm{Lip}_{1}(K;\mathbb{R}^{m})$, for $K\subseteq\mathbb{R}^{n}$, to denote the set [...] By Kirszbraun's extension theorem [19, 3], this coincides with the set of all $1$-Lipschitz functions from $K$ to $\mathbb{R}^{m}$, where $K$ is equipped with the Euclidean metric of $\mathbb{R}^{n}$.
```

> [!notation]
> - $Q$ — the compact set on which the target is defined; the source writes it with the capital letter K.
> - $c$ — the output dimension: the target takes values in $\mathbb{R}^{c}$; the source writes it $m$.

## Remarks

- The condition restricts the target only: nothing is assumed of the network, the data or the loss. A target that meets it is in particular [[Continuous vector-valued target on a compact set|a continuous vector-valued target on a compact set]], since a Lipschitz map is continuous.
- The Lipschitz bound is in the Euclidean norm on both sides and couples the output coordinates. A target whose coordinates are each 1-Lipschitz need not meet it: approximating the coordinates separately gives a map whose Lipschitz constant can be as large as the square root of the output dimension (Section 1).
- The class contains no smoothness beyond the Lipschitz bound: a differentiable target with a small derivative norm meets it, but the condition says nothing about higher derivatives, so results that use it prove no rate that uses smoothness.