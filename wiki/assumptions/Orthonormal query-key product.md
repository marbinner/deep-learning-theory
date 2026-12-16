---
type: assumption
axis: architecture
summary: "The query and key matrices satisfy query transpose times key equals the identity."
source: "[[fedorov2026clustering]]"
locator: "Assumption 2"
review: draft
---

The query and key matrices $Q$ and $C$ of the attention map in the [[Diffusion-scaled residual token update with RMS normalization|diffusion-scaled residual token update with RMS normalization]] satisfy

$$Q^\top C = I_d,$$

so the bilinear score between tokens $x$ and $y$ is their ordinary inner product in $\mathbb{R}^d$. The source introduces this specialization only for explicit phase-boundary computations, not for its continuous-time limit.

> [!notation]
> - $Q$ — the query matrix.
> - $C$ — the key matrix; the source writes `K`.

```quote
For the purpose of explicit phase-boundary computations,
the key and query matrices satisfy
$Q^{\top}K=\operatorname{Id}(d)$.
```

## Remarks

- The condition is on the architecture: it fixes the query and key matrices of the attention mechanism, while the value matrices remain random under [[Independent bounded value matrices]].
- The source states that it is not required for the existence of the continuous-time limit or for the general formulation of the stochastic transformer ([[fedorov2026clustering]]).
