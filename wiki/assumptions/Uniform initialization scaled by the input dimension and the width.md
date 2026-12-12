---
type: assumption
summary: The first-layer weights are uniform on an interval set by the input dimension, and the readout weights uniform on an interval set by the width.
axis: initialization
source: "[[entezari2022role]]"
locator: "Theorem 3.1"
review: draft
---

Every entry of the first-layer weight matrix $W^{(1)} \in \mathbb{R}^{m \times d}$ is drawn independently and uniformly from $[-1/\sqrt{d}, 1/\sqrt{d}]$, and every second-layer weight $V_j$ is drawn independently and uniformly from $[-1/\sqrt{m}, 1/\sqrt{m}]$. The intervals are scaled by the input dimension and by the width, so the pre-activations and the output have a scale that does not grow with the width.

```quote
If each element of $\mathbf{U}$ and $\mathbf{U}^{\prime}$ is sampled uniformly from $[-1/\sqrt{d},1/\sqrt{d}]$ and each element of $\mathbf{v}$ and $\mathbf{v}^{\prime}$ is sampled uniformly from $[-1/\sqrt{h},1/\sqrt{h}]$, then for any $\mathbf{x}\in\mathbb{R}^{d}$ such that $\left\|\mathbf{x}\right\|_{2}=\sqrt{d}$, with probability $1-\delta$ over $\mathbf{U},\mathbf{U}^{\prime},\mathbf{v},\mathbf{v}^{\prime}$, there exist a permutation such that
```

> [!notation]
> - $V_j$ — the second-layer weight of unit $j$.

## Remarks

- The source writes the first-layer matrix as `U` and the readout as `v`, and the width as `h`; this note writes $W^{(1)}$, $V_j$ and $m$.
- The two intervals differ because the source's network has no factor in front of the readout: with $W^{(1)}$ of scale $1/\sqrt{d}$ the pre-activations have scale one, and with $V_j$ of scale $1/\sqrt{m}$ their sum has scale one.
- The condition fixes the distribution, not only its scale. The proof uses the independence and the uniform law to match the rows of two independent draws by a grid argument (Appendix D of [[entezari2022role]]).
